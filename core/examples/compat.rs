//! Opens budgets the C# Money Grove wrote, and writes ones for it to open.
use moneygrove_core::{ledger, lock, model::*, schedule, storage, txn_editor::{self, TxnDraft}};
use rust_decimal_macros::dec;
use std::path::Path;

fn show(path: &Path, pw: &str) {
    let mut ask = |_: &str, tries: u32| if tries == 0 { Some(pw.to_owned()) } else { None };
    let (b, k) = storage::load_budget(path, Some(&mut ask), None).expect("opens");
    for a in &b.accounts {
        println!("{} {} total {} cleared {}", a.name, a.kind, ledger::total(&b, a), ledger::cleared(&b, a));
    }
    let mut t: Vec<&Txn> = b.transactions.iter().collect();
    t.sort_by(|x, y| x.date.cmp(&y.date).then(x.payee.cmp(&y.payee)));
    for t in t {
        println!("  {} {} {} {} {}{}", t.date, t.payee, t.amount, t.kind, t.category, if t.interest_of.is_some() { " interest" } else { "" });
    }
    for r in &b.recurring {
        println!("  bill {} {} next {} override {}", r.name, r.amount, r.next_scheduled.as_deref().unwrap_or(""), r.next_amount_override.map(|x| x.to_string()).unwrap_or_default());
    }
    for g in &b.goals {
        println!("  goal {} {} by {}", g.name, g.target, g.target_date.as_deref().unwrap_or(""));
    }
    println!("locked: {}, id {}", if k.is_some() { "True" } else { "False" }, b.id());
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "write" {
        let mut b = Budget { name: "Home budget".into(), ..Budget::default() };
        b.fix_up();
        let chk = Account { name: "Checking".into(), starting_balance: dec!(812.45), buffer: dec!(25), starting_date: "2026-11-01".into(), ..Account::default() };
        let visa = Account { name: "Visa".into(), kind: account_types::CREDIT_CARD.into(), starting_balance: dec!(-200), credit_limit: dec!(1000), ..Account::default() };
        let (c, v) = (chk.id.clone(), visa.id.clone());
        b.accounts.push(chk);
        b.accounts.push(visa);
        let d = |m, dd| chrono::NaiveDate::from_ymd_opt(2026, m, dd).unwrap();
        txn_editor::apply(&mut b, &c, &TxnDraft { kind: "out".into(), payee: "Café Olé".into(), amount: dec!(12.40), category: "Dining out".into(), date: d(11, 20), ..TxnDraft::default() }, None, true);
        txn_editor::apply(&mut b, &c, &TxnDraft { kind: "transfer out".into(), amount: dec!(50), other_account_id: Some(v), interest: dec!(10), date: d(11, 21), ..TxnDraft::default() }, None, true);
        let mut r = Recurring { name: "Rent".into(), amount: dec!(450), account_id: Some(c.clone()), next_amount_override: Some(dec!(475.5)), ..Recurring::default() };
        schedule::start(&mut r, d(12, 1));
        b.recurring.push(r);
        b.goals.push(Goal { name: "Trip".into(), target: dec!(1000), account_id: Some(c), target_date: Some("2027-05-01".into()), ..Goal::default() });
        let dir = Path::new(&a[2]);
        storage::save_budget(&dir.join("rust plain.moneygrove"), &b, None).unwrap();
        storage::save_budget(&dir.join("rust locked.moneygrove"), &b, Some(&lock::new_key("Little bird sings"))).unwrap();
        return;
    }
    show(Path::new(&a[2]), &a[3]);
}
