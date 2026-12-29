//! Bills, income and repeating transfers: when they come due, paying them, and looking ahead.

use std::cell::Cell;

use chrono::{Datelike, Local, NaiveDate, Weekday};
use rust_decimal::Decimal;

use crate::{
    dates::{add_days, add_months, days_in_month},
    ledger,
    model::{date_text, frequencies, parse_date, txn_kinds, weekend_rules, Account, Budget, Recurring, Txn},
    s,
    serde_util::{cmp_ci, eq_ci, round2},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DueState {
    Upcoming,
    DueSoon,
    DueToday,
    NotYetPaid,
    Paused,
    CanComeNow,
}

#[derive(Debug, Clone)]
pub struct LookAheadWarning {
    pub account_id: String,
    pub date: NaiveDate,
    /// Total balance then (for a card: available credit).
    pub balance: Decimal,
    /// How far below the buffer.
    pub below: Decimal,
    pub trigger_id: Option<String>,
    /// The bill's name, or an entry dated later's name (such as "Transfer to Sam").
    pub trigger_name: String,
    pub trigger_amount: Decimal,
    /// Expected income in the window was left out.
    pub income_not_counted: bool,
}

thread_local! {
    static TODAY_OVERRIDE: Cell<Option<NaiveDate>> = const { Cell::new(None) };
    static BANK_HOLIDAYS: Cell<bool> = const { Cell::new(false) };
}

pub fn today() -> NaiveDate {
    TODAY_OVERRIDE.with(Cell::get).unwrap_or_else(|| Local::now().date_naive())
}

/// For tests, and for working something out as it was on an earlier day.
pub fn set_today(d: Option<NaiveDate>) {
    TODAY_OVERRIDE.with(|c| c.set(d));
}

pub fn today_override() -> Option<NaiveDate> {
    TODAY_OVERRIDE.with(Cell::get)
}

/// Works something out as it was on an earlier day (balances as of then).
pub fn as_of<T>(day: NaiveDate, work: impl FnOnce() -> T) -> T {
    let was = today_override();
    set_today(Some(day));
    let r = work();
    set_today(was);
    r
}

/// Whether US bank holidays count as days money doesn't move, like weekends. Kept in step with the open budget.
pub fn bank_holidays() -> bool {
    BANK_HOLIDAYS.with(Cell::get)
}

pub fn set_bank_holidays(on: bool) {
    BANK_HOLIDAYS.with(|c| c.set(on));
}

/// The bill, income or repeating transfer a transaction belongs to (either side of a transfer).
pub fn recurring_of<'a>(b: &'a Budget, t: &Txn) -> Option<&'a Recurring> {
    if let Some(r) = b.find_recurring(t.recurring_id.as_deref()) {
        return Some(r);
    }
    let partner = b.find_txn(t.link_id.as_deref())?;
    b.find_recurring(partner.recurring_id.as_deref())
}

pub fn scheduled(r: &Recurring) -> NaiveDate {
    parse_date(r.next_scheduled.as_deref().unwrap_or(""))
}

/// The date the next occurrence is due, after any postponing and the weekend rule.
pub fn due(r: &Recurring) -> NaiveDate {
    if let Some(o) = r.next_date_override.as_deref().filter(|s| !s.is_empty()) {
        return parse_date(o);
    }
    adjust_weekend(scheduled(r), &r.weekend)
}

/// A day banks move money: a weekday, and not a bank holiday when those count.
pub fn is_business_day(d: NaiveDate) -> bool {
    if matches!(d.weekday(), Weekday::Sat | Weekday::Sun) {
        return false;
    }
    !(bank_holidays() && crate::holidays::is_bank_holiday(d))
}

/// Moves a date off a weekend (and a bank holiday, when those count) by the item's rule.
pub fn adjust_weekend(d: NaiveDate, rule: &str) -> NaiveDate {
    if rule != weekend_rules::BEFORE && rule != weekend_rules::AFTER && rule != weekend_rules::NEAREST {
        return d;
    }
    if is_business_day(d) {
        return d;
    }
    let mut before = d;
    while !is_business_day(before) {
        before = add_days(before, -1);
    }
    let mut after = d;
    while !is_business_day(after) {
        after = add_days(after, 1);
    }
    if rule == weekend_rules::BEFORE {
        return before;
    }
    if rule == weekend_rules::AFTER {
        return after;
    }
    if (d - before).num_days() <= (after - d).num_days() { before } else { after }
}

pub const MAX_EARLY_DAYS: i32 = 3;

/// The earliest it can show up: so many business days before the due date.
pub fn earliest_for(due: NaiveDate, weekdays: i32) -> NaiveDate {
    let mut d = due;
    let mut left = weekdays.clamp(0, MAX_EARLY_DAYS);
    while left > 0 {
        d = add_days(d, -1);
        if is_business_day(d) {
            left -= 1;
        }
    }
    d
}

pub fn earliest(r: &Recurring) -> NaiveDate {
    earliest_for(due(r), r.early_days)
}

/// How many days a date is from the time it could show up: 0 anywhere from the earliest day through the due date.
pub fn days_from_window(r: &Recurring, d: NaiveDate) -> f64 {
    let due = due(r);
    let earliest = earliest(r);
    if d < earliest {
        return (earliest - d).num_days() as f64;
    }
    if d > due {
        return (d - due).num_days() as f64;
    }
    0.0
}

fn on_day(year: i32, month: u32, day: i32, last_day: bool) -> NaiveDate {
    let dim = days_in_month(year, month) as i32;
    let d = if last_day { dim } else { day.clamp(1, dim) };
    NaiveDate::from_ymd_opt(year, month, d as u32).expect("valid")
}

fn add_months_keep_day(d: NaiveDate, months: i32, day: i32, last_day: bool) -> NaiveDate {
    let m = add_months(d.with_day(1).expect("valid"), months);
    on_day(m.year(), m.month(), if day <= 0 { d.day() as i32 } else { day }, last_day)
}

/// The scheduled date after this one.
pub fn next_after(r: &Recurring, scheduled: NaiveDate) -> NaiveDate {
    match r.frequency.as_str() {
        frequencies::WEEKLY => add_days(scheduled, 7),
        frequencies::EVERY_TWO_WEEKS => add_days(scheduled, 14),
        frequencies::YEARLY => add_months_keep_day(scheduled, 12, r.day_of_month, r.last_day_of_month),
        frequencies::TWICE_A_MONTH => {
            let mut candidates = Vec::new();
            for k in 0..=2 {
                let m = add_months(scheduled.with_day(1).expect("valid"), k);
                candidates.push(on_day(m.year(), m.month(), r.day_of_month, false));
                candidates.push(on_day(m.year(), m.month(), r.second_day, r.last_day_of_month));
            }
            candidates.into_iter().filter(|c| *c > scheduled).min().expect("one is later")
        }
        frequencies::CUSTOM => {
            let n = r.custom_every.max(1);
            match r.custom_unit.as_str() {
                "days" => add_days(scheduled, n as i64),
                "weeks" => add_days(scheduled, 7 * n as i64),
                _ => add_months_keep_day(scheduled, n, r.day_of_month, r.last_day_of_month),
            }
        }
        _ => add_months_keep_day(scheduled, 1, r.day_of_month, r.last_day_of_month),
    }
}

/// Sets the schedule from the first date the user chose.
pub fn start(r: &mut Recurring, mut first: NaiveDate) {
    if r.day_of_month <= 0 || r.frequency != frequencies::TWICE_A_MONTH {
        r.day_of_month = first.day() as i32;
    }
    if r.last_day_of_month && r.frequency != frequencies::TWICE_A_MONTH {
        first = on_day(first.year(), first.month(), 31, true);
    }
    r.next_scheduled = Some(date_text(first));
    r.next_date_override = None;
    r.next_amount_override = None;
}

pub fn state(r: &Recurring) -> DueState {
    if r.paused {
        return DueState::Paused;
    }
    let days = (due(r) - today()).num_days();
    if days < 0 {
        return DueState::NotYetPaid;
    }
    if days == 0 {
        return DueState::DueToday;
    }
    if r.early_days > 0 && earliest(r) <= today() {
        return DueState::CanComeNow;
    }
    if days <= r.remind_days as i64 {
        return DueState::DueSoon;
    }
    DueState::Upcoming
}

/// Newest first by date, then by when entered: the order "most recent" means everywhere.
pub fn newest_first(a: &Txn, b: &Txn) -> std::cmp::Ordering {
    b.date.cmp(&a.date).then_with(|| b.created_at.as_deref().unwrap_or("").cmp(a.created_at.as_deref().unwrap_or("")))
}

/// The most recent transaction that paid or received this item.
pub fn last_payment<'a>(b: &'a Budget, r: &Recurring) -> Option<&'a Txn> {
    let mut list: Vec<&Txn> =
        b.transactions.iter().filter(|t| t.recurring_id.as_deref() == Some(r.id.as_str()) && (!r.is_transfer() || t.amount < Decimal::ZERO)).collect();
    list.sort_by(|a, b| newest_first(a, b));
    list.first().copied()
}

/// Moves on to the next occurrence (after paying, receiving or skipping).
pub fn advance(r: &mut Recurring) {
    r.next_scheduled = Some(date_text(next_after(r, scheduled(r))));
    r.next_date_override = None;
    r.next_amount_override = None;
}

/// Records this occurrence as paid or received: a transaction waiting to clear, then on to the next one.
/// Returns the new transaction's id.
pub fn mark_paid(b: &mut Budget, recurring_id: &str, amount: Decimal, date: NaiveDate, memo: Option<&str>) -> String {
    let r = b.find_recurring(Some(recurring_id)).expect("exists").clone();
    let account = b.find_account(r.account_id.as_deref()).map(|a| a.id.clone());
    let amount = amount.abs();
    let mut t = Txn {
        account_id: account,
        date: date_text(date),
        payee: r.name.clone(),
        category: if r.is_transfer() { String::new() } else { r.category.clone() },
        memo: memo.unwrap_or("").to_owned(),
        recurring_id: Some(r.id.clone()),
        occurrence_date: r.next_scheduled.clone(),
        cleared: false,
        ..Txn::default()
    };
    if r.is_income() {
        t.amount = amount;
        t.kind = txn_kinds::MONEY_IN.into();
    } else {
        t.amount = -amount;
        t.kind = if r.is_transfer() { txn_kinds::TRANSFER.into() } else { txn_kinds::MONEY_OUT.into() };
    }
    let id = t.id.clone();
    b.transactions.push(t);
    if r.is_transfer() {
        let to = r.to_account_id.clone().unwrap_or_default();
        let partner = ledger::mirror_transfer(b, &id, &to);
        if let Some(p) = b.find_txn_mut(&partner) {
            p.recurring_id = Some(r.id.clone());
            p.occurrence_date = r.next_scheduled.clone();
        }
    }
    if let Some(rm) = b.find_recurring_mut(recurring_id) {
        advance(rm);
    }
    id
}

/// The payment P would take back: the one made for the occurrence just before the current one, still
/// waiting to clear, while the current one isn't due yet. Otherwise None (P pays instead).
pub fn payment_to_take_back<'a>(b: &'a Budget, r: &Recurring) -> Option<&'a Txn> {
    if r.paused || state(r) != DueState::Upcoming {
        return None;
    }
    let last = last_payment(b, r)?;
    if last.cleared || last.occurrence_date.as_deref().unwrap_or("").is_empty() {
        return None;
    }
    if next_after(r, parse_date(last.occurrence_date.as_deref().unwrap_or(""))) != scheduled(r) {
        return None;
    }
    if let Some(p) = b.find_txn(last.link_id.as_deref())
        && p.cleared
    {
        return None;
    }
    Some(last)
}

/// Removes the payment and puts the bill back to that occurrence.
pub fn take_back(b: &mut Budget, recurring_id: &str, payment_id: &str) {
    let occ = b.find_txn(Some(payment_id)).and_then(|t| t.occurrence_date.clone());
    if let Some(r) = b.find_recurring_mut(recurring_id) {
        r.next_scheduled = occ;
        r.next_date_override = None;
        r.next_amount_override = None;
    }
    ledger::remove_txn(b, payment_id, true);
}

/// For an amount that changes: the average of the last few payments (or receipts), and how many.
pub fn suggest_estimate(b: &Budget, r: &Recurring) -> (Option<Decimal>, usize) {
    let name = r.name.trim();
    let mut paid: Vec<&Txn> = b
        .transactions
        .iter()
        .filter(|t| {
            (if r.is_income() { t.amount > Decimal::ZERO } else { t.amount < Decimal::ZERO })
                && (t.recurring_id.as_deref() == Some(r.id.as_str()) || (!t.is_transfer() && !name.is_empty() && eq_ci(t.payee.trim(), name)))
        })
        .collect();
    paid.sort_by(|a, b| newest_first(a, b));
    paid.truncate(3);
    let count = paid.len();
    if count == 0 {
        return (None, 0);
    }
    let sum: Decimal = paid.iter().map(|t| t.amount.abs()).sum();
    (Some(round2(sum / Decimal::from(count))), count)
}

/// Each occurrence (date and amount into or out of this account) from now through the window.
fn events(r: &Recurring, a: &Account, until: NaiveDate, count_income: bool) -> Vec<(NaiveDate, Decimal)> {
    let mut out = Vec::new();
    if r.paused {
        return out;
    }
    let mine = |x: &Option<String>| x.as_deref() == Some(a.id.as_str());
    let sign = if r.is_bill() && mine(&r.account_id) || r.is_transfer() && mine(&r.account_id) {
        Decimal::NEGATIVE_ONE
    } else if r.is_transfer() && mine(&r.to_account_id) || r.is_income() && mine(&r.account_id) {
        if !count_income {
            return out;
        }
        Decimal::ONE
    } else {
        return out;
    };
    // Money going out that can come early is counted from the earliest day it could; money coming in
    // only from its due date. Both are the safe way round.
    let early = sign < Decimal::ZERO && !r.is_transfer();
    let mut sched = scheduled(r);
    let mut due_on = due(r);
    let mut amount = r.next_amount();
    for _ in 0..400 {
        let when = if early { earliest_for(due_on, r.early_days) } else { due_on };
        if when > until {
            break;
        }
        out.push((if when < today() { today() } else { when }, sign * amount));
        sched = next_after(r, sched);
        due_on = adjust_weekend(sched, &r.weekend);
        amount = r.amount;
    }
    out
}

fn has_expected_income(b: &Budget, a: &Account, until: NaiveDate) -> bool {
    b.recurring.iter().any(|r| {
        !r.paused
            && ((r.is_income() && r.account_id.as_deref() == Some(a.id.as_str())) || (r.is_transfer() && r.to_account_id.as_deref() == Some(a.id.as_str())))
            && due(r) <= until
    })
}

/// Would bills and transfers coming up in the next few days take this account below its safety buffer?
pub fn look_ahead(b: &Budget, a: &Account, days: i32) -> Option<LookAheadWarning> {
    let until = add_days(today(), days as i64);
    let count_income = b.settings.count_expected_income;
    // (date, amount, the bill, or the entry dated later)
    let mut ev: Vec<(NaiveDate, Decimal, Option<&Recurring>, Option<&Txn>)> = Vec::new();
    for r in &b.recurring {
        for (d, amt) in events(r, a, until, count_income) {
            ev.push((d, amt, Some(r), None));
        }
    }
    for t in ledger::of(b, a) {
        if !ledger::has_happened(t) && t.when() <= until && (t.amount < Decimal::ZERO || count_income) {
            ev.push((t.when(), t.amount, None, Some(t)));
        }
    }
    if ev.is_empty() {
        return None;
    }
    // On the same day, money out is counted before money in, to be safe.
    ev.sort_by(|x, y| x.0.cmp(&y.0).then(x.1.cmp(&y.1)));
    let mut balance = ledger::total(b, a);
    let extra = if a.is_credit() { a.credit_limit } else { Decimal::ZERO };
    if a.is_credit() && a.credit_limit <= Decimal::ZERO {
        return None;
    }
    for (d, amt, r, t) in ev {
        balance += amt;
        if amt < Decimal::ZERO && balance + extra < a.buffer {
            return Some(LookAheadWarning {
                account_id: a.id.clone(),
                date: d,
                balance: balance + extra,
                below: a.buffer - (balance + extra),
                trigger_id: r.map(|r| r.id.clone()),
                trigger_amount: -amt,
                trigger_name: match (r, t) {
                    (Some(r), _) => r.name.clone(),
                    (None, Some(t)) => s::later_entry_name(t),
                    _ => String::new(),
                },
                income_not_counted: !count_income && has_expected_income(b, a, until),
            });
        }
    }
    None
}

/// Bills due soon or not yet paid, and income expected today or earlier, soonest first.
pub fn needing_attention(b: &Budget) -> Vec<&Recurring> {
    let mut list: Vec<&Recurring> = b
        .recurring
        .iter()
        .filter(|r| {
            let s = state(r);
            if s == DueState::Paused || s == DueState::Upcoming {
                return false;
            }
            if r.is_income() {
                return matches!(s, DueState::DueToday | DueState::NotYetPaid | DueState::CanComeNow);
            }
            b.find_account(r.account_id.as_deref()).is_some_and(|a| !a.closed)
        })
        .collect();
    list.sort_by(|x, y| due(x).cmp(&due(y)).then_with(|| cmp_ci(&x.name, &y.name)));
    list
}

pub fn in_order(b: &Budget) -> Vec<&Recurring> {
    let mut list: Vec<&Recurring> = b.recurring.iter().collect();
    list.sort_by(|x, y| x.paused.cmp(&y.paused).then(due(x).cmp(&due(y))).then_with(|| cmp_ci(&x.name, &y.name)));
    list
}

/// The next bill (not income) due for this account, for the quick status.
pub fn next_bill<'a>(b: &'a Budget, a: &Account) -> Option<&'a Recurring> {
    let mut best: Option<&Recurring> = None;
    for r in b.recurring.iter().filter(|r| !r.paused && !r.is_income() && r.account_id.as_deref() == Some(a.id.as_str())) {
        // The first of the soonest, as OrderBy then First picks.
        if best.is_none_or(|x| due(r) < due(x)) {
            best = Some(r);
        }
    }
    best
}
