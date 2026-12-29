//! Date arithmetic the way .NET's DateTime does it.

use chrono::{Datelike, Days, Months, NaiveDate};

pub fn days_in_month(year: i32, month: u32) -> u32 {
    last_of_month(year, month).day()
}

pub fn last_of_month(year: i32, month: u32) -> NaiveDate {
    let first_next = if month == 12 { NaiveDate::from_ymd_opt(year + 1, 1, 1) } else { NaiveDate::from_ymd_opt(year, month + 1, 1) };
    first_next.expect("valid").pred_opt().expect("valid")
}

pub fn add_days(d: NaiveDate, n: i64) -> NaiveDate {
    if n >= 0 { d + Days::new(n as u64) } else { d - Days::new((-n) as u64) }
}

/// DateTime.AddMonths: the same day, or the month's last day when it's shorter.
pub fn add_months(d: NaiveDate, n: i32) -> NaiveDate {
    if n >= 0 { d + Months::new(n as u32) } else { d - Months::new((-n) as u32) }
}

pub fn first_of_month(d: NaiveDate) -> NaiveDate {
    d.with_day(1).expect("valid")
}

/// "yyyy-MM".
pub fn month_text(d: NaiveDate) -> String {
    d.format("%Y-%m").to_string()
}

/// The first day of a "yyyy-MM" month.
pub fn parse_month(m: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(&format!("{m}-01"), "%Y-%m-%d").ok()
}

pub fn days_between(from: NaiveDate, to: NaiveDate) -> i64 {
    (to - from).num_days()
}

const MONTH_NAMES: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
const DAY_NAMES: [&str; 7] = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];

/// Reads a typed date: 12/1/27, 12/01/2027, 12-1-27, 12.1.27, 12/1 (this year), 120127, 12012027, 2027-12-01,
/// Dec 1 2027, December 1, 1 December 2027, Wednesday, December 1, 2027, today, tomorrow, yesterday. Two-digit
/// years are in the 2000s. day_first reads 1/12/27 as 1 December.
pub fn try_parse_typed(text: &str, today: NaiveDate, day_first: bool) -> Option<NaiveDate> {
    let s = text.trim().to_lowercase();
    if s.is_empty() {
        return None;
    }
    match s.as_str() {
        "today" | "now" => return Some(today),
        "tomorrow" => return Some(add_days(today, 1)),
        "yesterday" => return Some(add_days(today, -1)),
        _ => {}
    }
    let mut tokens: Vec<String> = Vec::new();
    let mut cur = String::new();
    for c in s.chars() {
        let (digit, letter) = (c.is_ascii_digit(), c.is_alphabetic());
        if !digit && !letter {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            continue;
        }
        if let Some(last) = cur.chars().last()
            && last.is_ascii_digit() != digit
        {
            tokens.push(std::mem::take(&mut cur));
        }
        cur.push(c);
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens.retain(|t| !matches!(t.as_str(), "st" | "nd" | "rd" | "th" | "of"));
    let (mut year, mut month, mut day): (i32, i32, i32) = (-1, -1, -1);
    let words: Vec<&String> = tokens.iter().filter(|t| t.chars().next().is_some_and(char::is_alphabetic)).collect();
    let numbers: Vec<&String> = tokens.iter().filter(|t| t.chars().next().is_some_and(|c| c.is_ascii_digit())).collect();
    let num = |n: &str| n.parse::<i32>().ok();
    if !words.is_empty() {
        for w in &words {
            if w.chars().count() >= 3 && DAY_NAMES.iter().any(|dn| dn.starts_with(w.as_str())) {
                continue;
            }
            let m = MONTH_NAMES.iter().position(|mn| w.chars().count() >= 3 && mn.starts_with(w.as_str()))?;
            if month >= 0 {
                return None;
            }
            month = m as i32 + 1;
        }
        if month < 0 {
            return None;
        }
        for n in &numbers {
            let v = num(n)?;
            if n.len() <= 2 && day < 0 {
                day = v;
            } else if year < 0 {
                year = if n.len() <= 2 { 2000 + v } else { v };
            } else {
                return None;
            }
        }
        if day < 0 {
            return None;
        }
    } else if numbers.len() == 1 {
        let n = numbers[0].as_str();
        if n.len() == 8 && (n.starts_with("20") || n.starts_with("21")) && num(&n[4..6])? <= 12 {
            year = num(&n[..4])?;
            month = num(&n[4..6])?;
            day = num(&n[6..8])?;
        } else if matches!(n.len(), 4 | 6 | 8) {
            let (a, b) = (num(&n[..2])?, num(&n[2..4])?);
            if day_first {
                day = a;
                month = b;
            } else {
                month = a;
                day = b;
            }
            if n.len() == 6 {
                year = 2000 + num(&n[4..6])?;
            } else if n.len() == 8 {
                year = num(&n[4..8])?;
            }
        } else {
            return None;
        }
    } else if numbers.len() == 2 || numbers.len() == 3 {
        let mut v = Vec::new();
        for n in &numbers {
            if n.len() > 4 {
                return None;
            }
            v.push(num(n)?);
        }
        if numbers[0].len() == 4 {
            if v.len() != 3 {
                return None;
            }
            year = v[0];
            month = v[1];
            day = v[2];
        } else {
            if day_first {
                day = v[0];
                month = v[1];
            } else {
                month = v[0];
                day = v[1];
            }
            if v.len() == 3 {
                year = if numbers[2].len() <= 2 { 2000 + v[2] } else { v[2] };
            }
        }
    } else {
        return None;
    }
    if year < 0 {
        year = today.year();
    }
    if !(1900..=2200).contains(&year) || !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month as u32) as i32 {
        return None;
    }
    NaiveDate::from_ymd_opt(year, month as u32, day as u32)
}

/// Whether this computer writes the day before the month (as in 1/12/2027 for 1 December).
pub fn day_first() -> bool {
    let p = crate::region::get().short_date.to_lowercase();
    match (p.find('d'), p.find('m')) {
        (Some(d), Some(m)) => d < m,
        _ => false,
    }
}

/// The date written out in full for a date box: "Thursday, December 24, 2026".
pub fn show_long(d: NaiveDate) -> String {
    format!("{}, {}", crate::money::day_name(d), crate::money::say_date(d))
}
