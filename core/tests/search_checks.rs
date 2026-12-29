//! The C# Money Grove's SearchTests (finding transactions), ported.

use chrono::NaiveDate;
use moneygrove_core::{
    model::{account_types, Account, Budget},
    schedule,
    search::{self, BadDate, Query},
    txn_editor::{self, TxnDraft, KIND_IN, KIND_OUT},
};
use rust_decimal_macros::dec;

fn d(y: i32, m: u32, dd: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, dd).unwrap()
}

#[test]
fn finding_transactions() {
    schedule::set_today(Some(d(2026, 11, 23)));
    let mut b = Budget::default();
    b.fix_up();
    let chk = Account { name: "Checking".into(), starting_balance: dec!(1000), starting_date: "2026-10-01".into(), ..Account::default() };
    let visa = Account { name: "Visa".into(), kind: account_types::CREDIT_CARD.into(), starting_balance: dec!(-1000), credit_limit: dec!(3000), starting_date: "2026-10-01".into(), ..Account::default() };
    let (c, v) = (chk.id.clone(), visa.id.clone());
    b.accounts.push(chk);
    b.accounts.push(visa);
    let add = |b: &mut Budget, a: &str, kind: &str, payee: &str, amt, date, cat: &str| {
        txn_editor::apply(b, a, &TxnDraft { kind: kind.into(), payee: payee.into(), amount: amt, date, category: cat.into(), ..TxnDraft::default() }, None, true);
    };
    add(&mut b, &c, KIND_OUT, "Walmart", dec!(42.17), d(2026, 11, 3), "Groceries");
    add(&mut b, &c, KIND_OUT, "Electric company", dec!(88), d(2026, 11, 10), "Utilities");
    add(&mut b, &c, KIND_IN, "Paycheck", dec!(42.17), d(2026, 11, 15), "Income");
    add(&mut b, &v, KIND_OUT, "walmart.com", dec!(15), d(2026, 11, 10), "Household");
    let q = |text: &str| Query { text: text.into(), ..Query::default() };

    let r = search::find(&b, &q("walmart"));
    assert!(r.len() == 2 && r[0].payee == "walmart.com", "by name, any case, every account, newest first");
    let r = search::find(&b, &q("groc"));
    assert!(r.len() == 1 && r[0].payee == "Walmart", "a category matches as well as a payee");
    let r = search::find(&b, &Query { account_id: Some(v.clone()), ..q("walmart") });
    assert!(r.len() == 1 && r[0].account_id.as_deref() == Some(v.as_str()), "just one account");

    let (lo, hi) = search::try_amounts("$42.17").unwrap();
    assert_eq!((lo, hi), (Some(dec!(42.17)), Some(dec!(42.17))), "one amount reads as exactly that");
    assert_eq!(search::find(&b, &Query { min: lo, max: hi, ..Query::default() }).len(), 2, "an amount finds money in and money out alike");
    assert_eq!(search::try_amounts("10 to 50"), Some((Some(dec!(10)), Some(dec!(50)))), "a range with 'to'");
    assert_eq!(search::try_amounts("50-10"), Some((Some(dec!(10)), Some(dec!(50)))), "a range with a dash, either way round");
    assert_eq!(search::try_amounts("-15"), Some((Some(dec!(15)), Some(dec!(15)))), "a minus sign alone isn't a range");
    assert_eq!(search::try_amounts(""), Some((None, None)), "empty amount means any amount");
    assert_eq!(search::try_amounts("lots"), None, "words aren't an amount");
    assert_eq!(search::find(&b, &Query { min: Some(dec!(10)), max: Some(dec!(50)), ..Query::default() }).len(), 3, "a range of amounts");

    let today = d(2026, 11, 23);
    let (f, t) = search::try_dates("11/10/2026", "", today, false).unwrap();
    assert_eq!((f, t), (Some(d(2026, 11, 10)), Some(d(2026, 11, 10))), "a date alone is that one day");
    assert_eq!(search::find(&b, &Query { from: f, to: t, ..Query::default() }).len(), 2, "by date");
    assert_eq!(search::try_dates("11/15/2026", "11/1/2026", today, false), Ok((Some(d(2026, 11, 1)), Some(d(2026, 11, 15)))), "a date range, either way round");
    assert_eq!(search::try_dates("", "11/5/2026", today, false), Ok((None, Some(d(2026, 11, 5)))), "through date alone: everything up to then");
    assert_eq!(search::try_dates("soon", "", today, false), Err(BadDate::Date), "a date that can't be read is named");
    let r = search::find(&b, &Query { from: Some(d(2026, 11, 1)), to: Some(d(2026, 11, 5)), ..q("walmart") });
    assert!(r.len() == 1 && r[0].payee == "Walmart", "name and date together must both match");
    assert!(search::find(&b, &Query::default()).is_empty(), "nothing asked, nothing found");
}
