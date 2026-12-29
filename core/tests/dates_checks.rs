//! The C# Money Grove's HolidayTests, EarlyTests, LaterTests and PaidOffTests (all but the pictures), ported.

use chrono::NaiveDate;
use moneygrove_core::{
    baskets, holidays, ledger,
    model::*,
    s,
    schedule::{self, DueState},
    storage,
    txn_editor::{self, TxnDraft, KIND_IN, KIND_OUT},
};
use rust_decimal_macros::dec;

fn d(y: i32, m: u32, dd: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, dd).unwrap()
}

#[test]
fn bank_holidays() {
    assert_eq!(holidays::for_year(2026).len(), 10);
    assert_eq!(holidays::bank_holiday(d(2026, 11, 26)), Some("Thanksgiving"));
    assert_eq!(holidays::bank_holiday(d(2026, 1, 19)), Some("Martin Luther King Jr. Day"));
    assert_eq!(holidays::bank_holiday(d(2026, 5, 25)), Some("Memorial Day"));
    assert_eq!(holidays::bank_holiday(d(2026, 9, 7)), Some("Labor Day"));
    assert_eq!(holidays::bank_holiday(d(2026, 10, 12)), Some("Columbus Day"));
    assert_eq!(holidays::bank_holiday(d(2026, 2, 16)), Some("Presidents Day"));
    assert!(holidays::bank_holiday(d(2026, 7, 3)).is_none() && holidays::bank_holiday(d(2026, 7, 4)).is_none());
    assert!(holidays::bank_holiday(d(2027, 12, 27)).is_none() && holidays::bank_holiday(d(2027, 12, 25)).is_none());
    assert_eq!(holidays::bank_holiday(d(2026, 6, 19)), Some("Juneteenth"));
    assert!(holidays::bank_holiday(d(2027, 6, 21)).is_none());
    assert_eq!(holidays::bank_holiday(d(2027, 7, 5)), Some("Independence Day"));
    assert_eq!(holidays::bank_holiday(d(2026, 11, 11)), Some("Veterans Day"));
    assert_eq!(holidays::bank_holiday(d(2026, 12, 25)), Some("Christmas Day"));
    assert_eq!(holidays::bank_holiday(d(2027, 1, 1)), Some("New Year's Day"));
    schedule::set_bank_holidays(true);
    assert_eq!(schedule::adjust_weekend(d(2026, 11, 26), weekend_rules::BEFORE), d(2026, 11, 25));
    assert_eq!(schedule::adjust_weekend(d(2026, 11, 26), weekend_rules::AFTER), d(2026, 11, 27));
    assert_eq!(schedule::adjust_weekend(d(2026, 9, 7), weekend_rules::NEAREST), d(2026, 9, 8));
    assert_eq!(schedule::adjust_weekend(d(2026, 9, 6), weekend_rules::AFTER), d(2026, 9, 8));
    assert_eq!(schedule::adjust_weekend(d(2026, 9, 6), weekend_rules::NEAREST), d(2026, 9, 4));
    assert_eq!(schedule::adjust_weekend(d(2026, 11, 26), weekend_rules::AS_IS), d(2026, 11, 26));
    assert_eq!(schedule::earliest_for(d(2026, 11, 27), 2), d(2026, 11, 24));
    let mut b = Budget::default();
    b.fix_up();
    let chk = Account { name: "Checking".into(), starting_balance: dec!(100), ..Account::default() };
    let c = chk.id.clone();
    b.accounts.push(chk);
    let mut pay = Recurring {
        kind: rec_kinds::INCOME.into(),
        name: "Paycheck".into(),
        amount: dec!(900),
        account_id: Some(c),
        frequency: frequencies::MONTHLY.into(),
        weekend: weekend_rules::BEFORE.into(),
        ..Recurring::default()
    };
    schedule::start(&mut pay, d(2026, 12, 25));
    b.recurring.push(pay.clone());
    schedule::set_today(Some(d(2026, 12, 20)));
    assert_eq!(schedule::due(&pay), d(2026, 12, 24));
    let said = s::attention_recurring(&b, &pay);
    println!("   said: {said}");
    assert!(said.contains("moved from Friday, December 25, for Christmas Day"));
    schedule::set_bank_holidays(false);
    assert!(schedule::due(&pay) == d(2026, 12, 25) && !s::attention_recurring(&b, &pay).contains("moved"));
    schedule::set_today(None);
}

#[test]
fn early_payments() {
    assert_eq!(schedule::earliest_for(d(2026, 11, 27), 2), d(2026, 11, 25));
    assert_eq!(schedule::earliest_for(d(2026, 11, 30), 2), d(2026, 11, 26));
    assert_eq!(schedule::earliest_for(d(2026, 11, 27), 0), d(2026, 11, 27));
    assert!(schedule::adjust_weekend(d(2026, 11, 28), weekend_rules::NEAREST) == d(2026, 11, 27) && schedule::adjust_weekend(d(2026, 11, 29), weekend_rules::NEAREST) == d(2026, 11, 30));
    let mut b = Budget::default();
    b.fix_up();
    let chk = Account { name: "Checking".into(), starting_balance: dec!(100), ..Account::default() };
    let c = chk.id.clone();
    b.accounts.push(chk);
    let mut pay = Recurring {
        kind: rec_kinds::INCOME.into(),
        name: "Paycheck".into(),
        amount: dec!(1200),
        account_id: Some(c.clone()),
        frequency: frequencies::EVERY_TWO_WEEKS.into(),
        weekend: weekend_rules::BEFORE.into(),
        early_days: 2,
        ..Recurring::default()
    };
    schedule::start(&mut pay, d(2026, 11, 28));
    let pid = pay.id.clone();
    b.recurring.push(pay.clone());
    assert!(schedule::due(&pay) == d(2026, 11, 27) && schedule::earliest(&pay) == d(2026, 11, 25));
    schedule::set_today(Some(d(2026, 11, 24)));
    assert!(schedule::state(&pay) != DueState::CanComeNow && !schedule::needing_attention(&b).iter().any(|r| r.id == pid));
    assert!(s::attention_recurring(&b, &pay).contains("can arrive as early as Wednesday"));
    schedule::set_today(Some(d(2026, 11, 25)));
    assert!(schedule::state(&pay) == DueState::CanComeNow && schedule::needing_attention(&b).iter().any(|r| r.id == pid));
    println!("   said: {}", s::attention_recurring(&b, &pay));
    assert_eq!(s::due_state_name(&pay), "Could arrive any day now");
    let mut rent = Recurring {
        kind: rec_kinds::BILL.into(),
        name: "Rent".into(),
        amount: dec!(150),
        account_id: Some(c.clone()),
        frequency: frequencies::MONTHLY.into(),
        early_days: 2,
        ..Recurring::default()
    };
    schedule::start(&mut rent, d(2026, 12, 1));
    let rid = rent.id.clone();
    b.recurring.push(rent);
    let ca = b.find_account(Some(&c)).unwrap().clone();
    let w = schedule::look_ahead(&b, &ca, 2).unwrap();
    assert!(w.trigger_id.as_deref() == Some(rid.as_str()) && w.date == d(2026, 11, 27));
    b.settings.count_expected_income = true;
    let w = schedule::look_ahead(&b, &ca, 2).unwrap();
    assert_eq!(w.trigger_id.as_deref(), Some(rid.as_str()));
    b.find_recurring_mut(&rid).unwrap().early_days = 0;
    assert!(schedule::look_ahead(&b, &ca, 2).is_none());
    assert!(schedule::days_from_window(&pay, d(2026, 11, 25)) == 0.0 && schedule::days_from_window(&pay, d(2026, 11, 24)) == 1.0);
    assert_eq!(schedule::days_from_window(&pay, d(2026, 11, 29)), 2.0);
    schedule::set_today(None);
}

#[test]
fn dated_later() {
    schedule::set_today(Some(d(2026, 11, 25)));
    let mut b = Budget::default();
    b.fix_up();
    let chk = Account { name: "Checking".into(), starting_balance: dec!(3000), starting_date: "2026-11-01".into(), buffer: dec!(100), ..Account::default() };
    let c = chk.id.clone();
    b.accounts.push(chk);
    let t = txn_editor::apply(&mut b, &c, &TxnDraft { kind: KIND_OUT.into(), payee: "Sam".into(), amount: dec!(250), date: d(2026, 12, 1), cleared: true, ..TxnDraft::default() }, None, true);
    b.find_txn_mut(&t).unwrap().created_at = Some("2026-11-25T09:00:00".into());
    let ca = |b: &Budget| b.find_account(Some(&c)).unwrap().clone();
    assert!(ledger::total(&b, &ca(&b)) == dec!(3000) && ledger::cleared(&b, &ca(&b)) == dec!(3000));
    assert!(ledger::projected(&b, &ca(&b)) == dec!(2750) && ledger::last_later(&b, &ca(&b)) == Some(d(2026, 12, 1)));
    assert_eq!(s::account_row(&ca(&b), dec!(3000), dec!(3000), Some(dec!(2750)), Some(d(2026, 12, 1))), "Checking, $3,000.00, by December 1 $2,750.00");
    assert_eq!(s::projected_said(&ca(&b), dec!(2750), Some(d(2026, 12, 1)), dec!(3000)), " By December 1, with entries dated later: $2,750.00.");
    assert_eq!(s::projected_said(&ca(&b), dec!(3000), None, dec!(3000)), "");
    schedule::set_today(Some(d(2026, 12, 1)));
    assert!(ledger::total(&b, &ca(&b)) == dec!(2750) && ledger::last_later(&b, &ca(&b)).is_none());
    schedule::set_today(Some(d(2026, 11, 25)));
    assert!(ledger::check_overdraw(&b, &ca(&b), dec!(-2700), None, Some(d(2026, 11, 25))).is_none());
    assert!(ledger::check_overdraw(&b, &ca(&b), dec!(-2700), None, Some(d(2026, 12, 2))).is_some());
    assert!(txn_editor::check(&b, &c, &TxnDraft { kind: KIND_OUT.into(), amount: dec!(2800), date: d(2026, 11, 25), ..TxnDraft::default() }, None).is_none());
    let pay = txn_editor::apply(&mut b, &c, &TxnDraft { kind: KIND_IN.into(), payee: "Paycheck".into(), amount: dec!(900), date: d(2026, 11, 28), ..TxnDraft::default() }, None, true);
    b.find_txn_mut(&pay).unwrap().created_at = Some("2026-11-25T09:30:00".into());
    assert!(!baskets::asks_where_it_goes(&b, b.find_txn(Some(&pay)).unwrap()));
    assert!(ledger::arrived(&b, d(2026, 11, 25)).is_empty());
    schedule::set_today(Some(d(2026, 11, 28)));
    assert!(baskets::asks_where_it_goes(&b, b.find_txn(Some(&pay)).unwrap()));
    assert_eq!(ledger::arrived(&b, d(2026, 11, 25)).iter().map(|x| x.payee.as_str()).collect::<Vec<_>>(), vec!["Paycheck"]);
    assert!(schedule::as_of(d(2026, 11, 25), || ledger::total(&b, &ca(&b))) == dec!(3000) && schedule::today() == d(2026, 11, 28));
    schedule::set_today(Some(d(2026, 12, 1)));
    assert_eq!(ledger::arrived(&b, d(2026, 11, 28)).iter().map(|x| x.payee.as_str()).collect::<Vec<_>>(), vec!["Sam"]);
    b.transactions.retain(|x| x.id != pay);
    schedule::set_today(Some(d(2026, 11, 25)));
    assert!(schedule::look_ahead(&b, &ca(&b), 7).is_none());
    txn_editor::apply(&mut b, &c, &TxnDraft { kind: KIND_OUT.into(), payee: "Rent".into(), amount: dec!(2700), date: d(2026, 11, 25), ..TxnDraft::default() }, None, true);
    let ahead = schedule::look_ahead(&b, &ca(&b), 7).unwrap();
    assert!(ahead.trigger_name == "Sam" && s::attention_look_ahead(&b, &ahead).contains("when Sam, $250.00, goes out"));
    assert_eq!(ledger::start_account(&b).map(|a| a.id.clone()), Some(c.clone()));
    let sav = Account { name: "Savings".into(), kind: account_types::SAVINGS.into(), ..Account::default() };
    let sv = sav.id.clone();
    b.accounts.push(sav);
    assert!(ledger::start_account(&b).is_none());
    b.settings.open_to = Some(sv.clone());
    assert_eq!(ledger::start_account(&b).map(|a| a.id.clone()), Some(sv.clone()));
    b.find_account_mut(&sv).unwrap().closed = true;
    assert_eq!(ledger::start_account(&b).map(|a| a.id.clone()), Some(c.clone()));
    b.settings.open_to = Some(OPEN_TO_HOME.into());
    b.find_account_mut(&sv).unwrap().closed = false;
    assert!(ledger::start_account(&b).is_none());
    let round = storage::deserialize_budget(&storage::serialize(&b)).unwrap();
    assert_eq!(round.settings.open_to.as_deref(), Some(OPEN_TO_HOME));
    schedule::set_today(None);
}

#[test]
fn paid_off() {
    schedule::set_today(Some(d(2026, 11, 24)));
    let mut b = Budget::default();
    b.fix_up();
    b.accounts.push(Account { name: "Checking".into(), starting_balance: dec!(5000), starting_date: "2026-09-01".into(), ..Account::default() });
    let visa = Account {
        name: "Visa".into(),
        kind: account_types::CREDIT_CARD.into(),
        starting_balance: dec!(-400),
        credit_limit: dec!(1000),
        starting_date: "2026-09-01".into(),
        ..Account::default()
    };
    let v = visa.id.clone();
    b.accounts.push(visa);
    let a = |b: &Budget, id: &str| b.find_account(Some(id)).unwrap().clone();
    assert!(!ledger::is_paid_off(&b, &a(&b, &v)) && ledger::last_owing_days(&b, &a(&b, &v)) == -1);
    txn_editor::apply(&mut b, &v, &TxnDraft { kind: KIND_IN.into(), payee: "Payment".into(), amount: dec!(400), date: d(2026, 11, 20), ..TxnDraft::default() }, None, true);
    assert!(ledger::is_paid_off(&b, &a(&b, &v)) && ledger::last_owing_days(&b, &a(&b, &v)) == 80 && ledger::worth_celebrating(&b, &a(&b, &v)));
    let disc = Account { name: "Discover".into(), kind: account_types::CREDIT_CARD.into(), credit_limit: dec!(1000), starting_date: "2026-09-01".into(), ..Account::default() };
    let di = disc.id.clone();
    b.accounts.push(disc);
    assert!(!ledger::is_paid_off(&b, &a(&b, &di)));
    txn_editor::apply(&mut b, &di, &TxnDraft { kind: KIND_OUT.into(), payee: "Kroger".into(), amount: dec!(60), date: d(2026, 11, 2), ..TxnDraft::default() }, None, true);
    txn_editor::apply(&mut b, &di, &TxnDraft { kind: KIND_IN.into(), payee: "Payment".into(), amount: dec!(60), date: d(2026, 11, 18), ..TxnDraft::default() }, None, true);
    assert!(ledger::is_paid_off(&b, &a(&b, &di)) && !ledger::worth_celebrating(&b, &a(&b, &di)));
    let car = Account { name: "Car loan".into(), kind: account_types::LOAN.into(), starting_balance: dec!(-300), starting_date: "2026-11-10".into(), ..Account::default() };
    let ci = car.id.clone();
    assert!(car.is_credit() && car.is_loan() && !car.is_card());
    b.accounts.push(car);
    assert!(ledger::owed_kinds(&b) == "credit cards and loans" && s::all_accounts_total_with_cards("$1.00", ledger::owed_kinds(&b)).contains("including credit cards and loans"));
    assert_eq!(ledger::all_accounts_total(&b), dec!(5000) - dec!(300));
    assert!(ledger::check_overdraw(&b, &a(&b, &ci), dec!(-50), None, None).is_none());
    txn_editor::apply(&mut b, &ci, &TxnDraft { kind: KIND_IN.into(), payee: "Final payment".into(), amount: dec!(300), date: d(2026, 11, 15), ..TxnDraft::default() }, None, true);
    assert!(ledger::worth_celebrating(&b, &a(&b, &ci)));
    assert!(s::garden_card("Visa", dec!(0), false, true).contains("sprout") && s::card_row_words(dec!(0), false, true).contains("paid off"));
    assert_eq!(s::paid_off_said("Visa", Some("Pip"), true), "Visa is paid off. Pip planted a sprout where the stairs were.");
    assert_eq!(s::paid_off_said("Visa", Some("Pip"), false), "Visa is paid off.");
    assert_eq!(s::draft_kind_name(KIND_IN, &a(&b, &ci)), "Payment (money in)");
    assert!(s::account_type_name(account_types::LOAN).starts_with("Loan"));
    schedule::set_today(None);
}
