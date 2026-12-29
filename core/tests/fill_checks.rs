//! The C# Money Grove's FillTests and RipeningTests, ported.

use chrono::NaiveDate;
use moneygrove_core::{
    baskets, ledger,
    model::*,
    schedule, storage,
    txn_editor::{self, TxnDraft, KIND_IN, KIND_OUT, KIND_REFUND, KIND_TRANSFER_OUT},
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn d(y: i32, m: u32, dd: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, dd).unwrap()
}

fn tx(b: &mut Budget, acc: &str, kind: &str, payee: &str, amount: Decimal, date: NaiveDate, cat: &str) -> String {
    txn_editor::apply(b, acc, &TxnDraft { kind: kind.into(), payee: payee.into(), amount, date, category: cat.into(), ..TxnDraft::default() }, None, true)
}

fn t<'a>(b: &'a Budget, id: &str) -> &'a Txn {
    b.find_txn(Some(id)).unwrap()
}

#[test]
fn filling_baskets() {
    schedule::set_today(Some(d(2026, 11, 24)));
    let mut b = Budget::default();
    b.fix_up();
    b.settings.budget_style = Some(budget_styles::BASKETS.into());
    b.categories.push(Category { name: "Income".into(), income: true, ..Category::default() });
    assert_eq!(b.settings.fills_from.as_deref(), Some("2026-11"));
    let chk = Account { name: "Checking".into(), ..Account::default() };
    let c = chk.id.clone();
    b.accounts.push(chk);
    for n in ["Rent", "Groceries", "Fun"] {
        baskets::ensure(&mut b, n);
    }
    baskets::set_amount(&mut b, "Rent", "2026-11", dec!(500));
    baskets::set_amount(&mut b, "Groceries", "2026-11", dec!(400));
    baskets::set_amount(&mut b, "Fun", "2026-11", dec!(50));
    assert!(baskets::left(&b, "Groceries", "2026-11") == dec!(0) && baskets::needs(&b, "Groceries", "2026-11") == dec!(400));
    let pay = tx(&mut b, &c, KIND_IN, "Paycheck", dec!(900), d(2026, 11, 24), "Income");
    assert!(baskets::asks_where_it_goes(&b, t(&b, &pay)));
    assert_eq!(baskets::not_in_a_basket(&b, "2026-11"), dec!(900));
    baskets::move_in_fill_order(&mut b, "Rent", -1);
    baskets::move_in_fill_order(&mut b, "Rent", -1);
    baskets::move_in_fill_order(&mut b, "Fun", 1);
    assert_eq!(baskets::in_fill_order(&b).iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(","), "Rent,Groceries,Fun");
    let plan = baskets::fill_plan(&b, dec!(900), "2026-11");
    assert!(plan.len() == 3 && plan[0].1 == dec!(500) && plan[1].1 == dec!(400) && plan[2].1 == dec!(0));
    baskets::fill(&mut b, &plan, "2026-11", Some(&pay));
    assert!(baskets::left(&b, "Rent", "2026-11") == dec!(500) && baskets::left(&b, "Groceries", "2026-11") == dec!(400) && baskets::not_in_a_basket(&b, "2026-11") == dec!(0));
    assert!(!baskets::asks_where_it_goes(&b, t(&b, &pay)));
    tx(&mut b, &c, KIND_OUT, "Aldi", dec!(150), d(2026, 11, 25), "Groceries");
    assert!(baskets::left(&b, "Groceries", "2026-11") == dec!(250) && baskets::needs(&b, "Groceries", "2026-11") == dec!(150));
    schedule::set_today(Some(d(2026, 12, 2)));
    assert!(baskets::left(&b, "Groceries", "2026-12") == dec!(250) && baskets::left(&b, "Rent", "2026-12") == dec!(500));
    let gi = b.categories.iter().position(|c| c.name == "Groceries").unwrap();
    b.categories[gi].resets_each_month = true;
    assert!(baskets::left(&b, "Groceries", "2026-12") == dec!(0) && baskets::not_in_a_basket(&b, "2026-12") == baskets::everyday_money(&b) - dec!(500));
    b.categories[gi].resets_each_month = false;
    let pay2 = tx(&mut b, &c, KIND_IN, "Paycheck", dec!(900), d(2026, 12, 2), "");
    let plan = baskets::fill_plan(&b, baskets::not_in_a_basket(&b, "2026-12"), "2026-12");
    assert!(plan.len() == 2 && plan[0].0 == "Groceries" && plan[0].1 == dec!(150) && plan[1].0 == "Fun" && plan[1].1 == dec!(50));
    baskets::fill(&mut b, &plan, "2026-12", Some(&pay2));
    assert_eq!(baskets::not_in_a_basket(&b, "2026-12"), dec!(700));
    ledger::remove_txn(&mut b, &pay2, true);
    assert!(baskets::left(&b, "Fun", "2026-12") == dec!(0) && baskets::left(&b, "Groceries", "2026-12") == dec!(250));
    let sav = Account { name: "Savings".into(), kind: account_types::SAVINGS.into(), ..Account::default() };
    let s = sav.id.clone();
    b.accounts.push(sav);
    let to_sav = tx(&mut b, &s, KIND_IN, "Interest", dec!(2), d(2026, 12, 2), "");
    let share = tx(&mut b, &c, KIND_IN, "Rent share", dec!(500), d(2026, 12, 2), "Rent");
    let refund = tx(&mut b, &c, KIND_REFUND, "Aldi", dec!(5), d(2026, 12, 2), "Groceries");
    let old = tx(&mut b, &c, KIND_IN, "Old deposit", dec!(20), d(2026, 9, 1), "");
    let xfer = txn_editor::apply(
        &mut b,
        &s,
        &TxnDraft { kind: KIND_TRANSFER_OUT.into(), amount: dec!(1), other_account_id: Some(c.clone()), date: d(2026, 12, 2), ..TxnDraft::default() },
        None,
        true,
    );
    let xl = t(&b, &xfer).link_id.clone().unwrap();
    for id in [&to_sav, &share, &refund, &old, &xl] {
        assert!(!baskets::asks_where_it_goes(&b, t(&b, id)));
    }
    schedule::set_today(Some(d(2026, 11, 24)));
    let mut ob = Budget::default();
    ob.settings.budget_style = Some(budget_styles::BASKETS.into());
    ob.settings.fills_from = None;
    ob.accounts.push(Account { name: "Checking".into(), starting_balance: dec!(1000), ..Account::default() });
    ob.categories.push(Category { name: "Groceries".into(), ..Category::default() });
    ob.basket_amounts.push(BasketAmount { month: Some("2026-10".into()), category: Some("Groceries".into()), amount: dec!(300) });
    ob.fix_up();
    assert!(ob.settings.fills_from.as_deref() == Some("2026-11") && baskets::left(&ob, "Groceries", "2026-11") == dec!(600));
    assert_eq!(baskets::left(&ob, "Groceries", "2026-12"), dec!(600));
    let mut round = storage::deserialize_budget(&storage::serialize(&ob)).unwrap();
    round.fix_up();
    assert!(round.basket_fills.len() == 1 && baskets::left(&round, "Groceries", "2026-11") == dec!(600));
    let mut lb = Budget::default();
    lb.fix_up();
    lb.settings.budget_style = Some(budget_styles::LIMITS.into());
    lb.accounts.push(Account { name: "Checking".into(), starting_balance: dec!(1000), ..Account::default() });
    baskets::ensure(&mut lb, "Fun");
    baskets::set_amount(&mut lb, "Fun", "2026-11", dec!(50));
    assert!(baskets::left(&lb, "Fun", "2026-11") == dec!(50) && baskets::left(&lb, "Fun", "2026-12") == dec!(100));
    schedule::set_today(None);
}

#[test]
fn ripening() {
    schedule::set_today(Some(d(2026, 11, 26)));
    let m = "2026-11";
    let mut b = Budget::default();
    b.fix_up();
    b.settings.budget_style = Some(budget_styles::BASKETS.into());
    b.categories.push(Category { name: "Income".into(), income: true, ..Category::default() });
    let chk = Account { name: "Checking".into(), buffer: dec!(50), ..Account::default() };
    let c = chk.id.clone();
    b.accounts.push(chk);
    for n in ["Rent", "Groceries"] {
        baskets::ensure(&mut b, n);
    }
    baskets::set_amount(&mut b, "Rent", m, dec!(500));
    baskets::set_amount(&mut b, "Groceries", m, dec!(400));
    baskets::move_in_fill_order(&mut b, "Rent", -1);
    assert!(!b.settings.fill_right_away && baskets::is_ripening(&b, m));
    assert!(baskets::ripening(&b, "Rent", m) == dec!(500) && baskets::ripening(&b, "Groceries", m) == dec!(400) && baskets::ripening_total(&b, m) == dec!(900));
    assert!(baskets::left(&b, "Groceries", m) == dec!(0) && baskets::not_in_a_basket(&b, m) == dec!(0) && baskets::ready_to_fill(&b, m) == dec!(0));
    assert!(baskets::over_plan(&b, m).is_empty());
    let pay = tx(&mut b, &c, KIND_IN, "Paycheck", dec!(700), d(2026, 11, 26), "Income");
    assert!(baskets::not_in_a_basket(&b, m) == dec!(700) && baskets::ready_to_fill(&b, m) == dec!(650));
    let plan = baskets::fill_plan(&b, baskets::ready_to_fill(&b, m), m);
    assert!(plan.len() == 2 && plan[0].0 == "Rent" && plan[0].1 == dec!(500) && plan[1].1 == dec!(150));
    baskets::fill(&mut b, &plan, m, Some(&pay));
    assert!(baskets::ripening(&b, "Rent", m) == dec!(0) && baskets::ripening(&b, "Groceries", m) == dec!(250) && baskets::left(&b, "Groceries", m) == dec!(150));
    let ca = b.find_account(Some(&c)).unwrap().clone();
    assert_eq!(ledger::total(&b, &ca) - (baskets::left(&b, "Rent", m) + baskets::left(&b, "Groceries", m)), ca.buffer);
    tx(&mut b, &c, KIND_OUT, "Aldi", dec!(200), d(2026, 11, 26), "Groceries");
    assert_eq!(baskets::past_whats_in(&b, "Groceries", m), dec!(50));
    assert!(baskets::shortfall(&b, "Groceries", m) == dec!(0) && baskets::ripening(&b, "Groceries", m) == dec!(200));
    b.settings.short_when_unripe = true;
    assert!(baskets::shortfall(&b, "Groceries", m) == dec!(50) && baskets::ripening(&b, "Groceries", m) == dec!(250));
    b.settings.short_when_unripe = false;
    tx(&mut b, &c, KIND_IN, "Gift", dec!(30), d(2026, 11, 26), "Income");
    let put = baskets::past_whats_in(&b, "Groceries", m).min(baskets::ready_to_fill(&b, m));
    assert_eq!(put, dec!(30));
    baskets::fill(&mut b, &[("Groceries".into(), put)], m, None);
    assert!(baskets::past_whats_in(&b, "Groceries", m) == dec!(20) && baskets::ripening(&b, "Groceries", m) == dec!(200) && baskets::ready_to_fill(&b, m) == dec!(0));
    tx(&mut b, &c, KIND_IN, "Paycheck", dec!(600), d(2026, 11, 27), "Income");
    schedule::set_today(Some(d(2026, 11, 27)));
    let plan = baskets::fill_plan(&b, baskets::ready_to_fill(&b, m), m);
    assert!(plan.len() == 1 && plan[0].0 == "Groceries" && plan[0].1 == dec!(220));
    baskets::fill(&mut b, &plan, m, None);
    assert!(baskets::left(&b, "Groceries", m) == dec!(200) && baskets::ripening(&b, "Groceries", m) == dec!(0));
    schedule::set_today(Some(d(2026, 12, 1)));
    assert!(baskets::ripening(&b, "Groceries", "2026-12") == dec!(200) && baskets::ripening(&b, "Rent", "2026-12") == dec!(0));
    schedule::set_today(Some(d(2026, 11, 27)));
    let mut b2 = Budget::default();
    b2.fix_up();
    b2.settings.budget_style = Some(budget_styles::BASKETS.into());
    let c2 = Account { name: "Checking".into(), ..Account::default() };
    let c2i = c2.id.clone();
    b2.accounts.push(c2);
    baskets::ensure(&mut b2, "Rent");
    baskets::set_amount(&mut b2, "Rent", m, dec!(780));
    b2.recurring.push(Recurring {
        name: "Rent share".into(),
        kind: rec_kinds::INCOME.into(),
        amount: dec!(387.50),
        category: "Rent".into(),
        account_id: Some(c2i),
        next_scheduled: Some("2026-11-30".into()),
        ..Recurring::default()
    });
    assert_eq!(baskets::ripening(&b2, "Rent", m), dec!(392.50));
    b.settings.fill_right_away = true;
    assert!(!baskets::is_ripening(&b, m) && baskets::ripening_total(&b, m) == dec!(0));
    b.settings.fill_right_away = false;
    let mut round = storage::deserialize_budget(&storage::serialize(&b)).unwrap();
    round.fix_up();
    assert!(!round.settings.fill_right_away && !round.settings.short_when_unripe && !round.settings.no_ripe_first);
    schedule::set_today(None);
}
