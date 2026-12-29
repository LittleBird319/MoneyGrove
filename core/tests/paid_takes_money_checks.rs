use chrono::NaiveDate;
use moneygrove_core::{ledger, model::*, schedule};
use rust_decimal_macros::dec;

#[test]
fn paying_a_bill_takes_it_from_the_account() {
    let today = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();
    schedule::set_today(Some(today));
    let mut b = Budget::default();
    b.fix_up();
    let a = Account { name: "Checking".into(), kind: account_types::CHECKING.into(), starting_balance: dec!(900), starting_date: "2026-12-01".into(), ..Account::default() };
    let aid = a.id.clone();
    b.accounts.push(a);
    let mut r = Recurring { name: "Power".into(), kind: rec_kinds::BILL.into(), amount: dec!(100), account_id: Some(aid.clone()), category: "Utilities".into(), ..Recurring::default() };
    schedule::start(&mut r, NaiveDate::from_ymd_opt(2026, 12, 30).unwrap());
    let rid = r.id.clone();
    b.recurring.push(r);
    let before = ledger::total(&b, b.find_account(Some(&aid)).unwrap());
    let t = schedule::mark_paid(&mut b, &rid, dec!(100), today, None);
    let acc = b.find_account(Some(&aid)).unwrap();
    let after = ledger::total(&b, acc);
    let tx = b.find_txn(Some(&t)).unwrap();
    eprintln!("before {before} after {after} date {} happened {}", tx.date, ledger::has_happened(tx));
    assert_eq!(after, before - dec!(100));
}

#[test]
fn autopay_bill_already_paid_then_marked_paid() {
    let today = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();
    schedule::set_today(Some(today));
    let mut b = Budget::default();
    b.fix_up();
    let a = Account { name: "Checking".into(), kind: account_types::CHECKING.into(), starting_balance: dec!(900), starting_date: "2026-12-01".into(), ..Account::default() };
    let aid = a.id.clone();
    b.accounts.push(a);
    let mut r = Recurring { name: "Phone".into(), kind: rec_kinds::BILL.into(), amount: dec!(55), account_id: Some(aid.clone()), autopay: true, ..Recurring::default() };
    schedule::start(&mut r, NaiveDate::from_ymd_opt(2026, 12, 27).unwrap());
    // "Yes, it's paid": the next one is the one due.
    while schedule::due(&r) < today { schedule::advance(&mut r); }
    eprintln!("next due {} state {:?}", schedule::due(&r), schedule::state(&r));
    let rid = r.id.clone();
    b.recurring.push(r);
    let back = schedule::payment_to_take_back(&b, b.find_recurring(Some(&rid)).unwrap()).is_some();
    let t = schedule::mark_paid(&mut b, &rid, dec!(55), today, None);
    let acc = b.find_account(Some(&aid)).unwrap();
    eprintln!("take back first? {back}; total {} txn {:?}", ledger::total(&b, acc), b.find_txn(Some(&t)).map(|t| (&t.date, t.amount)));
    let r2 = b.find_recurring(Some(&rid)).unwrap();
    eprintln!("after: next due {} take back now? {}", schedule::due(r2), schedule::payment_to_take_back(&b, r2).is_some());
}
