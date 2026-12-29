//! Balances, overdraw checks, transfers and the attention list.

use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::{
    baskets, end_of_month,
    model::{opening_speech, parse_date, stamp, txn_kinds, Account, Budget, Txn, OPEN_TO_HOME},
    money, s, schedule,
    serde_util::{cmp_ci, eq_ci},
};

#[derive(Debug, Clone)]
pub struct OverdrawInfo {
    pub account_id: String,
    /// Total balance after the change (for a card: available credit).
    pub new_balance: Decimal,
    pub buffer: Decimal,
    /// How far below the buffer.
    pub shortfall: Decimal,
    pub uncleared_count: i32,
    pub uncleared_sum: Decimal,
    /// The cleared balance alone would be fine.
    pub caused_by_uncleared: bool,
    pub is_credit: bool,
}

#[derive(Debug, Clone, Default)]
pub struct AttentionItem {
    /// 0 = overdraw, 1 = bills and income, 2 = over plan, 3 = waiting to clear, 4 = the no-bills note.
    pub urgency: i32,
    pub basket: Option<String>,
    pub text: String,
    pub account_id: Option<String>,
    pub recurring_id: Option<String>,
    pub is_bills_note: bool,
    pub is_leftovers: bool,
    pub import_question_id: Option<String>,
}

pub fn of<'a>(b: &'a Budget, a: &'a Account) -> impl Iterator<Item = &'a Txn> + 'a {
    b.transactions.iter().filter(move |t| t.in_account(&a.id))
}

/// Has its date come? (Something dated later hasn't happened yet.)
pub fn has_happened(t: &Txn) -> bool {
    t.when() <= schedule::today()
}

/// Total balance: everything entered up to today, cleared or not.
pub fn total(b: &Budget, a: &Account) -> Decimal {
    a.starting_balance + of(b, a).filter(|t| has_happened(t)).map(|t| t.amount).sum::<Decimal>()
}

/// Cleared balance: what the bank should show.
pub fn cleared(b: &Budget, a: &Account) -> Decimal {
    a.starting_balance + of(b, a).filter(|t| t.cleared && has_happened(t)).map(|t| t.amount).sum::<Decimal>()
}

/// Projected balance: everything entered, including entries dated later.
pub fn projected(b: &Budget, a: &Account) -> Decimal {
    a.starting_balance + of(b, a).map(|t| t.amount).sum::<Decimal>()
}

/// The date of the last entry dated after today.
pub fn last_later(b: &Budget, a: &Account) -> Option<NaiveDate> {
    of(b, a).filter(|t| !has_happened(t)).map(Txn::when).max()
}

/// Which account to open to: the one chosen in Settings, or Home; on automatic, the account itself when
/// there's only one. None means Home.
pub fn start_account(b: &Budget) -> Option<&Account> {
    let open: Vec<&Account> = b.open_accounts().collect();
    let to = b.settings.open_to.as_deref().unwrap_or("");
    if to == OPEN_TO_HOME {
        return None;
    }
    if !to.is_empty()
        && let Some(a) = b.find_account(Some(to))
        && !a.closed
    {
        return Some(a);
    }
    if open.len() == 1 { Some(open[0]) } else { None }
}

/// Transactions that have happened but haven't cleared.
pub fn uncleared_count(b: &Budget, a: &Account) -> i32 {
    of(b, a).filter(|t| !t.cleared && has_happened(t)).count() as i32
}

pub fn uncleared_sum(b: &Budget, a: &Account) -> Decimal {
    of(b, a).filter(|t| !t.cleared && has_happened(t)).map(|t| t.amount).sum()
}

/// Entries dated later whose day has come since a budget was last checked.
pub fn arrived(b: &Budget, since: NaiveDate) -> Vec<&Txn> {
    let today = schedule::today();
    b.transactions.iter().filter(|t| t.when() > since && t.when() <= today && entered_on(t) < Some(t.when())).collect()
}

fn entered_on(t: &Txn) -> Option<NaiveDate> {
    let s = t.created_at.as_deref().unwrap_or("");
    if s.len() >= 10 {
        NaiveDate::parse_from_str(&s[..10], "%Y-%m-%d").ok()
    } else {
        None
    }
}

/// The balance on a day: everything dated on or before it.
pub fn balance_on(b: &Budget, a: &Account, day: NaiveDate) -> Decimal {
    a.starting_balance + of(b, a).filter(|t| t.when() <= day).map(|t| t.amount).sum::<Decimal>()
}

pub fn all_accounts_total(b: &Budget) -> Decimal {
    b.open_accounts().map(|a| total(b, a)).sum()
}

// ----- debts paid off -----

/// How long, in days, the last stretch of owing lasted before the balance reached zero or above, when it's
/// paid off now. -1 when money is still owed, or nothing was ever owed.
pub fn last_owing_days(b: &Budget, a: &Account) -> i64 {
    if !a.is_credit() {
        return -1;
    }
    let mut running = a.starting_balance;
    let mut since = if running < Decimal::ZERO { Some(parse_date(&a.starting_date)) } else { None };
    let mut last = -1;
    for t in in_order(b, a) {
        running += t.amount;
        if running < Decimal::ZERO && since.is_none() {
            since = Some(t.when());
        } else if running >= Decimal::ZERO
            && let Some(s) = since
        {
            last = (t.when() - s).num_days();
            since = None;
        }
    }
    if running >= Decimal::ZERO { last } else { -1 }
}

pub fn is_paid_off(b: &Budget, a: &Account) -> bool {
    a.is_credit() && last_owing_days(b, a) >= 0
}

/// How long a card must have carried a balance for paying it off to be celebrated.
pub const CELEBRATE_AFTER_DAYS: i64 = 31;

pub fn worth_celebrating(b: &Budget, a: &Account) -> bool {
    let days = last_owing_days(b, a);
    days >= 0 && (a.is_loan() || days >= CELEBRATE_AFTER_DAYS)
}

/// "credit cards", "loans", or "credit cards and loans": what the all accounts total includes.
pub fn owed_kinds(b: &Budget) -> &'static str {
    let cards = b.open_accounts().any(Account::is_card);
    let loans = b.open_accounts().any(Account::is_loan);
    if cards && loans {
        "credit cards and loans"
    } else if loans {
        "loans"
    } else {
        "credit cards"
    }
}

pub fn has_cards(b: &Budget) -> bool {
    b.open_accounts().any(Account::is_credit)
}

/// What's owed on open credit cards, as a positive amount.
pub fn owed_on_cards(b: &Budget) -> Decimal {
    -b.open_accounts().filter(|a| a.is_credit()).map(|a| total(b, a)).filter(|v| *v < Decimal::ZERO).sum::<Decimal>()
}

/// The all accounts total as spoken, saying plainly when credit cards are part of it.
pub fn all_accounts_total_said(b: &Budget) -> String {
    let t = money::say(all_accounts_total(b));
    if has_cards(b) { s::all_accounts_total_with_cards(&t, owed_kinds(b)) } else { s::all_accounts_total_spoken(&t) }
}

/// The account's transactions oldest first, for the running balance. On the same date, money in comes
/// before money out. A payment that would take the account below its safety buffer waits until after the
/// next money coming in, so the list doesn't show a dip that the next deposit covers.
pub fn in_order<'a>(b: &'a Budget, a: &Account) -> Vec<&'a Txn> {
    let mut by_date: Vec<&Txn> = b.transactions.iter().filter(|t| t.in_account(&a.id)).collect();
    by_date.sort_by(|x, y| {
        x.date
            .cmp(&y.date)
            .then((if x.amount > Decimal::ZERO { 0 } else { 1 }).cmp(&(if y.amount > Decimal::ZERO { 0 } else { 1 })))
            .then(x.created_at.as_deref().unwrap_or("").cmp(y.created_at.as_deref().unwrap_or("")))
    });
    if a.is_credit() && a.credit_limit <= Decimal::ZERO {
        return by_date;
    }
    let extra = if a.is_credit() { a.credit_limit } else { Decimal::ZERO };
    let mut running = a.starting_balance;
    let mut result = Vec::with_capacity(by_date.len());
    let mut waiting: Vec<&Txn> = Vec::new();
    for i in 0..by_date.len() {
        let t = by_date[i];
        let more_money_later = by_date[i + 1..].iter().any(|x| x.amount > Decimal::ZERO);
        if t.amount < Decimal::ZERO && running + t.amount + extra < a.buffer && more_money_later {
            waiting.push(t);
            continue;
        }
        result.push(t);
        running += t.amount;
        if t.amount > Decimal::ZERO && !waiting.is_empty() {
            let mut still = Vec::new();
            for w in waiting {
                if running + w.amount + extra < a.buffer && more_money_later {
                    still.push(w);
                } else {
                    result.push(w);
                    running += w.amount;
                }
            }
            waiting = still;
        }
    }
    result.extend(waiting);
    result
}

/// Would putting this amount into the account (replacing `replacing` if this is an edit) take it below its
/// safety buffer? Counts transactions that haven't cleared. `on`: the new amount's date (today when not given).
pub fn check_overdraw(b: &Budget, a: &Account, new_amount: Decimal, replacing: Option<&Txn>, on: Option<NaiveDate>) -> Option<OverdrawInfo> {
    if new_amount >= Decimal::ZERO {
        return None;
    }
    let today = schedule::today();
    let mut day = on.unwrap_or(today);
    if day < today {
        day = today;
    }
    let (mut old_amount, mut old_cleared, mut old_counted) = (Decimal::ZERO, Decimal::ZERO, Decimal::ZERO);
    let rep = replacing.filter(|r| r.in_account(&a.id));
    if let Some(r) = rep {
        old_amount = r.amount;
        if r.cleared && has_happened(r) {
            old_cleared = r.amount;
        }
        if r.when() <= day {
            old_counted = r.amount;
        }
        // Editing that makes the amount smaller (less money out) never warns.
        if new_amount >= old_amount {
            return None;
        }
    }
    let total_v = balance_on(b, a, day) - old_counted + new_amount;
    let cleared_only = cleared(b, a) - old_cleared + new_amount;
    let replacing_waits = rep.is_some_and(|r| !r.cleared && has_happened(r));
    let uc = uncleared_count(b, a) - if replacing_waits { 1 } else { 0 };
    let us = uncleared_sum(b, a) - if replacing_waits { old_amount } else { Decimal::ZERO };
    let (mut measure, mut measure_cleared) = (total_v, cleared_only);
    if a.is_credit() {
        if a.credit_limit <= Decimal::ZERO {
            return None;
        }
        measure = a.credit_limit + total_v;
        measure_cleared = a.credit_limit + cleared_only;
    }
    if measure >= a.buffer {
        return None;
    }
    Some(OverdrawInfo {
        account_id: a.id.clone(),
        new_balance: measure,
        buffer: a.buffer,
        shortfall: a.buffer - measure,
        uncleared_count: uc,
        uncleared_sum: us,
        caused_by_uncleared: uc > 0 && measure_cleared >= a.buffer,
        is_credit: a.is_credit(),
    })
}

/// Is the account already below its buffer right now? By how much.
pub fn below_buffer_now(b: &Budget, a: &Account) -> Option<Decimal> {
    let mut measure = total(b, a);
    if a.is_credit() {
        if a.credit_limit <= Decimal::ZERO {
            return None;
        }
        measure += a.credit_limit;
    }
    if measure < a.buffer { Some(a.buffer - measure) } else { None }
}

pub fn attention(b: &Budget) -> Vec<AttentionItem> {
    let mut list = Vec::new();
    for a in b.open_accounts() {
        if let Some(below) = below_buffer_now(b, a) {
            list.push(AttentionItem { urgency: 0, account_id: Some(a.id.clone()), text: s::attention_below_buffer(a, total(b, a), below), ..Default::default() });
            continue;
        }
        if let Some(ahead) = schedule::look_ahead(b, a, b.settings.look_ahead_days) {
            list.push(AttentionItem {
                urgency: 0,
                account_id: Some(a.id.clone()),
                recurring_id: ahead.trigger_id.clone(),
                text: s::attention_look_ahead(b, &ahead),
                ..Default::default()
            });
        }
    }
    for r in schedule::needing_attention(b) {
        list.push(AttentionItem { urgency: 1, account_id: r.account_id.clone(), recurring_id: Some(r.id.clone()), text: s::attention_recurring(b, r), ..Default::default() });
    }
    for a in b.open_accounts() {
        let n = uncleared_count(b, a);
        if n > 0 {
            list.push(AttentionItem { urgency: 3, account_id: Some(a.id.clone()), text: s::attention_waiting(&a.name, n), ..Default::default() });
        }
    }
    for q in &b.import_questions {
        list.push(AttentionItem {
            urgency: 2,
            import_question_id: Some(q.id.clone()),
            account_id: q.account_id.clone(),
            text: s::attention_import_question(b, q),
            ..Default::default()
        });
    }
    if let Some(month) = end_of_month::offer_month(b) {
        let f = end_of_month::figure(b, &month);
        if f.anything_to_offer() {
            list.push(AttentionItem { urgency: 2, is_leftovers: true, text: s::attention_leftovers(&f), ..Default::default() });
        }
    }
    for (basket, over) in baskets::over_plan(b, &baskets::this_month()) {
        list.push(AttentionItem { urgency: 2, text: s::attention_over_plan(&basket, over), basket: Some(basket), ..Default::default() });
    }
    if b.recurring.is_empty() && !b.settings.bills_note_dismissed && b.open_accounts().next().is_some() {
        list.push(AttentionItem { urgency: 4, is_bills_note: true, text: s::NO_BILLS_YET_NOTE.into(), ..Default::default() });
    }
    list.sort_by_key(|i| i.urgency);
    list
}

// ----- transfers -----

/// Makes (or updates) the other side of a transfer so the two always mirror each other. Returns the other side's id.
pub fn mirror_transfer(b: &mut Budget, side_id: &str, other_account_id: &str) -> String {
    let side = b.find_txn(Some(side_id)).expect("exists").clone();
    let from_name = b.find_account(side.account_id.as_deref()).map(|a| a.name.clone()).unwrap_or_default();
    let other_name = b.find_account(Some(other_account_id)).map(|a| a.name.clone()).unwrap_or_default();
    let partner_id = match b.find_txn(side.link_id.as_deref()) {
        Some(p) => p.id.clone(),
        None => {
            let p = Txn { kind: txn_kinds::TRANSFER.into(), cleared: false, ..Txn::default() };
            let id = p.id.clone();
            b.transactions.push(p);
            id
        }
    };
    let p = b.find_txn_mut(&partner_id).expect("just made");
    p.account_id = Some(other_account_id.to_owned());
    p.kind = txn_kinds::TRANSFER.into();
    p.amount = -side.amount;
    p.date = side.date.clone();
    p.memo = side.memo.clone();
    p.category = String::new();
    p.entered_by = side.entered_by.clone();
    p.changed_at = Some(stamp());
    p.link_id = Some(side.id.clone());
    p.payee = if p.amount < Decimal::ZERO { s::transfer_to(&from_name) } else { s::transfer_from(&from_name) };
    let st = b.find_txn_mut(side_id).expect("exists");
    st.link_id = Some(partner_id.clone());
    st.category = String::new();
    st.payee = if st.amount < Decimal::ZERO { s::transfer_to(&other_name) } else { s::transfer_from(&other_name) };
    partner_id
}

pub fn remove_txn(b: &mut Budget, id: &str, also_partner: bool) {
    let Some(t) = b.find_txn(Some(id)).cloned() else { return };
    let partner_id = b.find_txn(t.link_id.as_deref()).map(|p| p.id.clone());
    b.transactions.retain(|x| x.id != t.id);
    // A payment's interest goes with it.
    b.transactions.retain(|x| match x.interest_of.as_deref() {
        Some(of) => !(of == t.id || (also_partner && partner_id.as_deref() == Some(of))),
        None => true,
    });
    // Money put in baskets as this came in goes back out with it.
    b.basket_fills.retain(|f| f.txn_id.as_deref() != Some(t.id.as_str()));
    if let Some(pid) = partner_id {
        if also_partner {
            b.transactions.retain(|x| x.id != pid);
        } else if let Some(p) = b.find_txn_mut(&pid) {
            p.link_id = None;
            p.kind = if p.amount < Decimal::ZERO { txn_kinds::MONEY_OUT.into() } else { txn_kinds::MONEY_IN.into() };
        }
    }
}

pub fn known_payees(b: &Budget) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in b.transactions.iter().filter(|t| !t.is_transfer() && !t.payee.trim().is_empty()) {
        let p = t.payee.trim();
        if !out.iter().any(|x| eq_ci(x, p)) {
            out.push(p.to_owned());
        }
    }
    out.sort_by(|a, b| cmp_ci(a, b));
    out
}

pub fn known_categories(b: &Budget) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in baskets::visible_names(b) {
        if !out.iter().any(|x| eq_ci(x, &c)) {
            out.push(c);
        }
    }
    out.sort_by(|a, b| cmp_ci(a, b));
    out
}

/// The category this payee usually gets (most recent use).
pub fn usual_category(b: &Budget, payee: &str) -> Option<String> {
    if payee.trim().is_empty() {
        return None;
    }
    let mut list: Vec<&Txn> =
        b.transactions.iter().filter(|t| !t.is_transfer() && !t.category.trim().is_empty() && eq_ci(t.payee.trim(), payee.trim())).collect();
    list.sort_by(|a, b| schedule::newest_first(a, b));
    list.first().map(|t| t.category.clone())
}

// ----- speech summaries -----

pub fn account_summary(b: &Budget, a: &Account) -> String {
    let (t, c) = (total(b, a), cleared(b, a));
    if t == c {
        s::summary_all_cleared(&a.name, &money::balance(Some(a), t, true))
    } else {
        s::summary_total_and_cleared(&a.name, &money::balance(Some(a), t, true), &money::balance(Some(a), c, true))
    }
}

pub fn opening_summary(b: &Budget) -> String {
    let accounts: Vec<&Account> = b.open_accounts().collect();
    let mut parts = Vec::new();
    if accounts.is_empty() {
        parts.push(s::NO_ACCOUNTS_YET_SPOKEN.to_owned());
    } else if accounts.len() == 1 {
        parts.push(account_summary(b, accounts[0]));
    } else {
        let mode = b.settings.opening_speech();
        let main = b.find_account(b.settings.main_account_id.as_deref());
        if mode == opening_speech::MAIN_ACCOUNT
            && let Some(m) = main.filter(|m| !m.closed)
        {
            parts.push(account_summary(b, m));
        } else if mode == opening_speech::ALL_TOTAL {
            parts.push(all_accounts_total_said(b));
        } else {
            for a in &accounts {
                parts.push(account_summary(b, a));
            }
            parts.push(all_accounts_total_said(b));
        }
    }
    let att: Vec<AttentionItem> = attention(b).into_iter().filter(|i| !i.is_bills_note).collect();
    if !att.is_empty() {
        parts.push(s::needs_attention_count(att.len() as i32));
        for i in att {
            parts.push(i.text);
        }
    }
    parts.join(" ")
}
