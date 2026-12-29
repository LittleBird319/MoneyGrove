//! The C# Money Grove's ScheduleTests, ported.

use chrono::NaiveDate;
use moneygrove_core::{
    ledger,
    model::*,
    schedule::{self, DueState},
    storage,
};
use rust_decimal_macros::dec;

fn d(y: i32, m: u32, dd: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, dd).unwrap()
}

fn r(freq: &str, first: NaiveDate) -> Recurring {
    let mut r = Recurring { name: "X".into(), amount: dec!(10), frequency: freq.into(), ..Recurring::default() };
    schedule::start(&mut r, first);
    r
}

fn next(r: &mut Recurring) -> NaiveDate {
    schedule::advance(r);
    schedule::scheduled(r)
}

#[test]
fn schedules() {
    let mut m = r(frequencies::MONTHLY, d(2026, 1, 31));
    assert!(next(&mut m) == d(2026, 2, 28) && next(&mut m) == d(2026, 3, 31) && next(&mut m) == d(2026, 4, 30), "monthly on the 31st");
    let mut last = Recurring { frequency: frequencies::MONTHLY.into(), last_day_of_month: true, ..Recurring::default() };
    schedule::start(&mut last, d(2026, 2, 10));
    assert!(schedule::scheduled(&last) == d(2026, 2, 28) && next(&mut last) == d(2026, 3, 31), "last day of the month");
    let mut tw = Recurring { frequency: frequencies::TWICE_A_MONTH.into(), day_of_month: 1, second_day: 15, ..Recurring::default() };
    schedule::start(&mut tw, d(2026, 1, 15));
    assert!(next(&mut tw) == d(2026, 2, 1) && next(&mut tw) == d(2026, 2, 15) && next(&mut tw) == d(2026, 3, 1), "twice a month");
    let mut twl = Recurring { frequency: frequencies::TWICE_A_MONTH.into(), day_of_month: 15, last_day_of_month: true, ..Recurring::default() };
    schedule::start(&mut twl, d(2026, 2, 15));
    assert!(next(&mut twl) == d(2026, 2, 28) && next(&mut twl) == d(2026, 3, 15), "15th and last day");
    assert_eq!(next(&mut r(frequencies::EVERY_TWO_WEEKS, d(2026, 11, 20))), d(2026, 12, 4));
    assert_eq!(next(&mut r(frequencies::YEARLY, d(2028, 2, 29))), d(2029, 2, 28));
    let mut c = Recurring { frequency: frequencies::CUSTOM.into(), custom_every: 3, custom_unit: "months".into(), ..Recurring::default() };
    schedule::start(&mut c, d(2026, 1, 10));
    assert_eq!(next(&mut c), d(2026, 4, 10));
    let mut w = r(frequencies::MONTHLY, d(2026, 11, 28));
    w.weekend = weekend_rules::BEFORE.into();
    assert_eq!(schedule::due(&w), d(2026, 11, 27));
    w.weekend = weekend_rules::AFTER.into();
    assert_eq!(schedule::due(&w), d(2026, 11, 30));
    assert_eq!(next(&mut w), d(2026, 12, 28), "weekend rule doesn't drift");

    schedule::set_today(Some(d(2026, 11, 21)));
    let mut b = Budget::default();
    b.fix_up();
    let chk = Account { name: "Checking".into(), starting_balance: dec!(500), ..Account::default() };
    let sav = Account { name: "Savings".into(), kind: account_types::SAVINGS.into(), starting_balance: dec!(1000), ..Account::default() };
    let (chk_id, sav_id) = (chk.id.clone(), sav.id.clone());
    b.accounts.push(chk);
    b.accounts.push(sav);
    let mut rent = Recurring { name: "Rent".into(), amount: dec!(450), account_id: Some(chk_id.clone()), remind_days: 3, ..Recurring::default() };
    schedule::start(&mut rent, d(2026, 11, 23));
    let mut pay = Recurring {
        name: "Paycheck".into(),
        kind: rec_kinds::INCOME.into(),
        amount: dec!(1200),
        account_id: Some(chk_id.clone()),
        frequency: frequencies::EVERY_TWO_WEEKS.into(),
        ..Recurring::default()
    };
    schedule::start(&mut pay, d(2026, 11, 22));
    let mut elec =
        Recurring { name: "Electric".into(), amount: dec!(85), amount_varies: true, account_id: Some(chk_id.clone()), autopay: true, ..Recurring::default() };
    schedule::start(&mut elec, d(2026, 11, 19));
    let (rent_id, pay_id, elec_id) = (rent.id.clone(), pay.id.clone(), elec.id.clone());
    b.recurring.extend([rent, pay, elec]);
    let rr = |b: &Budget, id: &str| b.find_recurring(Some(id)).unwrap().clone();
    assert!(schedule::state(&rr(&b, &rent_id)) == DueState::DueSoon && schedule::state(&rr(&b, &elec_id)) == DueState::NotYetPaid);
    let att = ledger::attention(&b);
    for a in &att {
        println!("   {} {}", a.urgency, a.text);
    }
    let chk_a = b.find_account(Some(&chk_id)).unwrap().clone();
    let la = schedule::look_ahead(&b, &chk_a, 2).unwrap();
    assert!(la.balance == dec!(-35) && la.trigger_id.as_deref() == Some(rent_id.as_str()) && la.income_not_counted, "look-ahead");
    b.settings.count_expected_income = true;
    assert!(schedule::look_ahead(&b, &chk_a, 2).is_none());
    b.settings.count_expected_income = false;
    assert!(att[0].urgency == 0 && att[1].recurring_id.as_deref() == Some(elec_id.as_str()) && att[2].recurring_id.as_deref() == Some(rent_id.as_str()));
    assert!(!att.iter().any(|a| a.recurring_id.as_deref() == Some(pay_id.as_str())));
    let t = schedule::mark_paid(&mut b, &elec_id, dec!(91.20), d(2026, 11, 21), None);
    let tt = b.find_txn(Some(&t)).unwrap();
    assert!(tt.amount == dec!(-91.20) && !tt.cleared && tt.recurring_id.as_deref() == Some(elec_id.as_str()));
    assert_eq!(schedule::scheduled(&rr(&b, &elec_id)), d(2026, 12, 19));
    let (est, n) = schedule::suggest_estimate(&b, &rr(&b, &elec_id));
    assert!(est == Some(dec!(91.20)) && n == 1);
    schedule::advance(b.find_recurring_mut(&pay_id).unwrap());
    assert_eq!(schedule::scheduled(&rr(&b, &pay_id)), d(2026, 12, 6));
    {
        let rent = b.find_recurring_mut(&rent_id).unwrap();
        rent.next_date_override = Some(date_text(d(2026, 11, 30)));
        rent.next_amount_override = Some(dec!(500));
    }
    assert!(schedule::due(&rr(&b, &rent_id)) == d(2026, 11, 30) && rr(&b, &rent_id).next_amount() == dec!(500));
    let amt = rr(&b, &rent_id).next_amount();
    schedule::mark_paid(&mut b, &rent_id, amt, d(2026, 11, 30), None);
    let rent = rr(&b, &rent_id);
    assert!(schedule::scheduled(&rent) == d(2026, 12, 23) && rent.next_amount_override.is_none() && rent.next_date_override.is_none());
    let mut phone = Recurring { name: "Phone".into(), amount: dec!(60), account_id: Some(chk_id.clone()), remind_days: 3, ..Recurring::default() };
    schedule::start(&mut phone, d(2026, 11, 21));
    let phone_id = phone.id.clone();
    b.recurring.push(phone);
    assert!(schedule::payment_to_take_back(&b, &rr(&b, &phone_id)).is_none());
    let before = ledger::total(&b, &chk_a);
    let pt = schedule::mark_paid(&mut b, &phone_id, dec!(60), d(2026, 11, 21), None);
    let tb = schedule::payment_to_take_back(&b, &rr(&b, &phone_id)).map(|t| t.id.clone());
    assert_eq!(tb.as_deref(), Some(pt.as_str()));
    schedule::take_back(&mut b, &phone_id, &pt);
    assert!(schedule::scheduled(&rr(&b, &phone_id)) == d(2026, 11, 21) && b.find_txn(Some(&pt)).is_none() && ledger::total(&b, &chk_a) == before);
    let pt2 = schedule::mark_paid(&mut b, &phone_id, dec!(60), d(2026, 11, 21), None);
    b.find_txn_mut(&pt2).unwrap().cleared = true;
    assert!(schedule::payment_to_take_back(&b, &rr(&b, &phone_id)).is_none());
    b.find_txn_mut(&pt2).unwrap().cleared = false;
    schedule::set_today(Some(d(2026, 12, 19)));
    assert!(schedule::payment_to_take_back(&b, &rr(&b, &phone_id)).is_none());
    schedule::set_today(Some(d(2026, 11, 21)));
    let mut tr = Recurring {
        name: "To savings".into(),
        kind: rec_kinds::TRANSFER.into(),
        amount: dec!(50),
        account_id: Some(chk_id.clone()),
        to_account_id: Some(sav_id.clone()),
        ..Recurring::default()
    };
    schedule::start(&mut tr, d(2026, 11, 21));
    let tr_id = tr.id.clone();
    b.recurring.push(tr);
    schedule::mark_paid(&mut b, &tr_id, dec!(50), d(2026, 11, 21), None);
    assert_eq!(ledger::total(&b, b.find_account(Some(&sav_id)).unwrap()), dec!(1050));
    b.find_recurring_mut(&tr_id).unwrap().paused = true;
    assert!(schedule::state(&rr(&b, &tr_id)) == DueState::Paused && !schedule::needing_attention(&b).iter().any(|r| r.id == tr_id));
    let mut b2 = Budget::default();
    b2.fix_up();
    b2.accounts.push(Account { name: "A".into(), ..Account::default() });
    assert!(ledger::attention(&b2).iter().any(|a| a.is_bills_note) && !ledger::opening_summary(&b2).contains("No bills"));
    b2.settings.bills_note_dismissed = true;
    assert!(!ledger::attention(&b2).iter().any(|a| a.is_bills_note));
    let json = storage::serialize(&b);
    let mut back = storage::deserialize_budget(&json).unwrap();
    back.fix_up();
    assert!(back.recurring.len() == b.recurring.len() && back.recurring.iter().find(|r| r.name == "Electric").unwrap().amount_varies);
    assert!(back.transactions.iter().any(|x| x.recurring_id.as_deref() == Some(elec_id.as_str())));

    let mut bq = Budget::default();
    bq.fix_up();
    let cq = Account { name: "Checking".into(), starting_balance: dec!(100), ..Account::default() };
    let cq_id = cq.id.clone();
    bq.accounts.push(cq);
    for (date, amt, name) in [
        ("2026-11-01", dec!(-30), "a Groceries"),
        ("2026-11-01", dec!(200), "b Paycheck"),
        ("2026-11-05", dec!(-500), "c Rent"),
        ("2026-11-06", dec!(-20), "d Phone"),
        ("2026-11-15", dec!(600), "e Paycheck"),
        ("2026-11-16", dec!(-40), "f Water"),
    ] {
        bq.transactions.push(Txn {
            account_id: Some(cq_id.clone()),
            date: date.into(),
            amount: amt,
            payee: name.into(),
            kind: if amt > dec!(0) { txn_kinds::MONEY_IN.into() } else { txn_kinds::MONEY_OUT.into() },
            created_at: Some(name.into()),
            ..Txn::default()
        });
    }
    let cqa = bq.find_account(Some(&cq_id)).unwrap();
    let order: Vec<String> = ledger::in_order(&bq, cqa).iter().map(|x| x.payee[..1].to_owned()).collect();
    assert_eq!(order.join(","), "b,a,d,e,c,f");
    schedule::set_today(None);
}
