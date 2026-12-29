//! Savings goals, paying down debts, and the goal calculator.

use std::collections::HashSet;

use chrono::{Datelike, NaiveDate};
use rust_decimal::{prelude::ToPrimitive, Decimal};

use crate::{
    ledger,
    model::{goal_kinds, parse_date, Account, Budget, Goal},
    schedule,
    serde_util::cmp_ci,
};

const ZERO: Decimal = Decimal::ZERO;

pub fn is_shared(g: &Goal) -> bool {
    g.kind != goal_kinds::DEBT && !g.whole_account
}

/// How much is saved toward the goal (for a debt: how much has been paid down).
pub fn saved(b: &Budget, g: &Goal) -> Decimal {
    let Some(a) = b.find_account(g.account_id.as_deref()) else { return ZERO };
    if g.kind == goal_kinds::DEBT {
        let owed = -ledger::total(b, a);
        return (g.start_owed - owed).max(ZERO);
    }
    if g.whole_account {
        return ledger::total(b, a);
    }
    let in_txns: Decimal =
        b.transactions.iter().filter(|t| t.account_id == g.account_id && t.goal_id.as_deref() == Some(g.id.as_str())).map(|t| t.amount).sum();
    let to: Decimal = b.goal_moves.iter().filter(|m| m.to_goal_id.as_deref() == Some(g.id.as_str())).map(|m| m.amount).sum();
    let from: Decimal = b.goal_moves.iter().filter(|m| m.from_goal_id.as_deref() == Some(g.id.as_str())).map(|m| m.amount).sum();
    in_txns + to - from
}

/// Goals that share this account (each holding part of it).
pub fn shared_in<'a>(b: &'a Budget, account_id: &str) -> Vec<&'a Goal> {
    let mut v: Vec<&Goal> = b.goals.iter().filter(|g| g.account_id.as_deref() == Some(account_id) && is_shared(g)).collect();
    v.sort_by(|x, y| cmp_ci(&x.name, &y.name));
    v
}

/// Money in the account that isn't in any of its goals. That's fine; it's simply not assigned.
pub fn not_in_a_goal(b: &Budget, a: &Account) -> Decimal {
    ledger::total(b, a) - shared_in(b, &a.id).iter().map(|g| saved(b, g)).sum::<Decimal>()
}

pub fn percent(b: &Budget, g: &Goal) -> i32 {
    if g.target <= ZERO {
        return 0;
    }
    let p = (saved(b, g) / g.target * Decimal::from(100)).floor();
    p.clamp(ZERO, Decimal::from(100)).to_i32().unwrap_or(0)
}

pub fn is_reached(b: &Budget, g: &Goal) -> bool {
    g.target > ZERO && saved(b, g) >= g.target
}

/// Goals at or past their target, for noticing the moment one is reached.
pub fn reached_ids(b: &Budget) -> HashSet<String> {
    b.goals.iter().filter(|g| is_reached(b, g)).map(|g| g.id.clone()).collect()
}

pub fn months_until(target: NaiveDate) -> i32 {
    let today = schedule::today();
    let months = (target.year() - today.year()) * 12 + target.month() as i32 - today.month() as i32;
    months.max(1)
}

/// For a goal with a date: what it takes each month from here, and over how many months.
pub fn monthly_to_date(b: &Budget, g: &Goal) -> Option<(Decimal, i32)> {
    let date = g.target_date.as_deref().filter(|d| !d.is_empty())?;
    let left = g.target - saved(b, g);
    if left <= ZERO {
        return None;
    }
    let months = months_until(parse_date(date));
    Some(((left / Decimal::from(months) * Decimal::from(100)).ceil() / Decimal::from(100), months))
}

// ----- the goal calculator -----

/// Months to reach the target saving this much a month, with optional yearly interest. -1 if it never gets there.
pub fn months_to_reach(target: Decimal, saved: Decimal, monthly: Decimal, yearly_rate_percent: Decimal) -> i32 {
    if saved >= target {
        return 0;
    }
    let mut bal = saved.to_f64().unwrap_or(0.0);
    let r = yearly_rate_percent.to_f64().unwrap_or(0.0) / 100.0 / 12.0;
    let m = monthly.to_f64().unwrap_or(0.0);
    let t = target.to_f64().unwrap_or(0.0);
    for n in 1..=1200 {
        bal = bal * (1.0 + r) + m;
        if bal >= t - 0.005 {
            return n;
        }
    }
    -1
}

/// How much to save each month to reach the target in this many months, with optional yearly interest.
pub fn monthly_needed(target: Decimal, saved: Decimal, months: i32, yearly_rate_percent: Decimal) -> Decimal {
    let months = if months <= 0 { 1 } else { months };
    let i = yearly_rate_percent.to_f64().unwrap_or(0.0) / 100.0 / 12.0;
    let n = months as f64;
    let (t, s) = (target.to_f64().unwrap_or(0.0), saved.to_f64().unwrap_or(0.0));
    let m = if i == 0.0 {
        (t - s) / n
    } else {
        let grow = (1.0 + i).powf(n);
        (t - s * grow) * i / (grow - 1.0)
    };
    let m = crate::serde_util::dec_from_f64(m);
    ((m * Decimal::from(100)).ceil() / Decimal::from(100)).max(ZERO)
}
