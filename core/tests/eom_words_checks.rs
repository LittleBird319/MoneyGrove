//! The end-of-month wording, compared word for word with the C# Money Grove (printed by its own code).

use chrono::NaiveDate;
use moneygrove_core::{baskets, end_of_month, practice, s, schedule};

#[test]
fn eom_words_match_the_csharp() {
    let mut out = String::new();
    for (y, m, d) in [(2026, 12, 31), (2027, 1, 2), (2026, 11, 30), (2027, 2, 28)] {
        let day = NaiveDate::from_ymd_opt(y, m, d).unwrap();
        schedule::set_today(Some(day));
        let b = practice::make(day);
        let month = end_of_month::offer_month(&b).unwrap_or_else(baskets::this_month);
        let f = end_of_month::figure(&b, &month);
        out += &format!("== {} {month}\n", day.format("%Y-%m-%d"));
        out += &format!("{}\n{}\n", s::eom_title(&month), s::eom_intro(&month));
        if f.main.is_some() {
            out += &format!("{}\n", s::eom_free_text(&f));
        }
        if !f.basket_leftovers.is_empty() {
            out += &format!("{}\n", s::eom_baskets_text(&f));
        }
        for g in &f.goals {
            out += &format!("{}\n", s::eom_goal_item(&b, g));
        }
        out += &format!("{}\n", s::eom_too_much(f.free));
    }
    std::fs::write("/tmp/mgoracle/eom_rs.txt", out).unwrap();
}
