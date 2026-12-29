//! Deleting a category for good, and how it reads in the categories list.

use chrono::NaiveDate;
use moneygrove_core::{baskets, practice, s, schedule};

#[test]
fn delete_category() {
    let day = NaiveDate::from_ymd_opt(2026, 11, 25).unwrap();
    schedule::set_today(Some(day));
    let mut b = practice::make(day);
    // Pick a category that transactions use.
    let used = b.transactions.iter().map(|t| t.category.clone()).find(|c| !c.is_empty() && !c.contains(':')).expect("a used category");
    let (txns, _) = baskets::uses(&b, &used);
    assert!(txns > 0);
    baskets::delete(&mut b, &used);
    assert_eq!(baskets::uses(&b, &used), (0, 0), "nothing uses it now");
    assert!(b.categories.iter().all(|c| !c.name.eq_ignore_ascii_case(&used)), "it's gone");
    assert!(b.basket_amounts.iter().all(|a| !a.category.as_deref().is_some_and(|c| c.eq_ignore_ascii_case(&used))));
    let blank = b.transactions.iter().filter(|t| t.category.is_empty()).count();
    assert!(blank >= txns, "its transactions have no category");
    // A parent takes its subcategories along, but a similar name isn't touched.
    let mut b = practice::make(day);
    b.categories.push(moneygrove_core::model::Category { name: "Pets".into(), ..Default::default() });
    b.categories.push(moneygrove_core::model::Category { name: "Pets: Food".into(), ..Default::default() });
    b.categories.push(moneygrove_core::model::Category { name: "Petsmart".into(), ..Default::default() });
    baskets::delete(&mut b, "pets");
    let names: Vec<&str> = b.categories.iter().map(|c| c.name.as_str()).collect();
    assert!(!names.contains(&"Pets") && !names.contains(&"Pets: Food") && names.contains(&"Petsmart"), "{names:?}");
}

#[test]
fn income_read_once() {
    let c = moneygrove_core::model::Category { name: "Income".into(), income: true, ..Default::default() };
    assert_eq!(s::category_list_text(&c), "Income");
    let c = moneygrove_core::model::Category { name: "Paycheck".into(), income: true, ..Default::default() };
    assert_eq!(s::category_list_text(&c), "Paycheck (income)");
    assert_eq!(s::delete_category_used("Fun", 1, 0), "Fun is used by 1 transaction. Where should it go? Its basket money goes back to not being in a basket. Control Z in the main window brings it all back.");
}
