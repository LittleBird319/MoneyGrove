//! The C# Money Grove's EndOfMonthTests and InterestTests (all but the statement part, which comes with importing), ported.

use chrono::NaiveDate;
use moneygrove_core::{
    baskets,
    end_of_month::{self, LeftoverTarget},
    goals, interest, ledger,
    model::*,
    s, schedule, storage,
    txn_editor::{self, TxnDraft, KIND_IN, KIND_OUT, KIND_TRANSFER_IN, KIND_TRANSFER_OUT},
};
use rust_decimal_macros::dec;

fn d(y: i32, m: u32, dd: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, dd).unwrap()
}

#[test]
fn leftovers() {
    schedule::set_today(Some(d(2026, 11, 30)));
    let mut b = Budget::default();
    b.fix_up();
    b.settings.budget_style = Some(budget_styles::BASKETS.into());
    let chk = Account { name: "Checking".into(), starting_balance: dec!(1000), buffer: dec!(100), starting_date: "2026-10-01".into(), ..Account::default() };
    let sav = Account { name: "Savings".into(), kind: account_types::SAVINGS.into(), starting_date: "2026-10-01".into(), ..Account::default() };
    let (c, s) = (chk.id.clone(), sav.id.clone());
    b.accounts.push(chk);
    b.accounts.push(sav);
    b.settings.main_account_id = Some(c.clone());
    let mut rent = Recurring { name: "Rent".into(), amount: dec!(400), account_id: Some(c.clone()), category: "Housing".into(), ..Recurring::default() };
    schedule::start(&mut rent, d(2026, 12, 1));
    let mut pay = Recurring { name: "Paycheck".into(), kind: rec_kinds::INCOME.into(), amount: dec!(1500), account_id: Some(c.clone()), ..Recurring::default() };
    schedule::start(&mut pay, d(2026, 12, 5));
    let mut water =
        Recurring { name: "Water".into(), amount: dec!(50), amount_varies: true, account_id: Some(c.clone()), category: "Utilities".into(), ..Recurring::default() };
    schedule::start(&mut water, d(2026, 11, 20));
    let water_id = water.id.clone();
    b.recurring.extend([rent, pay, water]);
    schedule::mark_paid(&mut b, &water_id, dec!(30), d(2026, 11, 20), Some(""));
    baskets::ensure(&mut b, "Groceries");
    baskets::set_amount(&mut b, "Groceries", "2026-11", dec!(200));
    baskets::ensure(&mut b, "Dining out");
    baskets::set_amount(&mut b, "Dining out", "2026-11", dec!(100));
    b.categories.iter_mut().find(|c| c.name == "Dining out").unwrap().resets_each_month = true;
    baskets::fill(&mut b, &[("Groceries".into(), dec!(200)), ("Dining out".into(), dec!(100))], "2026-11", None);
    txn_editor::apply(&mut b, &c, &TxnDraft { kind: KIND_OUT.into(), amount: dec!(150), category: "Groceries".into(), date: d(2026, 11, 10), ..TxnDraft::default() }, None, true);
    let g = Goal { name: "Trip".into(), kind: goal_kinds::SAVE.into(), target: dec!(1000), account_id: Some(s.clone()), ..Goal::default() };
    let gid = g.id.clone();
    b.goals.push(g);
    assert_eq!(end_of_month::offer_month(&b).as_deref(), Some("2026-11"));
    schedule::set_today(Some(d(2026, 12, 3)));
    assert!(end_of_month::offer_month(&b).is_none());
    schedule::set_today(Some(d(2026, 11, 30)));
    let f = end_of_month::figure(&b, "2026-11");
    println!("   balance {} bills {} baskets {} free {} saved {}", f.balance, f.bills_ahead, f.in_baskets, f.free, f.saved_on_bills);
    assert!(f.balance == dec!(820) && f.bills_ahead == dec!(400) && f.in_baskets == dec!(150) && f.free == dec!(170));
    assert!(f.saved_on_bills == dec!(20) && f.saved_shown == dec!(20) && f.left_over() == dec!(150));
    assert!(f.basket_leftovers.len() == 1 && f.basket_leftovers[0].0 == "Groceries" && f.basket_leftovers[0].1 == dec!(50));
    assert!(f.anything_to_offer() && ledger::attention(&b).iter().any(|x| x.is_leftovers));
    end_of_month::move_to(&mut b, &c, &LeftoverTarget::Goal(gid.clone()), dec!(100), "Left over from November");
    let tot = |b: &Budget, id: &str| ledger::total(b, b.find_account(Some(id)).unwrap());
    assert!(tot(&b, &c) == dec!(720) && goals::saved(&b, b.find_goal(Some(&gid)).unwrap()) == dec!(100));
    let (moved, stayed) = end_of_month::move_baskets(&mut b, &c, "2026-11", &f.basket_leftovers, &LeftoverTarget::Savings(s.clone()), "Left over");
    assert!(moved == dec!(50) && stayed == dec!(0) && baskets::left(&b, "Groceries", "2026-11") == dec!(0) && tot(&b, &s) == dec!(150));
    b.settings.leftovers_done_month = Some("2026-11".into());
    assert!(end_of_month::offer_month(&b).is_none());
    b.settings.leftovers_done_month = Some("2026-10".into());
    schedule::set_today(Some(d(2026, 12, 3)));
    assert_eq!(end_of_month::offer_month(&b).as_deref(), Some("2026-11"));
    txn_editor::apply(&mut b, &c, &TxnDraft { kind: KIND_IN.into(), amount: dec!(100), date: d(2026, 12, 3), ..TxnDraft::default() }, None, true);
    assert!(end_of_month::offer_month(&b).is_none());
    assert!(end_of_month::month_for(d(2026, 11, 15)) == "2026-10" && end_of_month::month_for(d(2026, 11, 30)) == "2026-11");
    schedule::set_today(None);
}

#[test]
fn interest_on_cards_and_loans() {
    schedule::set_today(Some(d(2026, 11, 25)));
    let mut b = Budget::default();
    b.fix_up();
    let chk = Account { name: "Checking".into(), starting_balance: dec!(3000), starting_date: "2026-09-01".into(), ..Account::default() };
    let visa = Account {
        name: "Visa".into(),
        kind: account_types::CREDIT_CARD.into(),
        starting_balance: dec!(-2490),
        credit_limit: dec!(5000),
        interest_monthly: dec!(50),
        starting_date: "2026-09-01".into(),
        ..Account::default()
    };
    let (c, v) = (chk.id.clone(), visa.id.clone());
    b.accounts.push(chk.clone());
    b.accounts.push(visa.clone());
    assert!(interest::is_payment_draft(Some(&chk), KIND_TRANSFER_OUT, Some(&visa)) && interest::is_payment_draft(Some(&visa), KIND_IN, None));
    assert!(interest::is_payment_draft(Some(&visa), KIND_TRANSFER_IN, Some(&chk)));
    assert!(!interest::is_payment_draft(Some(&chk), KIND_OUT, None) && !interest::is_payment_draft(Some(&visa), KIND_OUT, None));
    assert!(!interest::is_payment_draft(Some(&chk), KIND_TRANSFER_OUT, None));
    let pay = txn_editor::apply(
        &mut b,
        &c,
        &TxnDraft { kind: KIND_TRANSFER_OUT.into(), amount: dec!(250), other_account_id: Some(v.clone()), interest: dec!(50), date: d(2026, 11, 25), ..TxnDraft::default() },
        None,
        true,
    );
    let tot = |b: &Budget, id: &str| ledger::total(b, b.find_account(Some(id)).unwrap());
    assert_eq!(tot(&b, &c), dec!(2750));
    assert_eq!(tot(&b, &v), dec!(-2290));
    let charges: Vec<&Txn> = b.transactions.iter().filter(|t| t.interest_of.is_some()).collect();
    assert_eq!(charges.len(), 1);
    let ch = charges[0];
    assert!(ch.account_id.as_deref() == Some(v.as_str()) && ch.amount == dec!(-50) && ch.category == "Interest" && ch.payee == "Interest charge");
    assert!(b.categories.iter().any(|c| c.name == "Interest"));
    assert!(b.transactions.iter().any(|t| t.account_id.as_deref() == Some(v.as_str()) && t.amount == dec!(250)));
    let pay_t = b.find_txn(Some(&pay)).unwrap().clone();
    let link = b.find_txn(pay_t.link_id.as_deref()).unwrap().clone();
    assert!(TxnDraft::from(&b, &pay_t).interest == dec!(50) && TxnDraft::from(&b, &link).interest == dec!(50));
    let mut dr = TxnDraft::from(&b, &pay_t);
    dr.interest = dec!(30);
    txn_editor::apply(&mut b, &c, &dr, Some(&pay), true);
    assert!(tot(&b, &v) == dec!(-2270) && b.transactions.iter().filter(|t| t.interest_of.is_some()).count() == 1);
    let mut dr = TxnDraft::from(&b, b.find_txn(Some(&pay)).unwrap());
    dr.interest = dec!(0);
    txn_editor::apply(&mut b, &c, &dr, Some(&pay), true);
    assert!(tot(&b, &v) == dec!(-2240) && !b.transactions.iter().any(|t| t.interest_of.is_some()));
    let p2 = txn_editor::apply(
        &mut b,
        &v,
        &TxnDraft { kind: KIND_IN.into(), payee: "Payment".into(), amount: dec!(100), interest: dec!(20), date: d(2026, 11, 20), ..TxnDraft::default() },
        None,
        true,
    );
    assert_eq!(tot(&b, &v), dec!(-2160));
    ledger::remove_txn(&mut b, &p2, true);
    assert!(tot(&b, &v) == dec!(-2240) && !b.transactions.iter().any(|t| t.interest_of.is_some()));
    let loan = Account { name: "Car loan".into(), kind: account_types::LOAN.into(), starting_balance: dec!(-6000), interest_rate: dec!(12), ..Account::default() };
    let l = loan.id.clone();
    b.accounts.push(loan);
    assert_eq!(interest::estimate(&b, b.find_account(Some(&l))), dec!(60));
    txn_editor::apply(
        &mut b,
        &c,
        &TxnDraft { kind: KIND_TRANSFER_OUT.into(), amount: dec!(300), other_account_id: Some(l.clone()), interest: dec!(60), date: d(2026, 11, 25), ..TxnDraft::default() },
        None,
        true,
    );
    assert_eq!(tot(&b, &l), dec!(-5760));
    assert!(txn_editor::interest_problem("", dec!(250)).is_none() && txn_editor::interest_problem("50", dec!(250)).is_none());
    assert!(txn_editor::interest_problem("300", dec!(250)).is_some() && txn_editor::interest_problem("abc", dec!(250)).is_some());
    assert_eq!(
        s::interest_split_said("Visa", dec!(250), dec!(50), "$2,290.00 owed"),
        "Of your $250.00 payment, $50.00 went to interest and $200.00 to what you owe. Visa total balance $2,290.00 owed."
    );
    let mut b3 = Budget::default();
    b3.fix_up();
    let v3 = Account {
        name: "Visa".into(),
        kind: account_types::CREDIT_CARD.into(),
        starting_balance: dec!(-2400),
        interest_rate: dec!(24),
        starting_date: "2026-09-01".into(),
        ..Account::default()
    };
    let plain = Account { name: "Discover".into(), kind: account_types::CREDIT_CARD.into(), starting_balance: dec!(-500), starting_date: "2026-09-01".into(), ..Account::default() };
    let v3i = v3.id.clone();
    b3.accounts.push(v3.clone());
    b3.accounts.push(plain.clone());
    assert_eq!(interest::suggested(&b3, Some(&v3), d(2026, 11, 25)), dec!(48));
    assert_eq!(interest::suggested(&b3, Some(&plain), d(2026, 11, 25)), dec!(0));
    txn_editor::apply(
        &mut b3,
        &v3i,
        &TxnDraft { kind: KIND_IN.into(), payee: "Payment".into(), amount: dec!(200), interest: dec!(48), date: d(2026, 11, 25), ..TxnDraft::default() },
        None,
        true,
    );
    let v3n = b3.find_account(Some(&v3i)).unwrap().clone();
    assert_eq!(interest::suggested(&b3, Some(&v3n), d(2026, 11, 28)), dec!(0));
    assert!(interest::suggested(&b3, Some(&v3n), d(2026, 12, 20)) > dec!(0));
    let mut round = storage::deserialize_budget(&storage::serialize(&b)).unwrap();
    round.fix_up();
    assert!(round.transactions.iter().filter(|t| t.interest_of.is_some()).count() == 1 && round.accounts.iter().find(|x| x.name == "Car loan").unwrap().interest_rate == dec!(12));
    schedule::set_today(None);
}
