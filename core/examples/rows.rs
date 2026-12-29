use moneygrove_core::{practice, schedule, storage::AppSettings, views};
fn main() {
    let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    schedule::set_today(Some(day));
    let b = practice::make(day);
    let app = AppSettings::default();
    let h = views::home(Some(&b), &app);
    for (g, r) in &h.rows { println!("[{}] {}", h.groups[*g], r.cells[0]); }
    let chk = &b.accounts[0];
    println!("--- {}", views::register_headings(&app).iter().map(|h| h.0.clone()).collect::<Vec<_>>().join(" | "));
    for r in views::register(&b, chk, &app) { println!("{}", r.cells.join(" | ")); }
    println!("--- bills");
    for r in views::bills(&b) { println!("{}", r.cells.join(" | ")); }
    println!("--- baskets");
    for r in views::baskets_rows(&b, &moneygrove_core::baskets::this_month()).1 { println!("{}", r.cells.join(" | ")); }
    println!("--- goals");
    for r in views::goals_rows(&b) { println!("{}", r.cells.join(" | ")); }
}
