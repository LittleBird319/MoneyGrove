//! Leftover money at the end of the month: what's free to move to a goal or savings.

use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;

use crate::{
    baskets,
    dates::{add_days, add_months},
    goals, ledger,
    model::{account_types, budget_styles, date_text, parse_date, txn_kinds, Account, BasketMove, Budget, Goal, GoalMove},
    schedule,
    serde_util::cmp_ci,
    txn_editor::{self, TxnDraft},
};

const ZERO: Decimal = Decimal::ZERO;

/// Where leftover money can go: a goal, or a savings account (not in a goal).
#[derive(Debug, Clone)]
pub enum LeftoverTarget {
    Goal(String),
    Savings(String),
}

/// Everything the end-of-month offer shows, worked out at one moment.
#[derive(Debug, Clone, Default)]
pub struct LeftoverFigures {
    /// "yyyy-MM": the month that is ending or has just ended.
    pub month: String,
    /// Where free money is moved from.
    pub main: Option<Account>,
    pub balance: Decimal,
    pub buffer: Decimal,
    pub bills_ahead: Decimal,
    pub in_baskets: Decimal,
    pub in_goals: Decimal,
    pub next_income: Option<NaiveDate>,
    /// Free to move: never below zero.
    pub free: Decimal,
    /// Bills that came in under their estimates this month.
    pub saved_on_bills: Decimal,
    /// The part of that still free to move.
    pub saved_shown: Decimal,
    pub basket_leftovers: Vec<(String, Decimal)>,
    pub goals: Vec<Goal>,
    pub savings_accounts: Vec<Account>,
}

impl LeftoverFigures {
    pub fn left_over(&self) -> Decimal {
        self.free - self.saved_shown
    }
    pub fn basket_total(&self) -> Decimal {
        self.basket_leftovers.iter().map(|x| x.1).sum()
    }
    pub fn has_targets(&self) -> bool {
        !self.goals.is_empty() || !self.savings_accounts.is_empty()
    }
    pub fn anything_to_offer(&self) -> bool {
        self.main.is_some() && self.has_targets() && (self.free > ZERO || self.basket_total() > ZERO)
    }
}

/// The month the leftovers belong to: this month on its last day, otherwise last month.
pub fn month_for(today: NaiveDate) -> String {
    if add_days(today, 1).month() != today.month() { baskets::month_key(today) } else { baskets::month_key(add_months(today, -1)) }
}

/// The month to offer leftovers for right now. The offer comes from the last day of the month until the
/// first income of the new month arrives, and only until it's been answered or dismissed.
pub fn offer_month(b: &Budget) -> Option<String> {
    if b.open_accounts().next().is_none() {
        return None;
    }
    let today = schedule::today();
    let month = month_for(today);
    if b.settings.leftovers_done_month.as_deref() == Some(month.as_str()) {
        return None;
    }
    let start = baskets::month_start(&month);
    if !b.accounts.iter().any(|a| parse_date(&a.starting_date) < add_months(start, 1)) {
        return None;
    }
    if month != baskets::this_month() {
        b.settings.leftovers_done_month.as_ref()?;
        let first_of_new = date_text(add_months(start, 1));
        let income_arrived = b.transactions.iter().any(|t| t.kind == txn_kinds::MONEY_IN && t.amount > ZERO && t.date.as_str() >= first_of_new.as_str());
        if income_arrived {
            return None;
        }
    }
    Some(month)
}

pub fn main_account(b: &Budget) -> Option<&Account> {
    if let Some(m) = b.find_account(b.settings.main_account_id.as_deref())
        && !m.closed
        && m.kind != account_types::SAVINGS
        && !m.is_credit()
    {
        return Some(m);
    }
    b.open_accounts().find(|a| a.kind == account_types::CHECKING).or_else(|| b.open_accounts().find(|a| a.kind == account_types::CASH))
}

pub fn figure(b: &Budget, month: &str) -> LeftoverFigures {
    let main = main_account(b).cloned();
    let mut f = LeftoverFigures { month: month.to_owned(), main: main.clone(), ..Default::default() };
    let mut gl: Vec<Goal> = b
        .goals
        .iter()
        .filter(|g| !goals::is_reached(b, g))
        .filter(|g| b.find_account(g.account_id.as_deref()).is_some_and(|a| !a.closed))
        .cloned()
        .collect();
    gl.sort_by(|x, y| cmp_ci(&x.name, &y.name));
    f.goals = gl;
    f.savings_accounts =
        b.open_accounts().filter(|a| a.kind == account_types::SAVINGS && main.as_ref().is_none_or(|m| a.id != m.id)).cloned().collect();
    let Some(main) = main else { return f };
    let today = schedule::today();
    let this = baskets::this_month();

    f.balance = ledger::total(b, &main);
    f.buffer = main.buffer;

    let incomes: Vec<NaiveDate> =
        b.recurring.iter().filter(|r| r.is_income() && !r.paused && r.account_id.as_deref() == Some(main.id.as_str())).map(schedule::due).collect();
    f.next_income = incomes.into_iter().min();
    let until = match f.next_income {
        Some(n) => {
            if n < today {
                today
            } else {
                n
            }
        }
        None => add_days(today, 30),
    };
    for r in b.recurring.iter().filter(|r| !r.is_income() && !r.paused && r.account_id.as_deref() == Some(main.id.as_str())) {
        let mut sched = schedule::scheduled(r);
        let mut due = schedule::due(r);
        let mut amount = r.next_amount();
        let mut guard = 0;
        while guard < 400 && due < until {
            f.bills_ahead += amount;
            sched = schedule::next_after(r, sched);
            due = schedule::adjust_weekend(sched, &r.weekend);
            amount = r.amount;
            guard += 1;
        }
    }

    let baskets_style = baskets::style(b) == budget_styles::BASKETS;
    if baskets_style {
        f.in_baskets = baskets::all(b).iter().map(|c| (baskets::left(b, &c.name, &this) - baskets::expected_counted(b, &c.name, &this)).max(ZERO)).sum();
    }
    for g in b.goals.iter().filter(|g| g.account_id.as_deref() == Some(main.id.as_str())) {
        f.in_goals += if g.whole_account { f.balance.max(ZERO) } else { goals::saved(b, g).max(ZERO) };
    }
    f.free = (f.balance - f.buffer - f.bills_ahead - f.in_baskets - f.in_goals).max(ZERO);

    for r in b.recurring.iter().filter(|r| r.is_bill() && r.amount_varies && r.account_id.as_deref() == Some(main.id.as_str())) {
        for t in b.transactions.iter().filter(|t| t.recurring_id.as_deref() == Some(r.id.as_str()) && t.amount < ZERO && t.date.starts_with(month)) {
            f.saved_on_bills += (r.amount - (-t.amount)).max(ZERO);
        }
    }
    f.saved_shown = f.saved_on_bills.min(f.free);

    if baskets_style {
        for c in baskets::all(b) {
            if c.resets_each_month {
                continue;
            }
            let mut l = baskets::left(b, &c.name, month) - baskets::expected_counted(b, &c.name, month);
            if month != this {
                l = l.min(baskets::left(b, &c.name, &this) - baskets::expected_counted(b, &c.name, &this));
            }
            if l > ZERO {
                f.basket_leftovers.push((c.name.clone(), l));
            }
        }
    }
    f
}

/// Puts money from the main account toward a goal or into savings. Returns the amount moved.
pub fn move_to(b: &mut Budget, main_id: &str, target: &LeftoverTarget, amount: Decimal, memo: &str) -> Decimal {
    if amount <= ZERO {
        return ZERO;
    }
    let today = schedule::today();
    let draft = |other: &str| TxnDraft {
        kind: txn_editor::KIND_TRANSFER_OUT.into(),
        amount,
        other_account_id: Some(other.to_owned()),
        date: today,
        memo: memo.to_owned(),
        ..TxnDraft::default()
    };
    match target {
        LeftoverTarget::Goal(gid) => {
            let Some(g) = b.find_goal(Some(gid)).cloned() else { return ZERO };
            let acc = g.account_id.clone().unwrap_or_default();
            if acc == main_id {
                // The goal is kept in this same account: no money leaves, it's just set aside for the goal.
                b.goal_moves.push(GoalMove { date: date_text(today), account_id: Some(main_id.to_owned()), from_goal_id: None, to_goal_id: Some(g.id.clone()), amount });
                return amount;
            }
            let t = txn_editor::apply(b, main_id, &draft(&acc), None, true);
            let partner = b.find_txn(Some(&t)).and_then(|t| t.link_id.clone());
            if let Some(pid) = partner
                && goals::is_shared(&g)
                && let Some(p) = b.find_txn_mut(&pid)
            {
                p.goal_id = Some(g.id.clone());
            }
            amount
        }
        LeftoverTarget::Savings(sid) => {
            txn_editor::apply(b, main_id, &draft(sid), None, true);
            amount
        }
    }
}

/// Takes leftovers out of the chosen baskets for the month and moves the money. Stops when the account has
/// no more to give above its safety buffer. Returns what was moved, and what had to be left behind.
pub fn move_baskets(b: &mut Budget, main_id: &str, month: &str, chosen: &[(String, Decimal)], target: &LeftoverTarget, memo: &str) -> (Decimal, Decimal) {
    let Some(main) = b.find_account(Some(main_id)).cloned() else { return (ZERO, ZERO) };
    let room = (ledger::total(b, &main) - main.buffer).max(ZERO);
    let mut moved = ZERO;
    let mut could_not = ZERO;
    for (basket, value) in chosen {
        let take = (*value).min(room - moved);
        if take < *value {
            could_not += *value - take.max(ZERO);
        }
        if take <= ZERO {
            continue;
        }
        b.basket_moves.push(BasketMove { month: Some(month.to_owned()), from: Some(basket.clone()), to: Some(String::new()), amount: take });
        moved += take;
    }
    if moved > ZERO {
        move_to(b, main_id, target, moved, memo);
    }
    (moved, could_not)
}
