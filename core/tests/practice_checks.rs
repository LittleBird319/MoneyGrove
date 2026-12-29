//! The C# Money Grove's PracticeTests and DateTests (the typed dates), ported.

use chrono::NaiveDate;
use moneygrove_core::{baskets, dates, goals, ledger, practice, schedule, storage};
use rust_decimal_macros::dec;

fn d(y: i32, m: u32, dd: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, dd).unwrap()
}

#[test]
fn typed_dates() {
    let today = d(2026, 11, 22);
    let is = |t: &str, y, m, dd, df: bool| assert_eq!(dates::try_parse_typed(t, today, df), Some(d(y, m, dd)), "date '{t}'");
    for t in ["12/01/27", "12/1/27", "12/01/2027", "12-1-27", "12.1.27", "120127", "12012027", "20271201", "2027-12-01", "Dec 1 2027", "December 1, 2027", "1 December 2027", "Wednesday, December 1, 2027"] {
        is(t, 2027, 12, 1, false);
    }
    is("12/1", 2026, 12, 1, false);
    is("1201", 2026, 12, 1, false);
    is("dec 1st", 2026, 12, 1, false);
    is("today", 2026, 11, 22, false);
    is("Tomorrow", 2026, 11, 23, false);
    is("yesterday", 2026, 11, 21, false);
    is("1/12/27", 2027, 12, 1, true);
    is("11/30/26", 2026, 11, 30, false);
    for t in ["2/30/27", "13/1/27", "", "next week", "12/1/27/5"] {
        assert_eq!(dates::try_parse_typed(t, today, false), None, "date '{t}' isn't read");
    }
}

#[test]
fn practice_budget() {
    for day in [d(2026, 11, 25), d(2026, 1, 1), d(2026, 2, 28), d(2026, 12, 31), d(2027, 3, 15)] {
        schedule::set_today(Some(day));
        let b = practice::make(day);
        let chk = b.accounts.iter().find(|a| a.name == "Everyday checking").unwrap();
        assert!(b.is_practice && b.name == "Practice budget" && b.settings.setup_finished, "{day}: marked");
        assert_eq!((b.accounts.len(), b.recurring.len(), b.goals.len()), (4, 7, 3), "{day}");
        let total = ledger::total(&b, chk);
        assert_eq!(total, dec!(1420) + dec!(1150) - dec!(86.42) - dec!(12.99) - dec!(38) - dec!(24.50) - dec!(54.18) - dec!(150) - dec!(100), "{day}: checking adds up");
        assert_eq!(ledger::projected(&b, chk), total - dec!(30), "{day}: the gift dated later");
        assert!(b.recurring.iter().all(|r| schedule::due(r) >= day), "{day}: nothing overdue");
        assert!(b.transactions.iter().any(|t| t.interest_of.is_some() && t.amount == dec!(-25)), "{day}: interest");
        let att = ledger::attention(&b);
        assert!(att.iter().any(|i| i.urgency == 1), "{day}: something needs attention");
        assert!(!att.iter().any(|i| i.urgency == 0), "{day}: no overdraw warning");
        assert!(baskets::not_in_a_basket(&b, &baskets::this_month()) >= dec!(0), "{day}: baskets");
        let g = |n: &str| goals::saved(&b, b.goals.iter().find(|g| g.name == n).unwrap());
        assert_eq!((g("Emergency fund"), g("Vacation")), (dec!(650), dec!(100)), "{day}: goals part way");
        let round = storage::deserialize_budget(&storage::serialize(&b)).unwrap();
        assert!(round.is_practice && round.transactions.len() == b.transactions.len(), "{day}: round trip");
    }
    schedule::set_today(None);
}
