//! A statement as read from a file, and the reader that turns a PDF statement's lines into transactions.
//! It finds the column headings, reads each row that starts with a date, and works out signs and dates from
//! the statement itself, so most statements need no setup. A port of the C# Money Grove's StatementReader.

use std::sync::LazyLock;

use chrono::{Datelike, NaiveDate};
use regex::Regex;
use rust_decimal::Decimal;

use crate::{pdf_text::{PdfCell, PdfLine, ReadError}, s, schedule};

/// One transaction as a statement shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatementLine {
    pub date: NaiveDate,
    pub description: String,
    pub details: String,
    /// Signed: positive is money in.
    pub amount: Decimal,
    pub pending: bool,
    pub page: i32,
    pub is_fee: bool,
    /// The bank's own id for the transaction (OFX FITID), when the file has one.
    pub id: Option<String>,
    /// A category the file gives (QIF, or a CSV category column).
    pub category: Option<String>,
    /// QIF: the other account of a transfer, as written in the file ("[Savings]").
    pub transfer_account_name: Option<String>,
    /// The file says it hasn't cleared yet (QIF or Money Talks "C" left blank).
    pub not_cleared: bool,
}

impl StatementLine {
    /// Pending at the bank, or not cleared: either way it comes in without being marked cleared.
    pub fn unsettled(&self) -> bool {
        self.pending || self.not_cleared
    }
}

/// A statement as read: its lines, balances, and how it was read.
#[derive(Clone, Debug, PartialEq)]
pub struct Statement {
    pub lines: Vec<StatementLine>,
    pub start_balance: Option<Decimal>,
    pub end_balance: Option<Decimal>,
    /// Such as "October 2026".
    pub period: Option<String>,
    /// Amounts with no sign are money out.
    pub unsigned_is_out: bool,
    /// 03/04 is 3 April.
    pub day_first: bool,
    /// Whether the day and month order matters at all.
    pub has_numeric_dates: bool,
    pub has_unsigned: bool,
    pub has_signed: bool,
    /// "PDF statement", "OFX file", and so on, for what's said about it.
    pub file_kind: String,
}

impl Default for Statement {
    fn default() -> Self {
        Statement {
            lines: Vec::new(),
            start_balance: None,
            end_balance: None,
            period: None,
            unsigned_is_out: false,
            day_first: false,
            has_numeric_dates: false,
            has_unsigned: false,
            has_signed: false,
            file_kind: "statement".into(),
        }
    }
}

impl Statement {
    pub fn money_in(&self) -> Decimal {
        self.lines.iter().filter(|l| l.amount > Decimal::ZERO).map(|l| l.amount).sum()
    }

    pub fn money_out(&self) -> Decimal {
        -self.lines.iter().filter(|l| l.amount < Decimal::ZERO).map(|l| l.amount).sum::<Decimal>()
    }

    /// Start plus every line, less the end: zero when the statement adds up. None without both balances.
    pub fn difference(&self) -> Option<Decimal> {
        Some(self.start_balance? + self.lines.iter().map(|l| l.amount).sum::<Decimal>() - self.end_balance?)
    }

    pub fn adds_up(&self) -> bool {
        self.difference().is_some_and(|d| d.abs() < Decimal::new(5, 3))
    }
}

const MONTHS: &str = "jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|jun(?:e)?|jul(?:y)?|aug(?:ust)?|sep(?:t(?:ember)?)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?";
static NAMED_DATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i)^(?<m>{MONTHS})\.?\s+(?<d>\d{{1,2}})(?:st|nd|rd|th)?(?:,?\s+(?<y>\d{{4}}))?\b")).unwrap());
static DAY_MONTH_DATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?i)^(?<d>\d{{1,2}})\s+(?<m>{MONTHS})\.?(?:,?\s+(?<y>\d{{4}}))?\b")).unwrap());
static NUMERIC_DATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?<a>\d{1,2})[/\-.](?<b>\d{1,2})(?:[/\-.](?<y>\d{2,4}))?\b").unwrap());
static ISO_DATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?<y>\d{4})[-/.](?<m>\d{1,2})[-/.](?<d>\d{1,2})\b").unwrap());
static MONEY_TEXT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?<sign>[+\-−–])?\s*(?<open>\()?\s*(?<sign2>[+\-−–])?\s*\$?\s*(?<num>\d{1,3}(?:,\d{3})*(?:\.\d{2})|\d+\.\d{2})\s*(?<close>\))?\s*(?<suffix>CR|DR|-)?$").unwrap()
});
static PERIOD_TEXT: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"(?i)\b(?<m>{MONTHS})\.?\s+(?<y>\d{{4}})\b")).unwrap());

pub const MONTH_NAMES: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

pub fn month_number(m: &str) -> u32 {
    let k: String = m.chars().take(3).collect::<String>().to_lowercase();
    ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"].iter().position(|x| *x == k).map_or(0, |i| i as u32 + 1)
}

/// A money amount, or None, and its explicit sign: +1, -1, or 0 when there was none.
pub fn parse_money(text: &str) -> Option<(Decimal, i32)> {
    let c = MONEY_TEXT.captures(text.trim())?;
    let v: Decimal = c["num"].replace(',', "").parse().ok()?;
    let s = c.name("sign").or_else(|| c.name("sign2")).map_or("", |m| m.as_str());
    let mut sign = if s == "+" {
        1
    } else if !s.is_empty() {
        -1
    } else {
        0
    };
    if c.name("open").is_some() && c.name("close").is_some() {
        sign = -1;
    }
    match c.name("suffix").map(|m| m.as_str().to_uppercase()).as_deref() {
        Some("CR") => sign = 1,
        Some("DR") | Some("-") => sign = -1,
        _ => {}
    }
    Some((v, sign))
}

fn is_money(text: &str) -> bool {
    text.contains('.') && parse_money(text).is_some()
}

struct Column {
    name: &'static str,
    x: f64,
    end_x: f64,
}

#[derive(Default, Clone)]
struct Raw {
    date_text: String,
    a: u32,
    b: u32,
    year: i32,
    month: u32,
    day: u32,
    numeric: bool,
    description: String,
    details: String,
    amount_text: Option<String>,
    debit_text: Option<String>,
    credit_text: Option<String>,
    fee_text: Option<String>,
    other_money: Vec<String>,
    pending: bool,
    page: i32,
    y: f64,
}

fn read_err<T>(m: impl Into<String>) -> Result<T, ReadError> {
    Err(ReadError(m.into()))
}

/// Reads the statement. Leave the two choices None to have them worked out from the statement.
pub fn read(lines: &[PdfLine], unsigned_is_out: Option<bool>, day_first: Option<bool>) -> Result<Statement, ReadError> {
    let mut st = Statement::default();
    if lines.is_empty() {
        return read_err(s::PDF_NO_TEXT);
    }
    // The period, from the first "October 2026" style text.
    let (mut period_year, mut period_month) = (0, 0);
    for l in lines.iter().take(80) {
        if let Some(m) = PERIOD_TEXT.captures(&l.text()) {
            period_year = m["y"].parse().unwrap_or(0);
            period_month = month_number(&m["m"]);
            st.period = Some(format!("{} {}", MONTH_NAMES[period_month as usize - 1], period_year));
            break;
        }
    }

    find_balances(lines, &mut st);

    let mut raws: Vec<Raw> = Vec::new();
    let mut columns: Option<Vec<Column>> = None;
    let mut last: Option<usize> = None;
    for line in lines {
        if let Some(hdr) = header_of(line) {
            columns = Some(hdr);
            last = None;
            continue;
        }
        let first = &line.cells[0];
        let Some(mut r) = date_at_start(&first.text) else {
            // A second line of a description, right under it.
            if let (Some(li), Some(cols)) = (last, columns.as_ref())
                && line.page == raws[li].page
                && raws[li].y - line.y < 16.0
                && line.cells.iter().all(|c| !is_money(&c.text))
            {
                if let Some(desc) = cols.iter().find(|c| c.name == "description")
                    && line.cells.len() == 1
                    && (first.x - desc.x).abs() < 6.0
                {
                    let t = format!(" {}", first.text);
                    raws[li].description.push_str(&t);
                }
            } else {
                last = None;
            }
            continue;
        };
        r.page = line.page;
        r.y = line.y;
        let rest = cs_sub(&first.text, r.date_text.len()).trim().to_owned();
        let mut cells: Vec<PdfCell> = line.cells.iter().skip(1).cloned().collect();
        if !rest.is_empty() {
            cells.insert(0, PdfCell { text: rest, x: first.x + 1.0, end_x: first.end_x });
        }
        for c in &cells {
            if c.text.to_lowercase().contains("pending") {
                r.pending = true;
            }
            let col = columns.as_ref().and_then(|cols| column_for(cols, c));
            if is_money(&c.text) {
                match col {
                    Some("amount") if r.amount_text.is_none() => r.amount_text = Some(c.text.clone()),
                    Some("debit") if r.debit_text.is_none() => r.debit_text = Some(c.text.clone()),
                    Some("credit") if r.credit_text.is_none() => r.credit_text = Some(c.text.clone()),
                    Some("fee") if r.fee_text.is_none() => r.fee_text = Some(c.text.clone()),
                    Some("balance") => {}
                    _ => r.other_money.push(c.text.clone()),
                }
            } else if col == Some("details") {
                r.details = format!("{} {}", r.details, c.text).trim().to_owned();
            } else {
                r.description = format!("{} {}", r.description, c.text).trim().to_owned();
            }
        }
        // Without headings: the first amount is the transaction; a last one is the running balance.
        if r.amount_text.is_none() && r.debit_text.is_none() && r.credit_text.is_none() && !r.other_money.is_empty() {
            r.amount_text = Some(r.other_money[0].clone());
        }
        if r.amount_text.is_none() && r.debit_text.is_none() && r.credit_text.is_none() {
            last = None;
            continue;
        }
        raws.push(r);
        last = Some(raws.len() - 1);
    }
    if raws.is_empty() {
        return read_err(s::PDF_NO_TRANSACTIONS);
    }

    // Day and month order, for dates like 03/04.
    st.has_numeric_dates = raws.iter().any(|r| r.numeric);
    st.day_first = match day_first {
        Some(d) => d,
        None => raws.iter().any(|r| r.numeric && r.a > 12) && !raws.iter().any(|r| r.numeric && r.b > 12),
    };

    // Signs: amounts in one column with no sign are either all out or all in.
    st.has_signed = raws.iter().any(|r| r.amount_text.as_deref().is_some_and(|t| sign_of(t) != 0));
    st.has_unsigned = raws.iter().any(|r| r.amount_text.as_deref().is_some_and(|t| sign_of(t) == 0));
    st.unsigned_is_out = match unsigned_is_out {
        Some(u) => u,
        None => {
            // Try both and keep the one that makes the statement add up; failing that, a "+" on some
            // amounts means the others are money out, and a "-" means the others are money in.
            let as_out = build(&raws, &st, true, period_year, period_month)?;
            let as_in = build(&raws, &st, false, period_year, period_month)?;
            let adds = |l: &[StatementLine]| match (st.start_balance, st.end_balance) {
                (Some(a), Some(b)) => (a + l.iter().map(|x| x.amount).sum::<Decimal>() - b).abs() < Decimal::new(5, 3),
                _ => false,
            };
            let (out_adds, in_adds) = (adds(&as_out), adds(&as_in));
            if out_adds != in_adds {
                out_adds
            } else if raws.iter().any(|r| r.amount_text.as_deref().is_some_and(|t| sign_of(t) > 0)) {
                true
            } else {
                !raws.iter().any(|r| r.amount_text.as_deref().is_some_and(|t| sign_of(t) < 0))
            }
        }
    };
    st.lines = build(&raws, &st, st.unsigned_is_out, period_year, period_month)?;
    Ok(st)
}

/// The text after its first `n` bytes, as C#'s Substring does with a char count (dates are ASCII).
fn cs_sub(s: &str, n: usize) -> &str {
    s.get(n..).unwrap_or("")
}

fn sign_of(money: &str) -> i32 {
    parse_money(money).map_or(0, |(_, s)| s)
}

fn build(raws: &[Raw], st: &Statement, unsigned_is_out: bool, period_year: i32, period_month: u32) -> Result<Vec<StatementLine>, ReadError> {
    let mut list = Vec::new();
    for r in raws {
        let Some(date) = date_of(r, st.day_first, period_year, period_month) else {
            return read_err(s::pdf_bad_date(&r.date_text, r.page));
        };
        let mut amount = Decimal::ZERO;
        if let Some(t) = &r.amount_text {
            let (v, sign) = parse_money(t).unwrap();
            amount = if sign > 0 {
                v
            } else if sign < 0 {
                -v
            } else if unsigned_is_out {
                -v
            } else {
                v
            };
        } else {
            if let Some(t) = &r.debit_text {
                amount -= parse_money(t).unwrap().0;
            }
            if let Some(t) = &r.credit_text {
                amount += parse_money(t).unwrap().0;
            }
        }
        list.push(StatementLine {
            date,
            description: r.description.clone(),
            details: r.details.clone(),
            amount,
            pending: r.pending,
            page: r.page,
            ..Default::default()
        });
        if let Some(t) = &r.fee_text {
            let fee = parse_money(t).unwrap().0;
            if !fee.is_zero() {
                list.push(StatementLine {
                    date,
                    description: s::fee_for(&r.description),
                    details: r.details.clone(),
                    amount: -fee,
                    pending: r.pending,
                    page: r.page,
                    is_fee: true,
                    ..Default::default()
                });
            }
        }
    }
    Ok(list)
}

/// Reads a date written any of the usual ways. A date without a year takes the statement's year. The second
/// value says whether it was a date like 03/04, whose order matters.
pub fn try_parse_date(text: &str, day_first: bool, period_year: i32, period_month: u32) -> Option<(NaiveDate, bool)> {
    static SLASH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*/\s*").unwrap());
    let text = SLASH.replace_all(&text.trim().replace('\'', "/"), "/").into_owned();
    let r = date_at_start(&text)?;
    let ambiguous = r.numeric && r.a <= 12 && r.b <= 12 && r.a != r.b;
    date_of(&r, day_first, period_year, period_month).map(|d| (d, ambiguous))
}

/// For dates like 13/04: is the first number a day (it can't be a month)?
pub fn day_first_from<'a>(dates: impl IntoIterator<Item = &'a str>) -> Option<bool> {
    let (mut day_first, mut month_first) = (false, false);
    for t in dates {
        let Some(r) = date_at_start(&t.trim().replace('\'', "/")) else { continue };
        if !r.numeric {
            continue;
        }
        if r.a > 12 {
            day_first = true;
        }
        if r.b > 12 {
            month_first = true;
        }
    }
    if day_first && !month_first {
        Some(true)
    } else if month_first && !day_first {
        Some(false)
    } else {
        None
    }
}

fn num<T: std::str::FromStr + Default>(c: &regex::Captures, name: &str) -> T {
    c.name(name).and_then(|m| m.as_str().parse().ok()).unwrap_or_default()
}

fn date_at_start(text: &str) -> Option<Raw> {
    if let Some(m) = ISO_DATE.captures(text) {
        return Some(Raw { date_text: m[0].to_owned(), year: num(&m, "y"), month: num(&m, "m"), day: num(&m, "d"), ..Default::default() });
    }
    for re in [&*NAMED_DATE, &*DAY_MONTH_DATE] {
        if let Some(m) = re.captures(text) {
            return Some(Raw { date_text: m[0].to_owned(), month: month_number(&m["m"]), day: num(&m, "d"), year: num(&m, "y"), ..Default::default() });
        }
    }
    if let Some(m) = NUMERIC_DATE.captures(text) {
        let (a, b): (u32, u32) = (num(&m, "a"), num(&m, "b"));
        if a < 1 || b < 1 || (a > 12 && b > 12) || a > 31 || b > 31 {
            return None;
        }
        let mut y: i32 = 0;
        if m.name("y").is_some() {
            y = num(&m, "y");
            if y < 100 {
                y += 2000;
            }
        }
        return Some(Raw { date_text: m[0].to_owned(), numeric: true, a, b, year: y, ..Default::default() });
    }
    None
}

fn date_of(r: &Raw, day_first: bool, period_year: i32, period_month: u32) -> Option<NaiveDate> {
    let (mut month, mut day) = (r.month, r.day);
    if r.numeric {
        month = if day_first { r.b } else { r.a };
        day = if day_first { r.a } else { r.b };
    }
    let mut year = r.year;
    if year == 0 {
        year = if period_year > 0 { period_year } else { schedule::today().year() };
        // A December line on a January statement belongs to the year before.
        if period_month > 0 && month as i32 - period_month as i32 > 6 {
            year -= 1;
        } else if period_month > 0 && period_month as i32 - month as i32 > 6 {
            year += 1;
        }
    }
    if !(1..=12).contains(&month) {
        return None;
    }
    NaiveDate::from_ymd_opt(year, month, day)
}

fn header_of(line: &PdfLine) -> Option<Vec<Column>> {
    let mut cols = Vec::new();
    let (mut has_date, mut has_money) = (false, false);
    for c in &line.cells {
        let t = c.text.trim().to_lowercase();
        let t = t.trim_end_matches(':');
        let name = if matches!(t, "date" | "posted" | "post date" | "transaction date" | "posting date" | "trans date") {
            has_date = true;
            Some("date")
        } else if matches!(t, "description" | "transaction" | "transaction description" | "payee" | "merchant" | "details of transaction") {
            Some("description")
        } else if matches!(t, "details" | "type" | "memo") {
            Some("details")
        } else if matches!(t, "amount" | "amount ($)" | "transaction amount") {
            has_money = true;
            Some("amount")
        } else if t.starts_with("withdrawal") || t.starts_with("debit") || matches!(t, "money out" | "payments" | "charges") {
            has_money = true;
            Some("debit")
        } else if t.starts_with("deposit") || t.starts_with("credit") || matches!(t, "money in" | "additions") {
            has_money = true;
            Some("credit")
        } else if matches!(t, "fee" | "fees") {
            Some("fee")
        } else if matches!(t, "balance" | "running balance" | "daily balance") {
            Some("balance")
        } else {
            None
        };
        if let Some(name) = name {
            cols.push(Column { name, x: c.x, end_x: c.end_x });
        }
    }
    (has_date && has_money).then_some(cols)
}

/// The first of the closest, as LINQ's OrderBy(...).First() picks it.
fn closest<'a>(cols: impl Iterator<Item = &'a Column>, key: impl Fn(&Column) -> f64) -> Option<&'a Column> {
    let mut best: Option<(&Column, f64)> = None;
    for c in cols {
        let k = key(c);
        if best.is_none_or(|(_, bk)| k < bk) {
            best = Some((c, k));
        }
    }
    best.map(|(c, _)| c)
}

fn column_for(cols: &[Column], c: &PdfCell) -> Option<&'static str> {
    if is_money(&c.text) {
        // Amounts line up on the right edge of their heading (or at least overlap it).
        let money = cols.iter().filter(|k| matches!(k.name, "amount" | "debit" | "credit" | "fee" | "balance"));
        return closest(money, |k| (k.end_x - c.end_x).abs().min((k.x - c.x).abs())).map(|k| k.name);
    }
    let text: Vec<&Column> = cols.iter().filter(|k| k.name == "description" || k.name == "details").collect();
    if text.is_empty() {
        return Some("description");
    }
    closest(text.into_iter(), |k| (k.x - c.x).abs()).map(|k| k.name)
}

static START_LABEL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(beginning|opening|previous|starting|start) balance|^balance forward|^previous statement balance").unwrap());
static END_LABEL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(ending|closing|new|current|end) balance|^balance at end").unwrap());
static BALANCE_ON: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^balance (on|as of)\b").unwrap());
static BALANCE_WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)balance[^$\d]*").unwrap());
static AMOUNT_IN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[+\-−]?\s*\(?\$?\s*\d{1,3}(?:,\d{3})*\.\d{2}\)?").unwrap());

fn find_balances(lines: &[PdfLine], st: &mut Statement) {
    let mut i = 0;
    while i < lines.len() && (st.start_balance.is_none() || st.end_balance.is_none()) {
        let line = &lines[i];
        let is_label = |c: &PdfCell| START_LABEL.is_match(&c.text) || END_LABEL.is_match(&c.text) || BALANCE_ON.is_match(&c.text);
        let labels: Vec<usize> = (0..line.cells.len()).filter(|&k| is_label(&line.cells[k])).collect();
        if labels.is_empty() {
            i += 1;
            continue;
        }
        // "Balance on Oct 1 ... Balance on Oct 31": the first is the start and the last the end.
        let on_labels: Vec<usize> = labels.iter().copied().filter(|&k| BALANCE_ON.is_match(&line.cells[k].text)).collect();
        for &li in &labels {
            let label = &line.cells[li];
            let on = BALANCE_ON.is_match(&label.text);
            let is_start = START_LABEL.is_match(&label.text) || (on && on_labels.len() >= 2 && on_labels.first() == Some(&li));
            let is_end = END_LABEL.is_match(&label.text) || (on && on_labels.len() >= 2 && on_labels.last() == Some(&li));
            if !is_start && !is_end {
                continue;
            }
            // The amount: in the same cell, later on the same line, or in the next line under the label.
            let after_word = match BALANCE_WORD.find(&label.text) {
                Some(m) => &label.text[m.end().min(label.text.len())..],
                // No match: .NET's Match gives index 0 and length 0, so the whole text.
                None => label.text.as_str(),
            };
            let mut v = amount_in(after_word);
            if v.is_none() {
                let after = line.cells[li + 1..].iter().find(|c| {
                    is_money(&c.text) && !labels.iter().any(|&l| l != li && line.cells[l].x < c.x && line.cells[l].x > label.x)
                });
                if let Some(a) = after
                    && labels.len() == 1
                {
                    v = signed(&a.text);
                }
            }
            if v.is_none() && i + 1 < lines.len() && lines[i + 1].page == line.page {
                let center = (label.x + label.end_x) / 2.0;
                let mut best: Option<(&PdfCell, f64)> = None;
                for c in lines[i + 1].cells.iter().filter(|c| is_money(&c.text)) {
                    let d = ((c.x + c.end_x) / 2.0 - center).abs();
                    if best.is_none_or(|(_, bd)| d < bd) {
                        best = Some((c, d));
                    }
                }
                if let Some((under, d)) = best
                    && d < 80.0
                {
                    v = signed(&under.text);
                }
            }
            let Some(v) = v else { continue };
            if is_start && st.start_balance.is_none() {
                st.start_balance = Some(v);
            } else if is_end && st.end_balance.is_none() {
                st.end_balance = Some(v);
            }
        }
        i += 1;
    }
}

fn amount_in(text: &str) -> Option<Decimal> {
    AMOUNT_IN.find(text).and_then(|m| signed(m.as_str()))
}

fn signed(money: &str) -> Option<Decimal> {
    let (v, sign) = parse_money(money)?;
    Some(if sign < 0 { -v } else { v })
}
