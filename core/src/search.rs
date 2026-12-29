//! Finding transactions by name, date, amount and account, as in the C# Money Grove's TransactionSearch.

use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::{dates, model::{Budget, Txn}, money};

#[derive(Debug, Clone, Default)]
pub struct Query {
    /// Found in the payee, memo or category.
    pub text: String,
    /// Inclusive; either may be missing.
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    /// The size of the amount, money in or out alike; inclusive.
    pub min: Option<Decimal>,
    pub max: Option<Decimal>,
    /// None: every account, closed ones too.
    pub account_id: Option<String>,
}

impl Query {
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty() && self.from.is_none() && self.to.is_none() && self.min.is_none() && self.max.is_none()
    }
}

fn has(s: &str, q: &str) -> bool {
    !s.is_empty() && s.to_lowercase().contains(q)
}

/// Transactions matching everything asked for, newest first.
pub fn find<'a>(b: &'a Budget, q: &Query) -> Vec<&'a Txn> {
    if q.is_empty() {
        return Vec::new();
    }
    let text = q.text.trim().to_lowercase();
    let mut found: Vec<&Txn> = b
        .transactions
        .iter()
        .filter(|t| {
            if q.account_id.is_some() && t.account_id != q.account_id {
                return false;
            }
            if !text.is_empty() && !(has(&t.payee, &text) || has(&t.memo, &text) || has(&t.category, &text)) {
                return false;
            }
            let when = t.when();
            if q.from.is_some_and(|f| when < f) || q.to.is_some_and(|d| when > d) {
                return false;
            }
            let size = t.amount.abs();
            !(q.min.is_some_and(|m| size < m) || q.max.is_some_and(|m| size > m))
        })
        .collect();
    found.sort_by(|x, y| y.date.cmp(&x.date).then_with(|| y.created_at.cmp(&x.created_at)));
    found
}

/// Reads the amount box: one amount (12.50 finds exactly that), or a range written "10 to 20" or "10-20".
/// Empty is fine (any amount): Some((None, None)). None when it can't be read.
pub fn try_amounts(typed: &str) -> Option<(Option<Decimal>, Option<Decimal>)> {
    let s = typed.trim();
    if s.is_empty() {
        return Some((None, None));
    }
    let lower = s.to_lowercase();
    let parts = if let Some(i) = lower.find(" to ").filter(|i| *i > 0) {
        Some((&s[..i], &s[i + 4..]))
    } else {
        // A dash between two numbers is a range; a dash at the start is just a minus sign, which doesn't matter here.
        s.char_indices().skip(1).find(|(_, c)| *c == '-').map(|(i, _)| (&s[..i], &s[i + 1..]))
    };
    match parts {
        None => {
            let a = money::try_parse(s)?.abs();
            Some((Some(a), Some(a)))
        }
        Some((x, y)) => {
            let (a, c) = (money::try_parse(x)?.abs(), money::try_parse(y)?.abs());
            Some((Some(a.min(c)), Some(a.max(c))))
        }
    }
}

/// Which date box couldn't be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadDate {
    Date,
    Through,
}

/// Reads the two date boxes. A date alone in the first box means that one day; only the second box means up
/// to that day. Empty boxes are fine.
pub fn try_dates(date: &str, through: &str, today: NaiveDate, day_first: bool) -> Result<(Option<NaiveDate>, Option<NaiveDate>), BadDate> {
    let (mut from, mut to) = (None, None);
    if !date.trim().is_empty() {
        let d = dates::try_parse_typed(date, today, day_first).ok_or(BadDate::Date)?;
        from = Some(d);
        to = Some(d);
    }
    if !through.trim().is_empty() {
        let d = dates::try_parse_typed(through, today, day_first).ok_or(BadDate::Through)?;
        to = Some(d);
        if from.is_some_and(|f| f > d) {
            std::mem::swap(&mut from, &mut to);
        }
    }
    Ok((from, to))
}
