//! The order things are shown in: an account's transactions, and accounts on Home.

use std::cmp::Ordering;

use rust_decimal::Decimal;

use crate::{
    ledger,
    model::{account_types, txn_kinds, Account, Budget, Txn},
    s,
    serde_util::cmp_ci,
    storage::{account_sorts, txn_sorts, AppSettings},
};

pub mod register_columns {
    pub const PAYEE: &str = "payee";
    pub const AMOUNT: &str = "amount";
    pub const TYPE: &str = "type";
    pub const DATE: &str = "date";
    pub const STATUS: &str = "status";
    pub const CATEGORY: &str = "category";
    pub const MEMO: &str = "memo";
    pub const BALANCE: &str = "balance";
    pub const ENTERED_BY: &str = "enteredby";
    pub const ALL: [&str; 9] = [PAYEE, AMOUNT, TYPE, DATE, STATUS, CATEGORY, MEMO, BALANCE, ENTERED_BY];
    /// What the account screen showed before columns could be chosen.
    pub const DEFAULT: [&str; 7] = [PAYEE, AMOUNT, TYPE, DATE, STATUS, CATEGORY, BALANCE];
}

/// The columns to show, in order: the saved choice, cleaned up, or the default when there's none.
pub fn chosen_columns(app: &AppSettings) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    for c in &app.register_columns {
        if register_columns::ALL.contains(&c.as_str()) && !list.contains(c) {
            list.push(c.clone());
        }
    }
    if list.is_empty() { register_columns::DEFAULT.iter().map(|c| (*c).to_owned()).collect() } else { list }
}

/// The account's transactions in the order to show them. `in_date_order` is oldest first, as the ledger
/// keeps them. Rows that tie are always newest first.
pub fn sort_txns<'a>(in_date_order: &[&'a Txn], sort_by: &str, reversed: bool) -> Vec<&'a Txn> {
    let mut idx: Vec<usize> = (0..in_date_order.len()).collect();
    let t = |i: usize| in_date_order[i];
    let primary = |a: usize, b: usize| -> Ordering {
        let (x, y) = (t(a), t(b));
        match sort_by {
            txn_sorts::PAYEE => {
                let o = cmp_ci(&x.payee, &y.payee);
                if reversed { o.reverse() } else { o }
            }
            txn_sorts::AMOUNT => {
                let o = x.amount.abs().cmp(&y.amount.abs());
                if reversed { o } else { o.reverse() }
            }
            txn_sorts::CATEGORY => {
                let none = |c: &str| if c.is_empty() { 1 } else { 0 };
                none(&x.category).cmp(&none(&y.category)).then_with(|| {
                    let o = cmp_ci(&x.category, &y.category);
                    if reversed { o.reverse() } else { o }
                })
            }
            txn_sorts::STATUS => {
                let k = |c: bool| if reversed { if c { 0 } else { 1 } } else if c { 1 } else { 0 };
                k(x.cleared).cmp(&k(y.cleared))
            }
            _ => Ordering::Equal,
        }
    };
    match sort_by {
        txn_sorts::PAYEE | txn_sorts::AMOUNT | txn_sorts::CATEGORY | txn_sorts::STATUS => {
            idx.sort_by(|&a, &b| primary(a, b).then(b.cmp(&a)));
            idx.into_iter().map(t).collect()
        }
        _ => {
            let mut v: Vec<&Txn> = in_date_order.to_vec();
            if !reversed {
                v.reverse();
            }
            v
        }
    }
}

/// Open accounts in the order to show them.
pub fn sort_accounts<'a>(b: &'a Budget, sort_by: &str, reversed: bool) -> Vec<&'a Account> {
    let open: Vec<&Account> = b.open_accounts().collect();
    let mut idx: Vec<usize> = (0..open.len()).collect();
    match sort_by {
        account_sorts::NAME => idx.sort_by(|&x, &y| cmp_ci(&open[x].name, &open[y].name).then(x.cmp(&y))),
        account_sorts::BALANCE => idx.sort_by(|&x, &y| ledger::total(b, open[y]).cmp(&ledger::total(b, open[x])).then(x.cmp(&y))),
        account_sorts::TYPE => {
            let rank = |a: &Account| account_types::ALL.iter().position(|t| *t == a.kind).unwrap_or(0);
            idx.sort_by(|&x, &y| rank(open[x]).cmp(&rank(open[y])).then(x.cmp(&y)));
        }
        _ => {}
    }
    let mut list: Vec<&Account> = idx.into_iter().map(|i| open[i]).collect();
    if reversed {
        list.reverse();
    }
    list
}

/// Moves an open account one place up (-1) or down (+1) among the open accounts, in your own order.
pub fn move_account(b: &mut Budget, id: &str, direction: i32) -> bool {
    let open: Vec<String> = b.open_accounts().map(|a| a.id.clone()).collect();
    let Some(i) = open.iter().position(|x| x == id) else { return false };
    let j = i as i32 + direction;
    if j < 0 || j as usize >= open.len() {
        return false;
    }
    let x = b.accounts.iter().position(|a| a.id == id).expect("there");
    let y = b.accounts.iter().position(|a| a.id == open[j as usize]).expect("there");
    b.accounts.swap(x, y);
    true
}

// ----- deleting an account for good -----

#[derive(Debug, Default, Clone, Copy)]
pub struct DeleteSummary {
    pub transactions: usize,
    pub recurring: usize,
    pub goals: usize,
    pub transfers: usize,
}

/// What deleting an account would remove.
pub fn delete_summary(b: &Budget, id: &str) -> DeleteSummary {
    let mine: Vec<&Txn> = b.transactions.iter().filter(|t| t.in_account(id)).collect();
    let ids: std::collections::HashSet<&str> = mine.iter().map(|t| t.id.as_str()).collect();
    DeleteSummary {
        transactions: mine.len(),
        recurring: b.recurring.iter().filter(|r| r.account_id.as_deref() == Some(id) || r.to_account_id.as_deref() == Some(id)).count(),
        goals: b.goals.iter().filter(|g| g.account_id.as_deref() == Some(id)).count(),
        transfers: b.transactions.iter().filter(|t| !t.in_account(id) && t.link_id.as_deref().is_some_and(|l| ids.contains(l))).count(),
    }
}

/// Removes the account and its transactions, bills, income, transfers and goals. The other side of a
/// transfer stays in its own account as an ordinary transaction.
pub fn delete_account(b: &mut Budget, id: &str) {
    let Some(name) = b.find_account(Some(id)).map(|a| a.name.clone()) else { return };
    let mine: std::collections::HashSet<String> = b.transactions.iter().filter(|t| t.in_account(id)).map(|t| t.id.clone()).collect();
    for t in b.transactions.iter_mut().filter(|t| !t.in_account(id) && t.link_id.as_ref().is_some_and(|l| mine.contains(l))) {
        t.link_id = None;
        t.kind = if t.amount < Decimal::ZERO { txn_kinds::MONEY_OUT.into() } else { txn_kinds::MONEY_IN.into() };
        if t.payee.trim().is_empty() {
            t.payee = s::transfer_with_deleted(t.amount < Decimal::ZERO, &name);
        }
    }
    b.transactions.retain(|t| !t.in_account(id));
    let rec: std::collections::HashSet<String> = b
        .recurring
        .iter()
        .filter(|r| r.account_id.as_deref() == Some(id) || r.to_account_id.as_deref() == Some(id))
        .map(|r| r.id.clone())
        .collect();
    b.recurring.retain(|r| !rec.contains(&r.id));
    for t in b.transactions.iter_mut().filter(|t| t.recurring_id.as_ref().is_some_and(|r| rec.contains(r))) {
        t.recurring_id = None;
        t.occurrence_date = None;
    }
    let goals: std::collections::HashSet<String> = b.goals.iter().filter(|g| g.account_id.as_deref() == Some(id)).map(|g| g.id.clone()).collect();
    b.goals.retain(|g| !goals.contains(&g.id));
    for t in b.transactions.iter_mut().filter(|t| t.goal_id.as_ref().is_some_and(|g| goals.contains(g))) {
        t.goal_id = None;
    }
    b.goal_moves.retain(|m| m.account_id.as_deref() != Some(id));
    b.import_questions.retain(|q| q.account_id.as_deref() != Some(id));
    if b.settings.main_account_id.as_deref() == Some(id) {
        b.settings.main_account_id = None;
    }
    b.accounts.retain(|a| a.id != id);
}
