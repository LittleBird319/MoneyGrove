//! Writing and reading amounts. Formats follow the Windows regional settings. Negative amounts are written
//! "-$12.40" on screen and "minus $12.40" in speech, never in accounting brackets, so screen readers say them
//! clearly.

use chrono::{Datelike, NaiveDate};
use rust_decimal::{Decimal, RoundingStrategy};

use crate::{model::Account, region, s};

fn group_digits(int_part: &str, sep: &str) -> String {
    let bytes: Vec<char> = int_part.chars().collect();
    let mut out = String::new();
    for (i, c) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push_str(sep);
        }
        out.push(*c);
    }
    out
}

/// The number part, like 1,234.50.
pub fn number(amount: Decimal) -> String {
    let r = region::get();
    let v = amount.abs().round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
    let text = format!("{v:.2}");
    let (int_part, frac) = text.split_once('.').unwrap_or((&text, "00"));
    format!("{}{}{}", group_digits(int_part, &r.group), r.decimal, frac)
}

/// Plain positive amount with the currency symbol, e.g. $12.40.
pub fn plain(amount: Decimal) -> String {
    format!("{}{}", region::get().currency, number(amount))
}

/// For the screen: -$12.40 or $12.40.
pub fn show(amount: Decimal) -> String {
    format!("{}{}", if amount < Decimal::ZERO { "-" } else { "" }, plain(amount))
}

/// For speech: "minus $12.40" or "$12.40".
pub fn say(amount: Decimal) -> String {
    if amount < Decimal::ZERO { format!("{} {}", s::MINUS, plain(amount)) } else { plain(amount) }
}

/// A balance described for its account type. Credit cards say "owed".
pub fn balance(a: Option<&Account>, balance: Decimal, speech: bool) -> String {
    if let Some(a) = a
        && a.is_credit()
    {
        if balance < Decimal::ZERO {
            return s::owed(&plain(balance));
        }
        if balance > Decimal::ZERO {
            return s::credit_on_card(&plain(balance));
        }
        return s::owed(&plain(Decimal::ZERO));
    }
    if speech { say(balance) } else { show(balance) }
}

/// Reads what the user typed. Accepts 12, 12.4, $12.40, 1,234.50. Signs are ignored; the kind decides direction.
pub fn try_parse(text: &str) -> Option<Decimal> {
    let r = region::get();
    let t: String = text
        .replace(&r.currency, "")
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',' || r.decimal.contains(*c) || r.group.contains(*c))
        .collect();
    if t.is_empty() {
        return None;
    }
    let parse = |s: &str, dec: &str, grp: &str| -> Option<Decimal> {
        // Group separators may only come before the decimal point.
        let (int_part, frac) = match s.split_once(dec) {
            Some((i, f)) => (i, Some(f)),
            None => (s, None),
        };
        if let Some(f) = frac
            && (f.contains(dec) || f.contains(grp))
        {
            return None;
        }
        let digits: String = int_part.replace(grp, "");
        if !digits.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let joined = match frac {
            Some(f) if !f.is_empty() => format!("{}.{f}", if digits.is_empty() { "0" } else { &digits }),
            _ if digits.is_empty() => return None,
            _ => digits,
        };
        joined.parse::<Decimal>().ok()
    };
    let d = parse(&t, &r.decimal, &r.group).or_else(|| parse(&t, ".", ","))?;
    Some(d.abs().round_dp_with_strategy(2, RoundingStrategy::MidpointNearestEven))
}

/// Amount as it should be put back in a text box for editing.
pub fn for_editing(amount: Decimal) -> String {
    let v = amount.abs().round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
    format!("{v:.2}").replace('.', &region::get().decimal)
}

pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
pub const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

pub fn month_name(m: u32) -> &'static str {
    MONTHS[(m as usize).clamp(1, 12) - 1]
}

pub fn day_name(d: NaiveDate) -> &'static str {
    DAYS[d.weekday().num_days_from_monday() as usize]
}

/// The short date, as the region writes it (12/24/2026 in the United States).
pub fn show_date(d: NaiveDate) -> String {
    let p = region::get().short_date;
    let mut out = String::new();
    let chars: Vec<char> = p.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let mut n = 1;
        while i + n < chars.len() && chars[i + n] == c {
            n += 1;
        }
        match c {
            'y' => out.push_str(&if n <= 2 { format!("{:02}", d.year() % 100) } else { format!("{}", d.year()) }),
            'M' => out.push_str(&match n {
                1 => d.month().to_string(),
                2 => format!("{:02}", d.month()),
                3 => month_name(d.month())[..3].to_owned(),
                _ => month_name(d.month()).to_owned(),
            }),
            'd' => out.push_str(&match n {
                1 => d.day().to_string(),
                2 => format!("{:02}", d.day()),
                3 => day_name(d)[..3].to_owned(),
                _ => day_name(d).to_owned(),
            }),
            '\'' => {}
            other => out.extend(std::iter::repeat_n(other, n)),
        }
        i += n;
    }
    out
}

/// For speech: "December 24, 2026".
pub fn say_date(d: NaiveDate) -> String {
    format!("{} {}, {}", month_name(d.month()), d.day(), d.year())
}
