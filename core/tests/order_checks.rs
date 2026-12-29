//! The C# Money Grove's OrderTests, ported.

use chrono::NaiveDate;
use moneygrove_core::{
    ledger,
    list_order::{self, register_columns},
    model::*,
    schedule,
    storage::{self, account_sorts as acs, txn_sorts as ts, AppSettings},
    txn_editor::{self, TxnDraft, KIND_IN, KIND_OUT},
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn d(y: i32, m: u32, dd: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, dd).unwrap()
}

#[test]
fn ordering() {
    schedule::set_today(Some(d(2026, 11, 24)));
    let mut b = Budget::default();
    b.fix_up();
    let chk = Account { name: "Checking".into(), starting_balance: dec!(500), ..Account::default() };
    let sav = Account { name: "Savings".into(), kind: account_types::SAVINGS.into(), starting_balance: dec!(2000), ..Account::default() };
    let visa = Account { name: "Visa".into(), kind: account_types::CREDIT_CARD.into(), starting_balance: dec!(-300), credit_limit: dec!(1000), ..Account::default() };
    let cash = Account { name: "Allowance cash".into(), kind: account_types::CASH.into(), starting_balance: dec!(40), ..Account::default() };
    let (c, sv, ca) = (chk.id.clone(), sav.id.clone(), cash.id.clone());
    b.accounts.extend([visa, chk, sav, cash]);
    for (p, amt, day, cat, cleared) in [
        ("Walmart", dec!(-42), 3, "Groceries", true),
        ("Electric", dec!(-88), 10, "Utilities", true),
        ("Paycheck", dec!(900), 15, "Income", false),
        ("Aldi", dec!(-15), 20, "", false),
    ] {
        let kind = if amt < Decimal::ZERO { KIND_OUT } else { KIND_IN };
        let draft = TxnDraft { kind: kind.into(), payee: p.into(), amount: amt.abs(), date: d(2026, 11, day), category: cat.into(), ..TxnDraft::default() };
        txn_editor::apply(&mut b, &c, &draft, None, true);
        if cleared {
            b.transactions.last_mut().unwrap().cleared = true;
        }
    }
    let a = b.find_account(Some(&c)).unwrap();
    let in_date = ledger::in_order(&b, a);
    let p = |l: Vec<&Txn>| l.iter().map(|t| t.payee.as_str()).collect::<Vec<_>>().join(",");
    for (by, rev, want) in [
        (ts::DATE, false, "Aldi,Paycheck,Electric,Walmart"),
        (ts::DATE, true, "Walmart,Electric,Paycheck,Aldi"),
        (ts::PAYEE, false, "Aldi,Electric,Paycheck,Walmart"),
        (ts::PAYEE, true, "Walmart,Paycheck,Electric,Aldi"),
        (ts::AMOUNT, false, "Paycheck,Electric,Walmart,Aldi"),
        (ts::AMOUNT, true, "Aldi,Walmart,Electric,Paycheck"),
        (ts::CATEGORY, false, "Walmart,Paycheck,Electric,Aldi"),
        (ts::CATEGORY, true, "Electric,Paycheck,Walmart,Aldi"),
        (ts::STATUS, false, "Aldi,Paycheck,Electric,Walmart"),
    ] {
        assert_eq!(p(list_order::sort_txns(&in_date, by, rev)), want, "{by} reversed {rev}");
    }
    let n = |b: &Budget, by: &str, rev: bool| list_order::sort_accounts(b, by, rev).iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(",");
    assert_eq!(n(&b, acs::MINE, false), "Visa,Checking,Savings,Allowance cash");
    assert_eq!(n(&b, acs::NAME, false), "Allowance cash,Checking,Savings,Visa");
    assert_eq!(n(&b, acs::BALANCE, false), "Savings,Checking,Allowance cash,Visa");
    assert_eq!(n(&b, acs::TYPE, false), "Checking,Savings,Visa,Allowance cash");
    assert_eq!(n(&b, acs::NAME, true), "Visa,Savings,Checking,Allowance cash");

    b.find_account_mut(&sv).unwrap().closed = true;
    assert!(list_order::move_account(&mut b, &ca, -1));
    assert_eq!(n(&b, acs::MINE, false), "Visa,Allowance cash,Checking", "moving up skips over a closed account");
    assert!(list_order::move_account(&mut b, &ca, -1));
    assert_eq!(n(&b, acs::MINE, false), "Allowance cash,Visa,Checking");
    assert!(!list_order::move_account(&mut b, &ca, -1), "can't move the first one further up");
    assert!(b.accounts.len() == 4 && b.find_account(Some(&sv)).is_some(), "the closed account is kept");

    let mut app = AppSettings::default();
    assert_eq!(list_order::chosen_columns(&app), register_columns::DEFAULT.to_vec());
    app.register_columns = ["date", "nonsense", "payee", "date", "memo"].iter().map(|s| s.to_string()).collect();
    assert_eq!(list_order::chosen_columns(&app), vec!["date", "payee", "memo"]);
    let saved = AppSettings {
        txn_sort: Some(ts::AMOUNT.into()),
        txn_sort_reversed: true,
        account_sort: Some(acs::NAME.into()),
        register_columns: vec!["memo".into()],
        ..AppSettings::default()
    };
    let round: AppSettings = serde_json::from_str(&storage::serialize(&saved)).unwrap();
    assert!(round.txn_sort.as_deref() == Some("amount") && round.txn_sort_reversed && round.account_sort.as_deref() == Some("name") && round.register_columns[0] == "memo");
    let mut old: AppSettings = serde_json::from_str("{}").unwrap();
    old.fix_up();
    assert!(old.txn_sort.as_deref() == Some(ts::DATE) && old.account_sort.as_deref() == Some(acs::MINE));
    schedule::set_today(None);
}
