//! The C# Money Grove's SharingTests (the in-use note and Dropbox's conflicted copies), ported.

use chrono::{Duration, Local, Utc};
use moneygrove_core::{
    model::*,
    s, sharing, storage,
    txn_editor::{self, KIND_OUT, TxnDraft},
};
use rust_decimal_macros::dec;

fn stamp(minutes_ago: i64) -> String {
    sharing::stamp_at(Utc::now() - Duration::minutes(minutes_ago))
}

#[test]
fn sharing() {
    let dir = std::env::temp_dir().join(format!("mgshare{}", new_long_id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Home.moneygrove");
    let mut b = Budget { name: "Home".into(), ..Budget::default() };
    b.fix_up();
    let chk = Account { name: "Checking".into(), starting_balance: dec!(500), starting_date: "2026-11-01".into(), ..Account::default() };
    let cid = chk.id.clone();
    b.accounts.push(chk);
    storage::save_budget(&path, &b, None).unwrap();
    let now = || Local::now().naive_local();

    assert!(sharing::read(&path).is_none(), "a budget nobody has open has no in-use note");
    sharing::claim(&path, "Alex", &sharing::stamp_now());
    let mine = sharing::read(&path).unwrap();
    assert!(mine.name.as_deref() == Some("Alex") && !sharing::held_by_other(Some(&mine), now()), "our own note doesn't stop us");
    // Pat's computer has it open: a note from another run of Money Grove, written as the C# one writes it.
    let his = format!(
        "{{\n  \"Name\":\"Pat\",\n  \"Computer\":\"PAT-PC\",\n  \"Opened\":\"{}\",\n  \"Seen\":\"{}\",\n  \"Session\":\"his\"\n}}",
        stamp(20),
        stamp(1)
    );
    std::fs::write(sharing::note_path(&path), &his).unwrap();
    assert!(sharing::held_by_other(sharing::read(&path).as_ref(), now()), "Pat has it open: wait");
    let at = Local::now().date_naive().and_hms_opt(16, 10, 0).unwrap();
    assert!(s::in_use_wait("Home", "Pat", "PAT-PC", at).starts_with("Pat has Home open on PAT-PC, since 4:10 PM."), "says who has it, where, and since when");
    sharing::release(&path);
    assert!(sharing::note_path(&path).exists(), "closing ours never removes someone else's note");
    std::fs::write(sharing::note_path(&path), his.replace(&stamp(1)[..16], &stamp(40)[..16])).unwrap();
    let stale = sharing::read(&path);
    assert!(!sharing::held_by_other(stale.as_ref(), now()) && sharing::stale(stale.as_ref(), now()), "a note not touched for 40 minutes: ask");
    sharing::claim(&path, "Alex", &sharing::stamp_now());
    sharing::release(&path);
    assert!(!sharing::note_path(&path).exists(), "our note goes when we close it");

    // A Dropbox conflicted copy: Pat added a transaction and a bill, and both changed the same transaction.
    txn_editor::apply(&mut b, &cid, &TxnDraft { kind: KIND_OUT.into(), payee: "Corner Market".into(), amount: dec!(20), ..TxnDraft::default() }, None, true);
    txn_editor::apply(&mut b, &cid, &TxnDraft { kind: KIND_OUT.into(), payee: "Pharmacy".into(), amount: dec!(8), ..TxnDraft::default() }, None, true);
    let mut copy = b.clone();
    txn_editor::apply(&mut copy, &cid, &TxnDraft { kind: KIND_OUT.into(), payee: "Gas station".into(), amount: dec!(35), ..TxnDraft::default() }, None, true);
    copy.recurring.push(Recurring { name: "Water".into(), amount: dec!(40), account_id: Some(cid.clone()), ..Recurring::default() });
    let both = copy.transactions.iter_mut().find(|t| t.payee == "Corner Market").unwrap();
    both.amount = dec!(-22);
    both.changed_at = Some("2099-01-01T00:00:00".into());
    let copy_path = dir.join("Home (Pat's conflicted copy 2026-11-25).moneygrove");
    storage::save_budget(&copy_path, &copy, None).unwrap();
    std::fs::write(dir.join("Homework.moneygrove"), "{}").unwrap();
    assert_eq!(sharing::find_conflicts(&path), vec![copy_path.clone()], "Dropbox's conflicted copy is found (and only it)");
    assert_eq!(sharing::who(&copy_path).as_deref(), Some("Pat"), "and whose it is");
    let load = || storage::load_budget(&copy_path, None, None).unwrap().0;
    let items = sharing::compare(&b, &load());
    assert!(items.iter().filter(|i| !i.changed).count() == 2 && items.iter().filter(|i| i.changed).count() == 1, "two new things in the copy, and one changed in both");
    assert!(items.iter().find(|i| i.changed).unwrap().use_copy, "changed in both: the more recent change is checked");
    assert!(items.iter().any(|i| i.said.starts_with("New transaction: Gas station, ")), "each is described plainly: {:?}", items.iter().map(|i| &i.said).collect::<Vec<_>>());
    let n = sharing::apply(&mut b, &load(), &items);
    assert!(
        n == 3 && b.transactions.iter().any(|t| t.payee == "Gas station") && b.recurring.iter().any(|r| r.name == "Water") && b.transactions.iter().find(|t| t.payee == "Corner Market").unwrap().amount == dec!(-22),
        "combining takes what was checked"
    );
    assert_eq!(b.transactions.iter().filter(|t| t.payee == "Pharmacy").count(), 1, "nothing is doubled");
    assert!(sharing::compare(&b, &load()).is_empty(), "after combining, the copy has nothing new");
    let _ = std::fs::remove_dir_all(&dir);
}
