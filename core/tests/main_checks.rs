//! The C# Money Grove's own checks (tests/Tests.cs), ported: the same budget, the same answers.

use moneygrove_core::{
    ledger, model::*, money, storage, txn_editor::{self, TxnDraft, KIND_IN, KIND_OUT, KIND_TRANSFER_IN, KIND_TRANSFER_OUT},
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn acct<'a>(b: &'a Budget, id: &str) -> &'a Account {
    b.find_account(Some(id)).unwrap()
}

#[test]
fn ledger_transfers_cards_and_files() {
    let mut b = Budget::default();
    b.fix_up();
    let chk = Account { name: "Checking".into(), starting_balance: dec!(100), ..Account::default() };
    let sav = Account { name: "Savings".into(), kind: account_types::SAVINGS.into(), starting_balance: dec!(500), ..Account::default() };
    let visa = Account {
        name: "Visa".into(),
        kind: account_types::CREDIT_CARD.into(),
        starting_balance: dec!(-200),
        credit_limit: dec!(1000),
        buffer: dec!(50),
        ..Account::default()
    };
    let (chk_id, sav_id, visa_id) = (chk.id.clone(), sav.id.clone(), visa.id.clone());
    b.accounts.extend([chk, sav, visa]);
    let draft = |kind: &str, amount: Decimal| TxnDraft { kind: kind.into(), amount, ..TxnDraft::default() };

    let t1 = txn_editor::apply(&mut b, &chk_id, &TxnDraft { payee: "Walmart".into(), category: "Groceries".into(), ..draft(KIND_OUT, dec!(60)) }, None, true);
    assert_eq!(ledger::total(&b, acct(&b, &chk_id)), dec!(40), "total includes uncleared");
    assert_eq!(ledger::cleared(&b, acct(&b, &chk_id)), dec!(100), "cleared excludes uncleared");
    let w = txn_editor::check(&b, &chk_id, &draft(KIND_OUT, dec!(50)), None).unwrap();
    assert!(w.new_balance == dec!(-10) && w.shortfall == dec!(10) && w.caused_by_uncleared && w.uncleared_count == 1, "overdraw warns, caused by uncleared");
    println!("   msg: {}", moneygrove_core::s::overdraw_message(&b, &w));
    assert!(txn_editor::check(&b, &chk_id, &draft(KIND_OUT, dec!(40)), None).is_none(), "exactly to $0: no warning");
    assert!(txn_editor::check(&b, &chk_id, &draft(KIND_IN, dec!(500)), None).is_none(), "money in never warns");
    let t1t = b.find_txn(Some(&t1)).unwrap().clone();
    let we = txn_editor::check(&b, &chk_id, &draft(KIND_OUT, dec!(120)), Some(&t1t)).unwrap();
    assert!(we.new_balance == dec!(-20) && we.uncleared_count == 0, "edit to bigger amount warns, doesn't count itself");

    let tr = txn_editor::apply(&mut b, &chk_id, &TxnDraft { other_account_id: Some(sav_id.clone()), ..draft(KIND_TRANSFER_IN, dec!(200)) }, None, true);
    let trt = b.find_txn(Some(&tr)).unwrap().clone();
    let p = b.find_txn(trt.link_id.as_deref()).unwrap().clone();
    assert!(p.account_id.as_deref() == Some(sav_id.as_str()) && p.amount == dec!(-200) && trt.amount == dec!(200), "transfer mirrors");
    assert!(trt.payee == "Transfer from Savings" && p.payee == "Transfer to Checking", "transfer payees");
    assert_eq!(ledger::all_accounts_total(&b), dec!(100) - dec!(60) + dec!(500) - dec!(200), "transfers don't change all accounts total");
    let wt = txn_editor::check(&b, &chk_id, &TxnDraft { other_account_id: Some(sav_id.clone()), ..draft(KIND_TRANSFER_IN, dec!(400)) }, None).unwrap();
    assert!(wt.account_id == sav_id && wt.new_balance == dec!(-100), "transfer in checks the source account");
    txn_editor::apply(&mut b, &chk_id, &TxnDraft { other_account_id: Some(sav_id.clone()), ..draft(KIND_TRANSFER_IN, dec!(150)) }, Some(&tr), true);
    let link = b.find_txn(Some(&tr)).unwrap().link_id.clone();
    assert_eq!(b.find_txn(link.as_deref()).unwrap().amount, dec!(-150), "editing a transfer updates both sides");
    txn_editor::apply(&mut b, &chk_id, &TxnDraft { payee: "Gift".into(), ..draft(KIND_IN, dec!(150)) }, Some(&tr), true);
    let trt = b.find_txn(Some(&tr)).unwrap();
    assert!(b.find_txn(Some(&p.id)).is_none() && trt.link_id.is_none() && trt.kind == txn_kinds::MONEY_IN, "transfer changed to money in");

    let wc = txn_editor::check(&b, &visa_id, &draft(KIND_OUT, dec!(760)), None).unwrap();
    assert!(wc.is_credit && wc.new_balance == dec!(40) && wc.shortfall == dec!(10), "card warns on available credit");
    assert!(money::balance(Some(acct(&b, &visa_id)), dec!(-200), true).ends_with(" owed"));
    txn_editor::apply(&mut b, &chk_id, &TxnDraft { other_account_id: Some(visa_id.clone()), ..draft(KIND_TRANSFER_OUT, dec!(20)) }, None, true);
    assert_eq!(ledger::total(&b, acct(&b, &visa_id)), dec!(-180), "card payment lowers amount owed");

    let att = ledger::attention(&b);
    println!("   attention: {}", att.iter().map(|a| a.text.as_str()).collect::<Vec<_>>().join(" | "));
    assert!(!att.is_empty() && att.iter().filter(|a| !a.is_bills_note).all(|a| a.urgency == 3), "attention lists waiting-to-clear");
    b.find_account_mut(&chk_id).unwrap().buffer = dec!(500);
    let att = ledger::attention(&b);
    assert!(att[0].urgency == 0 && att[0].account_id.as_deref() == Some(chk_id.as_str()), "below-buffer comes first");
    b.find_account_mut(&chk_id).unwrap().buffer = dec!(0);
    println!("   opening: {}", ledger::opening_summary(&b));
    assert_eq!(ledger::usual_category(&b, "walmart").as_deref(), Some("Groceries"));
    assert_eq!(money::try_parse("$1,234.5"), Some(dec!(1234.50)));
    assert_eq!(money::try_parse("abc"), None);
    assert!(money::say(dec!(-12.4)).starts_with("minus "));
    assert_eq!(money::show(dec!(-12.4)), "-$12.40");

    let dir = std::env::temp_dir().join(format!("mgtest{}", new_id()));
    let path = dir.join("Budget.moneygrove");
    storage::save_budget(&path, &b, None).unwrap();
    let (b2, _) = storage::load_budget(&path, None, None).unwrap();
    assert!(b2.accounts.len() == 3 && b2.transactions.len() == b.transactions.len());
    assert_eq!(ledger::total(&b2, &b2.accounts[0]), ledger::total(&b, acct(&b, &chk_id)), "save and load round trip");
    let mut s = storage::BudgetSession::new(b2, path.clone());
    let before = s.budget.transactions.len();
    let first = s.budget.accounts[0].id.clone();
    s.change("add", |b| b.transactions.push(Txn { account_id: Some(first.clone()), amount: dec!(-1), ..Txn::default() }));
    assert_eq!(storage::load_budget(&path, None, None).unwrap().0.transactions.len(), before + 1, "autosave after change");
    s.undo();
    assert!(s.budget.transactions.len() == before && storage::load_budget(&path, None, None).unwrap().0.transactions.len() == before, "undo");
    s.redo();
    assert_eq!(s.budget.transactions.len(), before + 1, "redo");
    assert!(s.save_with_backup() && storage::list_backups(&path).len() == 1, "Ctrl+S makes a backup");
    let too_new = std::fs::read_to_string(&path).unwrap().replace(&format!("\"FormatVersion\": {CURRENT_FORMAT_VERSION}"), "\"FormatVersion\": 99");
    let p2 = dir.join("Budget2.moneygrove");
    std::fs::write(&p2, too_new).unwrap();
    assert!(matches!(storage::load_budget(&p2, None, None), Err(storage::OpenError::Problem(_))), "newer file refused");
    println!("{}", std::fs::read_to_string(&path).unwrap().lines().take(28).collect::<Vec<_>>().join("\n"));
    let _ = std::fs::remove_dir_all(dir);
}
