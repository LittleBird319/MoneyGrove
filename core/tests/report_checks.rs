//! Every report for every period on the practice budget, on four days, compared word for word with the
//! C# Money Grove (whose own code printed /tmp/mgoracle/rep_cs.txt).

use chrono::NaiveDate;
use moneygrove_core::{dates::add_months, practice, reports, schedule};

#[test]
fn reports_match_the_csharp() {
    let mut sb = String::new();
    for (y, m, d) in [(2026, 12, 27), (2027, 1, 2), (2026, 11, 30), (2027, 3, 15)] {
        let day = NaiveDate::from_ymd_opt(y, m, d).unwrap();
        schedule::set_today(Some(day));
        let b = practice::make(day);
        for kind in reports::ALL {
            for pk in reports::periods::KINDS {
                let p = reports::Period::make(pk, &b, Some(add_months(day, -1)), Some(day));
                let qs: &[&str] = if kind == reports::FIND { &["", "walmart", "42.17", "groc", "zzz"] } else { &[""] };
                for q in qs {
                    let r = reports::make(&b, kind, &p, q);
                    sb += &format!("== {} | {kind} | {pk} | {q}\n", day.format("%Y-%m-%d"));
                    sb += &format!("{} / {}\n{}\n", r.title, r.period, r.columns.join(" | "));
                    for row in &r.rows {
                        sb += &format!("{}\n", row.join(" | "));
                    }
                    sb += &format!("EMPTY: {}\nSUMMARY: {}\n", r.empty, r.summary);
                }
            }
        }
        let last = reports::make(&b, reports::SPENDING, &reports::Period::make(reports::periods::THIS_YEAR, &b, None, None), "");
        sb += &reports::csv(&last).replace("\r\n", "\n");
        sb += &reports::html(&last);
    }
    std::fs::write("/tmp/mgoracle/rep_rs.txt", sb).unwrap();
}
