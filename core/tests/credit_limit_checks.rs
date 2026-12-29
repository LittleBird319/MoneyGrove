//! A card warns only when what you'd owe goes past its limit: with a $2,500 limit, owing $2,500 is fine and
//! owing $2,501 warns.

use chrono::NaiveDate;
use moneygrove_core::{
    ledger,
    model::*,
    schedule,
    txn_editor::{self, KIND_OUT, TxnDraft},
};
use rust_decimal_macros::dec;

#[test]
fn credit_limit() {
    let today = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
    schedule::set_today(Some(today));
    let mut b = Budget::default();
    b.fix_up();
    let card = Account {
        name: "Visa".into(),
        kind: account_types::CREDIT_CARD.into(),
        credit_limit: dec!(2500),
        starting_date: "2026-12-01".into(),
        ..Account::default()
    };
    let id = card.id.clone();
    b.accounts.push(card);
    let a = b.find_account(Some(&id)).unwrap().clone();
    assert!(ledger::check_overdraw(&b, &a, dec!(-2500), None, Some(today)).is_none(), "owing exactly the limit doesn't warn");
    assert!(ledger::check_overdraw(&b, &a, dec!(-2501), None, Some(today)).is_some(), "a dollar past the limit warns");
    txn_editor::apply(&mut b, &id, &TxnDraft { kind: KIND_OUT.into(), payee: "Store".into(), amount: dec!(2000), date: today, ..TxnDraft::default() }, None, true);
    let a = b.find_account(Some(&id)).unwrap().clone();
    assert!(ledger::check_overdraw(&b, &a, dec!(-500), None, Some(today)).is_none(), "another $500 brings it to the limit: no warning");
    assert!(ledger::check_overdraw(&b, &a, dec!(-501), None, Some(today)).is_some(), "$501 more goes past it: a warning");
    assert!(!ledger::attention(&b).iter().any(|x| x.urgency == 0), "owing $2,000 of $2,500 isn't in Needs attention");
    txn_editor::apply(&mut b, &id, &TxnDraft { kind: KIND_OUT.into(), payee: "Store".into(), amount: dec!(501), date: today, ..TxnDraft::default() }, None, true);
    assert!(ledger::attention(&b).iter().any(|x| x.urgency == 0), "owing $2,501 shows in Needs attention");
}
