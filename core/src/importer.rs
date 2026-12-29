//! Matches statement lines against an account, then applies them. One shared step for every file type. A
//! port of the C# Money Grove's Importer.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use chrono::NaiveDate;
use regex::Regex;
use rust_decimal::{Decimal, RoundingStrategy};

use crate::{
    baskets, interest,
    model::{Account, Budget, ImportQuestion, date_text, parse_date, stamp},
    schedule,
    statement::{Statement, StatementLine},
    txn_editor::{self, TxnDraft},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportKind {
    /// This line came in before: skipped.
    AlreadyImported,
    /// Dated before the account's starting balance, so already counted in it.
    BeforeStart,
    /// One of your entries: it gets cleared.
    Match,
    /// Pays (or receives) a bill or income you set up.
    PaysBill,
    /// To or from another of your accounts.
    Transfer,
    /// Added as a new transaction.
    New,
    /// More than one entry could be it: you choose, from Needs attention.
    Ambiguous,
}

/// What an import will do with one statement line.
#[derive(Clone, Debug)]
pub struct ImportItem {
    pub line: StatementLine,
    pub kind: ImportKind,
    pub key: String,
    pub include: bool,
    /// The entry it matches (Match).
    pub match_id: Option<String>,
    /// The bill or income it pays (PaysBill).
    pub bill_id: Option<String>,
    /// The other account (Transfer).
    pub other_id: Option<String>,
    /// The entries it could be (Ambiguous).
    pub candidates: Vec<String>,
    pub category: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportResult {
    pub cleared: usize,
    pub added: usize,
    pub bills_paid: usize,
    pub transfers: usize,
    pub questions: usize,
    pub already_imported: usize,
    pub left: usize,
}

pub const MATCH_DAYS: i64 = 5;
pub const BILL_DAYS: f64 = 6.0;

const NOISE: [&str; 29] = [
    "the", "and", "cash", "app", "card", "pay", "payment", "payments", "inc", "com", "www", "llc", "pos", "debit", "credit", "purchase", "dd", "to", "from",
    "transfer", "online", "mobile", "pmt", "ach", "direct", "deposit", "visa", "recurring", "bill",
];

static NOT_ALNUM: LazyLock<Regex> = LazyLock::new(|| Regex::new("[^a-z0-9]+").unwrap());
static NOT_ALNUM_ONE: LazyLock<Regex> = LazyLock::new(|| Regex::new("[^a-z0-9]").unwrap());

pub fn words(s: &str) -> Vec<String> {
    let lower = s.to_lowercase();
    let mut out: Vec<String> = Vec::new();
    for w in NOT_ALNUM.split(&lower) {
        if w.len() >= 3 && !NOISE.contains(&w) && !w.chars().all(|c| c.is_ascii_digit()) && !out.iter().any(|x| x == w) {
            out.push(w.to_owned());
        }
    }
    out
}

/// Do two descriptions plausibly name the same payee?
pub fn similar(a: &str, b: &str) -> bool {
    let (wa, wb) = (words(a), words(b));
    if wa.iter().any(|x| wb.contains(x)) {
        return true;
    }
    let ca = NOT_ALNUM_ONE.replace_all(&a.to_lowercase(), "").into_owned();
    let cb = NOT_ALNUM_ONE.replace_all(&b.to_lowercase(), "").into_owned();
    if ca.len() >= 4 && cb.len() >= 4 && (ca.contains(&cb) || cb.contains(&ca)) {
        return true;
    }
    // "Netflix" and "NETFLIX.COM": a word of one starting the other's.
    wa.iter().any(|x| x.len() >= 4 && wb.iter().any(|y| y.starts_with(x.as_str()) || x.starts_with(y.as_str())))
}

fn normal(s: &str) -> String {
    NOT_ALNUM.replace_all(&s.to_lowercase(), " ").trim().to_owned()
}

/// Two places, rounded half away from zero, as .NET's ToString("0.00").
fn two_places(d: Decimal) -> String {
    format!("{:.2}", d.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero))
}

/// A key for the line that stays the same however often the file is imported.
fn base_key(l: &StatementLine) -> String {
    if let Some(id) = l.id.as_deref().filter(|i| !i.is_empty()) {
        return format!("id|{id}");
    }
    format!("{}|{}|{}", date_text(l.date), two_places(l.amount), normal(&l.description))
}

fn days_apart(a: NaiveDate, b: NaiveDate) -> i64 {
    (a - b).num_days().abs()
}

/// "To Savings" or "From Savings": another of your accounts, if exactly one fits.
pub fn transfer_account<'a>(b: &'a Budget, a: &Account, l: &StatementLine) -> Option<&'a Account> {
    static NAMED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:^|\btransfer\s+)(?:to|from)\s+(.+)$").unwrap());
    let named = match l.transfer_account_name.as_deref().filter(|n| !n.is_empty()) {
        Some(n) => n.to_owned(),
        None => NAMED.captures(&l.description)?[1].to_owned(),
    };
    let others = || b.open_accounts().filter(|x| x.id != a.id);
    let wanted = named.trim().to_lowercase();
    let exact: Vec<&Account> = others().filter(|x| x.name.to_lowercase() == wanted).collect();
    if exact.len() == 1 {
        return Some(exact[0]);
    }
    let lower = named.to_lowercase();
    let words: Vec<&str> = NOT_ALNUM.split(&lower).filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return None;
    }
    let fits: Vec<&Account> = others()
        .filter(|x| {
            let name = x.name.to_lowercase();
            let parts: Vec<&str> = NOT_ALNUM.split(&name).collect();
            words.iter().all(|w| parts.contains(w))
        })
        .collect();
    if fits.len() == 1 { Some(fits[0]) } else { None }
}

/// The category you used last time for this payee, if any.
fn learned_category(b: &Budget, payee: &str) -> String {
    let n = normal(payee);
    let mut best: Option<&crate::model::Txn> = None;
    for t in b.transactions.iter().filter(|x| !x.is_transfer() && !x.category.is_empty() && normal(&x.payee) == n) {
        if best.is_none_or(|bt| t.date > bt.date) {
            best = Some(t);
        }
    }
    best.map(|t| t.category.clone()).unwrap_or_default()
}

pub fn plan(b: &Budget, a: &Account, st: &Statement) -> Vec<ImportItem> {
    let mut items = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut existing: HashSet<String> =
        b.transactions.iter().filter(|t| t.account_id.as_deref() == Some(a.id.as_str())).filter_map(|t| t.import_key.clone()).collect();
    for q in b.import_questions.iter().filter(|q| q.account_id.as_deref() == Some(a.id.as_str())) {
        if let Some(k) = &q.import_key {
            existing.insert(k.clone());
        }
    }
    for k in a.import_left_out.iter().flatten() {
        existing.insert(k.clone());
    }
    let mut used: HashSet<String> = HashSet::new();
    let start = parse_date(&a.starting_date);
    let mut bills_used: HashSet<String> = HashSet::new();
    let mine = |t: &&crate::model::Txn| t.account_id.as_deref() == Some(a.id.as_str()) && t.import_key.is_none();

    for l in &st.lines {
        let bk = base_key(l);
        let n = *seen.get(&bk).unwrap_or(&0);
        seen.insert(bk.clone(), n + 1);
        let mut it = ImportItem {
            line: l.clone(),
            kind: ImportKind::New,
            key: format!("{bk}#{n}"),
            include: true,
            match_id: None,
            bill_id: None,
            other_id: None,
            candidates: Vec::new(),
            category: String::new(),
        };
        if existing.contains(&it.key) {
            it.kind = ImportKind::AlreadyImported;
            it.include = false;
            items.push(it);
            continue;
        }
        if l.date < start {
            it.kind = ImportKind::BeforeStart;
            it.include = false;
            items.push(it);
            continue;
        }

        // The statement's interest line: the interest entered with a payment, so it isn't counted twice.
        // (Interest is charged on the statement date, which can be weeks from the payment.) The amounts needn't
        // agree: what was entered may be Money Grove's estimate, and the statement's amount replaces it.
        if l.amount < Decimal::ZERO && interest::looks_like_interest(&format!("{} {}", l.description, l.details)) {
            let mut typed: Option<&crate::model::Txn> = None;
            let key = |t: &crate::model::Txn| (if t.amount == l.amount { 0 } else { 1 }, days_apart(t.when(), l.date));
            for t in b.transactions.iter().filter(mine).filter(|t| t.interest_of.is_some() && !used.contains(&t.id) && days_apart(t.when(), l.date) <= interest::MATCH_DAYS) {
                if typed.is_none_or(|bt| key(t) < key(bt)) {
                    typed = Some(t);
                }
            }
            if let Some(t) = typed {
                it.kind = ImportKind::Match;
                it.match_id = Some(t.id.clone());
                used.insert(t.id.clone());
                items.push(it);
                continue;
            }
        }

        // Your own entries with the same amount, within a few days.
        let mut cands: Vec<&crate::model::Txn> =
            b.transactions.iter().filter(mine).filter(|t| !used.contains(&t.id) && t.amount == l.amount && days_apart(t.when(), l.date) <= MATCH_DAYS).collect();
        cands.sort_by_key(|t| days_apart(t.when(), l.date));
        if !cands.is_empty() {
            let said = format!("{} {}", l.description, l.details);
            let similar_ones: Vec<&crate::model::Txn> = cands.iter().copied().filter(|t| similar(&format!("{} {}", t.payee, t.memo), &said)).collect();
            let mut pick = if cands.len() == 1 {
                Some(cands[0])
            } else if similar_ones.len() == 1 {
                Some(similar_ones[0])
            } else {
                None
            };
            if pick.is_none() {
                // Two alike: the one on the very same day.
                let pool = if similar_ones.len() > 1 { &similar_ones } else { &cands };
                let same_day: Vec<&&crate::model::Txn> = pool.iter().filter(|t| t.when() == l.date).collect();
                if same_day.len() == 1 {
                    pick = Some(*same_day[0]);
                }
            }
            if let Some(p) = pick {
                it.kind = ImportKind::Match;
                it.match_id = Some(p.id.clone());
                used.insert(p.id.clone());
                items.push(it);
                continue;
            }
            it.kind = ImportKind::Ambiguous;
            let chosen = if similar_ones.len() > 1 { similar_ones } else { cands };
            it.candidates = chosen.iter().map(|t| t.id.clone()).collect();
            for c in &it.candidates {
                used.insert(c.clone());
            }
            items.push(it);
            continue;
        }

        // A bill or income you set up, around its due date.
        // The name has to fit, unless the amount is exact, the bill's amount never changes, and it's due within 3 days.
        let said = format!("{} {}", l.description, l.details);
        let size = l.amount.abs();
        let mut bill: Option<(&crate::model::Recurring, (i32, f64))> = None;
        for r in b.recurring.iter().filter(|r| {
            !r.paused
                && !bills_used.contains(&r.id)
                && r.account_id.as_deref() == Some(a.id.as_str())
                && if l.amount > Decimal::ZERO { r.is_income() } else { !r.is_income() }
        }) {
            let days = schedule::days_from_window(r, l.date); // 0 anywhere from the earliest day it can come through its due date
            if days > BILL_DAYS {
                continue;
            }
            let fits = if similar(&r.name, &said) { r.next_amount() == size || r.amount_varies } else { r.next_amount() == size && !r.amount_varies && days <= 3.0 };
            if !fits {
                continue;
            }
            let key = (if r.next_amount() == size { 0 } else { 1 }, days);
            if bill.is_none_or(|(_, bk)| key.0 < bk.0 || (key.0 == bk.0 && key.1 < bk.1)) {
                bill = Some((r, key));
            }
        }
        if let Some((r, _)) = bill {
            it.kind = ImportKind::PaysBill;
            it.bill_id = Some(r.id.clone());
            bills_used.insert(r.id.clone());
            items.push(it);
            continue;
        }

        // A transfer, unless the other account hadn't started yet (its starting balance already covers it).
        if let Some(other) = transfer_account(b, a, l)
            && parse_date(&other.starting_date) <= l.date
        {
            it.kind = ImportKind::Transfer;
            it.other_id = Some(other.id.clone());
            items.push(it);
            continue;
        }

        it.kind = ImportKind::New;
        it.category = match l.category.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
            Some(c) => c.to_owned(),
            None => learned_category(b, &l.description),
        };
        items.push(it);
    }
    items
}

/// Applies the included lines. Call inside one undo step, so the whole import can be undone.
pub fn apply(b: &mut Budget, account_id: &str, items: &mut [ImportItem]) -> ImportResult {
    let mut r = ImportResult::default();
    let today = date_text(schedule::today());
    for it in items.iter_mut() {
        let l = it.line.clone();
        if it.kind == ImportKind::AlreadyImported {
            r.already_imported += 1;
            continue;
        }
        if !it.include {
            r.left += 1;
            continue;
        }
        let mut kind = it.kind;
        if kind == ImportKind::BeforeStart {
            // You checked a line from before the starting balance: it comes in as a new transaction.
            kind = ImportKind::New;
            it.category = learned_category(b, &l.description);
        }
        match kind {
            ImportKind::Match => {
                let Some(id) = it.match_id.clone() else { continue };
                let Some(t) = b.find_txn_mut(&id) else { continue };
                t.import_key = Some(it.key.clone());
                // Interest entered with a payment (perhaps estimated): the statement's amount is the real one.
                if t.interest_of.is_some() && t.amount != l.amount {
                    t.amount = l.amount;
                    t.changed_at = Some(stamp());
                }
                if !l.unsettled() && !t.cleared {
                    t.cleared = true;
                    t.cleared_on = Some(today.clone());
                    t.changed_at = Some(stamp());
                    r.cleared += 1;
                }
            }
            ImportKind::PaysBill => {
                let Some(bill) = it.bill_id.clone() else { continue };
                let id = schedule::mark_paid(b, &bill, l.amount.abs(), l.date, Some(""));
                if let Some(t) = b.find_txn_mut(&id) {
                    t.import_key = Some(it.key.clone());
                    if !l.unsettled() {
                        t.cleared = true;
                        t.cleared_on = Some(today.clone());
                    }
                }
                r.bills_paid += 1;
            }
            ImportKind::Transfer => {
                let Some(other) = it.other_id.clone() else { continue };
                // The other half may already be there from importing the other account.
                let half = b
                    .transactions
                    .iter()
                    .find(|t| {
                        t.account_id.as_deref() == Some(other.as_str())
                            && t.amount == -l.amount
                            && t.link_id.as_deref().is_none_or(str::is_empty)
                            && days_apart(t.when(), l.date) <= MATCH_DAYS
                            && t.import_key.is_some()
                    })
                    .cloned();
                let mine = if let Some(half) = half {
                    let d = TxnDraft {
                        kind: if half.amount < Decimal::ZERO { txn_editor::KIND_TRANSFER_OUT } else { txn_editor::KIND_TRANSFER_IN }.into(),
                        amount: half.amount.abs(),
                        date: half.when(),
                        memo: half.memo.clone(),
                        cleared: half.cleared,
                        other_account_id: Some(account_id.to_owned()),
                        ..Default::default()
                    };
                    let h = txn_editor::apply(b, &other, &d, Some(&half.id), true);
                    let link = b.find_txn(Some(&h)).and_then(|t| t.link_id.clone());
                    let Some(link) = link else { continue };
                    if let Some(m) = b.find_txn_mut(&link) {
                        m.date = date_text(l.date);
                    }
                    link
                } else {
                    let d = TxnDraft {
                        kind: if l.amount < Decimal::ZERO { txn_editor::KIND_TRANSFER_OUT } else { txn_editor::KIND_TRANSFER_IN }.into(),
                        amount: l.amount.abs(),
                        date: l.date,
                        memo: l.details.clone(),
                        other_account_id: Some(other.clone()),
                        ..Default::default()
                    };
                    txn_editor::apply(b, account_id, &d, None, true)
                };
                if let Some(m) = b.find_txn_mut(&mine) {
                    m.import_key = Some(it.key.clone());
                    if !l.unsettled() {
                        m.cleared = true;
                        m.cleared_on = Some(today.clone());
                    }
                }
                r.transfers += 1;
            }
            ImportKind::New => {
                let d = TxnDraft {
                    kind: if l.amount < Decimal::ZERO { txn_editor::KIND_OUT } else { txn_editor::KIND_IN }.into(),
                    payee: l.description.clone(),
                    amount: l.amount.abs(),
                    date: l.date,
                    memo: l.details.clone(),
                    category: it.category.clone(),
                    cleared: !l.unsettled(),
                    ..Default::default()
                };
                let id = txn_editor::apply(b, account_id, &d, None, true);
                let cat = b.find_txn(Some(&id)).map(|t| t.category.clone()).unwrap_or_default();
                let cat = if cat.trim().is_empty() { None } else { Some(baskets::ensure(b, &cat)) };
                if let Some(t) = b.find_txn_mut(&id) {
                    if let Some(c) = cat {
                        t.category = c;
                    }
                    t.import_key = Some(it.key.clone());
                }
                r.added += 1;
            }
            ImportKind::Ambiguous => {
                b.import_questions.push(ImportQuestion {
                    account_id: Some(account_id.to_owned()),
                    date: Some(date_text(l.date)),
                    payee: Some(l.description.clone()),
                    memo: Some(l.details.clone()),
                    amount: l.amount,
                    import_key: Some(it.key.clone()),
                    pending: l.unsettled(),
                    candidate_ids: it.candidates.clone(),
                    ..Default::default()
                });
                r.questions += 1;
            }
            ImportKind::AlreadyImported | ImportKind::BeforeStart => {}
        }
    }
    if let Some(a) = b.find_account_mut(account_id)
        && (a.data_source == "manual" || a.data_source.is_empty())
    {
        a.data_source = "file".into();
    }
    r
}

/// Answers a question: it's this entry (cleared), a new transaction, or left out.
pub fn answer(b: &mut Budget, question_id: &str, txn_id: Option<&str>, add_new: bool) {
    let Some(q) = b.import_questions.iter().find(|q| q.id == question_id).cloned() else { return };
    let account = q.account_id.clone().filter(|id| b.find_account(Some(id)).is_some());
    if let Some(tid) = txn_id {
        let today = date_text(schedule::today());
        if let Some(t) = b.find_txn_mut(tid) {
            t.import_key = q.import_key.clone();
            if !q.pending {
                t.cleared = true;
                t.cleared_on = Some(today);
            }
        }
    } else if add_new && let Some(aid) = &account {
        let d = TxnDraft {
            kind: if q.amount < Decimal::ZERO { txn_editor::KIND_OUT } else { txn_editor::KIND_IN }.into(),
            payee: q.payee.clone().unwrap_or_default(),
            amount: q.amount.abs(),
            date: parse_date(q.date.as_deref().unwrap_or("")),
            memo: q.memo.clone().unwrap_or_default(),
            cleared: !q.pending,
            ..Default::default()
        };
        let id = txn_editor::apply(b, aid, &d, None, true);
        if let Some(t) = b.find_txn_mut(&id) {
            t.import_key = q.import_key.clone();
        }
    } else if let Some(aid) = &account
        && let Some(a) = b.find_account_mut(aid)
        && let Some(k) = &q.import_key
    {
        // Left out: remember the line so importing the same statement again doesn't bring it back.
        a.import_left_out.get_or_insert_with(Vec::new).push(k.clone());
    }
    b.import_questions.retain(|x| x.id != q.id);
}
