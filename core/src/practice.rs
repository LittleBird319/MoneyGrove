//! The practice budget: a made-up budget to try everything in without touching real money. It's built fresh
//! around today's date, so its bills are coming up, its paycheck came in recently and its baskets are part
//! way through the month.

use std::path::PathBuf;

use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use crate::{
    baskets,
    dates::{add_days, add_months},
    model::*,
    pictures, s, schedule, storage,
    txn_editor::{self, TxnDraft, KIND_IN, KIND_OUT, KIND_TRANSFER_OUT},
};

pub fn file_path() -> PathBuf {
    storage::app_folder().join(s::PRACTICE_FILE_NAME)
}

/// A fresh practice budget, dated around this day.
pub fn make(today: NaiveDate) -> Budget {
    let mut b = Budget { name: s::PRACTICE_NAME.into(), is_practice: true, ..Budget::default() };
    b.settings.budget_style = Some(budget_styles::BASKETS.into());
    b.settings.setup_finished = true;
    b.settings.arrivals_checked_through = Some(date_text(today));
    baskets::start_categories(&mut b);
    b.fix_up();
    b.settings.fills_from = Some(baskets::this_month());
    let start = date_text(add_days(today, -35));
    let chk = Account { name: "Everyday checking".into(), kind: account_types::CHECKING.into(), starting_balance: dec!(1420), starting_date: start.clone(), buffer: dec!(100), ..Account::default() };
    let sav = Account { name: "Savings".into(), kind: account_types::SAVINGS.into(), starting_balance: dec!(650), starting_date: start.clone(), ..Account::default() };
    let card = Account {
        name: "Sample Visa".into(),
        kind: account_types::CREDIT_CARD.into(),
        starting_balance: dec!(-1240),
        starting_date: start.clone(),
        credit_limit: dec!(3000),
        interest_rate: dec!(24.99),
        ..Account::default()
    };
    let loan = Account { name: "Car loan".into(), kind: account_types::LOAN.into(), starting_balance: dec!(-3200), starting_date: start.clone(), interest_rate: dec!(6.9), ..Account::default() };
    let (c, sv, cd, ln) = (chk.id.clone(), sav.id.clone(), card.id.clone(), loan.id.clone());
    let (card_name, loan_name) = (card.name.clone(), loan.name.clone());
    b.accounts.extend([chk, sav, card, loan]);
    b.settings.main_account_id = Some(c.clone());

    let add = |b: &mut Budget, a: &str, d: TxnDraft| txn_editor::apply(b, a, &d, None, true);
    let dr = |kind: &str, payee: &str, amount: Decimal, days: i64, cat: &str, cleared: bool| TxnDraft {
        kind: kind.into(),
        payee: payee.into(),
        amount,
        date: add_days(today, days),
        category: cat.into(),
        cleared,
        ..TxnDraft::default()
    };
    let pay = add(&mut b, &c, dr(KIND_IN, "Paycheck", dec!(1150), -12, "Income", true));
    add(&mut b, &c, dr(KIND_OUT, "Corner Market", dec!(86.42), -10, "Groceries", true));
    add(&mut b, &c, dr(KIND_OUT, "Drugstore", dec!(12.99), -8, "Health", true));
    add(&mut b, &c, dr(KIND_OUT, "Fuel Stop", dec!(38), -6, "Transportation", true));
    add(&mut b, &c, dr(KIND_OUT, "Pizza Place", dec!(24.50), -4, "Dining out", false));
    add(&mut b, &c, dr(KIND_OUT, "Corner Market", dec!(54.18), -3, "Groceries", false));
    add(&mut b, &cd, dr(KIND_OUT, "Online store", dec!(42.99), -7, "Shopping", true));
    add(&mut b, &c, TxnDraft { other_account_id: Some(cd.clone()), interest: dec!(25), ..dr(KIND_TRANSFER_OUT, "", dec!(150), -20, "", true) });
    let to_savings = add(&mut b, &c, TxnDraft { other_account_id: Some(sv.clone()), ..dr(KIND_TRANSFER_OUT, "", dec!(100), -11, "", true) });
    add(&mut b, &c, dr(KIND_OUT, "Birthday gift", dec!(30), 5, "Gifts", false));

    // Anything more than a few days old has cleared at the bank.
    for t in b.transactions.iter_mut().filter(|t| t.when() <= add_days(today, -5)) {
        t.cleared = true;
        let on = add_days(t.when(), 2);
        t.cleared_on = Some(date_text(if on > today { today } else { on }));
    }

    let rec = |b: &mut Budget, mut r: Recurring, next: NaiveDate| {
        r.remind_days = 3;
        schedule::start(&mut r, next);
        b.recurring.push(r);
    };
    let rr = |kind: &str, name: &str, amount: Decimal, cat: &str| Recurring {
        kind: kind.into(),
        name: name.into(),
        amount,
        account_id: Some(c.clone()),
        category: cat.into(),
        ..Recurring::default()
    };
    rec(&mut b, Recurring { frequency: frequencies::EVERY_TWO_WEEKS.into(), ..rr(rec_kinds::INCOME, "Paycheck", dec!(1150), "Income") }, add_days(today, 2));
    rec(&mut b, rr(rec_kinds::BILL, "Rent", dec!(875), "Housing"), next_day(today, 1));
    rec(&mut b, Recurring { amount_varies: true, ..rr(rec_kinds::BILL, "Electric", dec!(95), "Utilities") }, add_days(today, 3));
    rec(&mut b, Recurring { autopay: true, ..rr(rec_kinds::BILL, "Phone", dec!(55), "Phone and internet") }, add_days(today, 9));
    rec(&mut b, rr(rec_kinds::BILL, "Streaming service", dec!(15.49), "Subscriptions"), add_days(today, 14));
    rec(&mut b, Recurring { to_account_id: Some(cd.clone()), ..rr(rec_kinds::TRANSFER, &s::transfer_to(&card_name), dec!(150), "") }, add_days(today, 10));
    rec(&mut b, Recurring { to_account_id: Some(ln.clone()), ..rr(rec_kinds::TRANSFER, &s::transfer_to(&loan_name), dec!(289), "") }, add_days(today, 17));

    let emergency = Goal { kind: goal_kinds::EMERGENCY.into(), name: "Emergency fund".into(), target: dec!(1000), account_id: Some(sv.clone()), ..Goal::default() };
    let trip = Goal {
        kind: goal_kinds::SAVE.into(),
        name: "Vacation".into(),
        target: dec!(500),
        account_id: Some(sv.clone()),
        target_date: Some(date_text(add_months(today, 6))),
        ..Goal::default()
    };
    let payoff = Goal {
        kind: goal_kinds::DEBT.into(),
        name: format!("Pay off {card_name}"),
        target: dec!(1300),
        account_id: Some(cd.clone()),
        start_owed: dec!(1300),
        ..Goal::default()
    };
    let (eid, tid) = (emergency.id.clone(), trip.id.clone());
    b.goals.extend([emergency, trip, payoff]);
    b.goal_moves.push(GoalMove { date: start, account_id: Some(sv.clone()), to_goal_id: Some(eid), amount: dec!(650), ..GoalMove::default() });
    if let Some(link) = b.find_txn(Some(&to_savings)).and_then(|t| t.link_id.clone())
        && let Some(t) = b.find_txn_mut(&link)
    {
        t.goal_id = Some(tid);
    }

    let month = baskets::this_month();
    for (k, v) in [
        ("Housing", dec!(875)),
        ("Groceries", dec!(400)),
        ("Utilities", dec!(150)),
        ("Phone and internet", dec!(55)),
        ("Transportation", dec!(150)),
        ("Dining out", dec!(80)),
        ("Health", dec!(50)),
        ("Entertainment", dec!(40)),
        ("Subscriptions", dec!(20)),
        ("Shopping", dec!(60)),
        ("Gifts", dec!(40)),
    ] {
        baskets::set_amount(&mut b, k, &month, v);
    }
    let fills: Vec<(String, Decimal)> = [
        ("Groceries", dec!(250)),
        ("Transportation", dec!(100)),
        ("Dining out", dec!(60)),
        ("Health", dec!(30)),
        ("Shopping", dec!(50)),
        ("Gifts", dec!(40)),
        ("Utilities", dec!(100)),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v))
    .collect();
    baskets::fill(&mut b, &fills, &month, Some(&pay));
    pictures::update_trees(&mut b);
    b
}

/// The next time this day of the month comes round, after today.
fn next_day(today: NaiveDate, day: u32) -> NaiveDate {
    let d = NaiveDate::from_ymd_opt(today.year(), today.month(), day).expect("valid");
    if d > today { d } else { add_months(d, 1) }
}

/// Writes a fresh practice budget to its file.
pub fn create_fresh() -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(storage::app_folder())?;
    let b = make(schedule::today());
    storage::save_budget(&file_path(), &b, None)?;
    Ok(file_path())
}
