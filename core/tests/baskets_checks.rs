//! The C# Money Grove's BasketsTests, ported.

use chrono::NaiveDate;
use moneygrove_core::{
    baskets, goals, ledger,
    model::*,
    schedule, storage,
    txn_editor::{self, TxnDraft, KIND_IN, KIND_OUT, KIND_REFUND, KIND_TRANSFER_OUT},
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn d(y: i32, m: u32, dd: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, dd).unwrap()
}

fn p(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn apply(b: &mut Budget, acc: &str, kind: &str, amount: Decimal, cat: &str, date: NaiveDate) -> String {
    txn_editor::apply(b, acc, &TxnDraft { kind: kind.into(), amount, category: cat.into(), date, ..TxnDraft::default() }, None, true)
}

#[test]
fn baskets_and_goals() {
    schedule::set_today(Some(d(2026, 11, 21)));
    let mut b = Budget::default();
    b.fix_up();
    baskets::start_categories(&mut b);
    b.settings.fills_from = Some("2026-12".into());
    let chk = Account { name: "Checking".into(), starting_balance: dec!(1000), ..Account::default() };
    let sav = Account { name: "Savings".into(), kind: account_types::SAVINGS.into(), starting_balance: dec!(500), ..Account::default() };
    let (c, s) = (chk.id.clone(), sav.id.clone());
    b.accounts.push(chk);
    b.accounts.push(sav);
    assert!(baskets::find(&b, "income").unwrap().income && !baskets::all(&b).iter().any(|c| c.name == "Income"));
    apply(&mut b, &c, KIND_OUT, dec!(4), "Groceries: Milk", p("2026-10-05"));
    apply(&mut b, &c, KIND_OUT, dec!(96), "groceries", p("2026-10-20"));
    assert!(baskets::find(&b, "Groceries: Milk").is_some());
    assert_eq!(baskets::spent(&b, "Groceries", "2026-10"), dec!(100));
    baskets::set_amount(&mut b, "Groceries", "2026-10", dec!(150));
    assert_eq!(baskets::set_aside(&b, "Groceries", "2026-11"), dec!(150));
    assert_eq!(baskets::carried(&b, "Groceries", "2026-11"), dec!(50));
    apply(&mut b, &c, KIND_OUT, dec!(180), "Groceries", p("2026-11-10"));
    assert_eq!(baskets::left(&b, "Groceries", "2026-11"), dec!(20));
    apply(&mut b, &c, KIND_OUT, dec!(40), "Groceries", p("2026-11-15"));
    b.settings.budget_style = Some(budget_styles::BASKETS.into());
    let over = baskets::over_plan(&b, "2026-11");
    assert!(over.len() == 1 && over[0].0 == "Groceries" && over[0].1 == dec!(20), "over plan by $20");
    assert!(ledger::attention(&b).iter().any(|a| a.urgency == 2 && a.basket.as_deref() == Some("Groceries")));
    baskets::set_amount(&mut b, "Dining out", "2026-11", dec!(60));
    b.basket_moves.push(BasketMove { month: Some("2026-11".into()), from: Some("Dining out".into()), to: Some("Groceries".into()), amount: dec!(20) });
    assert!(baskets::left(&b, "Groceries", "2026-11") == dec!(0) && baskets::left(&b, "Dining out", "2026-11") == dec!(40));
    assert_eq!(baskets::left(&b, "Dining out", "2026-12"), dec!(40));
    assert_eq!(baskets::needs(&b, "Dining out", "2026-12"), dec!(20));
    let i = b.categories.iter().position(|c| c.name == "Dining out").unwrap();
    b.categories[i].resets_each_month = true;
    assert!(baskets::left(&b, "Dining out", "2026-12") == dec!(0) && baskets::needs(&b, "Dining out", "2026-12") == dec!(60));
    b.categories[i].resets_each_month = false;
    apply(&mut b, &c, KIND_REFUND, dec!(5), "Groceries", d(2026, 11, 16));
    assert_eq!(baskets::spent(&b, "Groceries", "2026-11"), dec!(215));
    let before = baskets::left(&b, "Groceries", "2026-11");
    apply(&mut b, &c, KIND_IN, dec!(50), "Groceries", d(2026, 11, 17));
    assert!(baskets::came_in(&b, "Groceries", "2026-11") == dec!(50) && baskets::spent(&b, "Groceries", "2026-11") == dec!(215));
    assert_eq!(baskets::left(&b, "Groceries", "2026-11"), before + dec!(50));
    let everyday = ledger::total(&b, b.find_account(Some(&c)).unwrap());
    let sum: Decimal = baskets::all(&b).iter().map(|k| baskets::left(&b, &k.name, "2026-11") - baskets::expected(&b, &k.name, "2026-11")).sum();
    assert_eq!(baskets::not_in_a_basket(&b, "2026-11"), everyday - sum);
    {
        let mut by = Budget::default();
        by.fix_up();
        by.settings.budget_style = Some(budget_styles::BASKETS.into());
        let cy = Account { name: "Checking".into(), ..Account::default() };
        let y = cy.id.clone();
        by.accounts.push(cy);
        apply(&mut by, &y, KIND_IN, dec!(1923.68), "expenses", d(2026, 11, 1));
        apply(&mut by, &y, KIND_IN, dec!(387.50), "rent", d(2026, 11, 2));
        apply(&mut by, &y, KIND_OUT, dec!(779.95), "rent", d(2026, 11, 3));
        apply(&mut by, &y, KIND_OUT, dec!(50), "electric", d(2026, 11, 3));
        assert!(baskets::over_plan(&by, "2026-11").is_empty());
        assert_eq!(baskets::not_in_a_basket(&by, "2026-11"), dec!(0));
    }
    baskets::rename(&mut b, "Groceries", "Food");
    assert!(b.transactions.iter().any(|t| t.category == "Food: Milk") && baskets::set_aside(&b, "Food", "2026-11") == dec!(150) && baskets::find(&b, "Groceries").is_none());
    baskets::set_amount(&mut b, "Dining out", "2026-10", dec!(30));
    baskets::set_amount(&mut b, "Food", "2026-10", dec!(150));
    baskets::rename(&mut b, "Dining out", "Food");
    assert!(b.categories.iter().filter(|c| c.name == "Food").count() == 1 && baskets::set_aside(&b, "Food", "2026-10") == dec!(180));
    let vac = Goal { name: "Vacation".into(), target: dec!(1000), account_id: Some(s.clone()), ..Goal::default() };
    let ef = Goal { name: "Emergency".into(), kind: goal_kinds::EMERGENCY.into(), target: dec!(2000), account_id: Some(s.clone()), ..Goal::default() };
    let (vac_id, ef_id) = (vac.id.clone(), ef.id.clone());
    b.goals.push(vac);
    b.goals.push(ef);
    let g = |b: &Budget, id: &str| b.find_goal(Some(id)).unwrap().clone();
    let sav_a = |b: &Budget| b.find_account(Some(&s)).unwrap().clone();
    assert_eq!(goals::not_in_a_goal(&b, &sav_a(&b)), dec!(500));
    b.goal_moves.push(GoalMove { account_id: Some(s.clone()), to_goal_id: Some(vac_id.clone()), amount: dec!(300), ..GoalMove::default() });
    let tr = txn_editor::apply(&mut b, &c, &TxnDraft { kind: KIND_TRANSFER_OUT.into(), amount: dec!(100), other_account_id: Some(s.clone()), ..TxnDraft::default() }, None, true);
    let link = b.find_txn(Some(&tr)).unwrap().link_id.clone().unwrap();
    b.find_txn_mut(&link).unwrap().goal_id = Some(vac_id.clone());
    assert!(goals::saved(&b, &g(&b, &vac_id)) == dec!(400) && goals::percent(&b, &g(&b, &vac_id)) == 40 && goals::not_in_a_goal(&b, &sav_a(&b)) == dec!(200));
    b.goal_moves.push(GoalMove { account_id: Some(s.clone()), from_goal_id: Some(vac_id.clone()), to_goal_id: Some(ef_id.clone()), amount: dec!(50), ..GoalMove::default() });
    assert!(goals::saved(&b, &g(&b, &vac_id)) == dec!(350) && goals::saved(&b, &g(&b, &ef_id)) == dec!(50));
    let visa = Account { name: "Visa".into(), kind: account_types::CREDIT_CARD.into(), starting_balance: dec!(-800), ..Account::default() };
    let v = visa.id.clone();
    b.accounts.push(visa);
    let debt = Goal { name: "Pay off Visa".into(), kind: goal_kinds::DEBT.into(), target: dec!(800), account_id: Some(v.clone()), start_owed: dec!(800), ..Goal::default() };
    let debt_id = debt.id.clone();
    b.goals.push(debt);
    txn_editor::apply(&mut b, &c, &TxnDraft { kind: KIND_TRANSFER_OUT.into(), amount: dec!(200), other_account_id: Some(v.clone()), ..TxnDraft::default() }, None, true);
    assert!(goals::saved(&b, &g(&b, &debt_id)) == dec!(200) && goals::percent(&b, &g(&b, &debt_id)) == 25);
    let whole = Goal { name: "House".into(), target: dec!(500), account_id: Some(s.clone()), whole_account: true, ..Goal::default() };
    assert_eq!(goals::saved(&b, &whole), ledger::total(&b, &sav_a(&b)));
    assert_eq!(goals::months_to_reach(dec!(1000), dec!(0), dec!(200), dec!(0)), 5);
    assert_eq!(goals::monthly_needed(dec!(1000), dec!(400), 6, dec!(0)), dec!(100));
    let mi = goals::monthly_needed(dec!(1200), dec!(0), 12, dec!(5));
    println!("   interest: {mi}");
    assert!(mi < dec!(100) && mi > dec!(95));
    assert_eq!(goals::months_to_reach(dec!(1000), dec!(0), dec!(0), dec!(0)), -1);
    b.goals.iter_mut().find(|x| x.id == vac_id).unwrap().target_date = Some("2027-05-01".into());
    let (per, months) = goals::monthly_to_date(&b, &g(&b, &vac_id)).unwrap();
    assert!(months == 6 && per == dec!(108.34), "pace to a date: {per} for {months}");
    let json = storage::serialize(&b);
    let mut back = storage::deserialize_budget(&json).unwrap();
    back.fix_up();
    assert!(back.goals.len() == 3 && back.basket_moves.len() == 1 && back.categories.len() == b.categories.len());
    let mut old = Budget { format_version: 2, ..Budget::default() };
    old.transactions.push(Txn { category: "Pets: Food".into(), ..Txn::default() });
    old.fix_up();
    assert!(baskets::find(&old, "Pets").is_some() && baskets::find(&old, "Pets: Food").is_some() && baskets::find(&old, "Groceries").is_some());
    {
        let mut bx = Budget::default();
        bx.fix_up();
        bx.settings.budget_style = Some(budget_styles::BASKETS.into());
        let cx = Account { name: "Checking".into(), starting_balance: dec!(2000), ..Account::default() };
        let x = cx.id.clone();
        bx.accounts.push(cx);
        baskets::ensure(&mut bx, "Rent");
        baskets::set_amount(&mut bx, "Rent", "2026-11", dec!(500));
        baskets::fill(&mut bx, &[("Rent".into(), dec!(500))], "2026-11", None);
        let mut share = Recurring {
            name: "Rent share".into(),
            kind: rec_kinds::INCOME.into(),
            amount: dec!(500),
            account_id: Some(x.clone()),
            category: "Rent".into(),
            ..Recurring::default()
        };
        schedule::start(&mut share, d(2026, 11, 25));
        let share_id = share.id.clone();
        bx.recurring.push(share);
        apply(&mut bx, &x, KIND_OUT, dec!(1000), "Rent", d(2026, 11, 20));
        assert!(baskets::expected(&bx, "Rent", "2026-11") == dec!(500) && baskets::left(&bx, "Rent", "2026-11") == dec!(-500));
        assert!(baskets::shortfall(&bx, "Rent", "2026-11") == dec!(0) && baskets::over_plan(&bx, "2026-11").is_empty());
        schedule::mark_paid(&mut bx, &share_id, dec!(500), d(2026, 11, 25), Some(""));
        assert!(baskets::came_in(&bx, "Rent", "2026-11") == dec!(500) && baskets::expected(&bx, "Rent", "2026-11") == dec!(0) && baskets::left(&bx, "Rent", "2026-11") == dec!(0));
        assert_eq!(baskets::expected(&bx, "Rent", "2026-12"), dec!(500));
    }
    schedule::set_today(None);
}
