//! Reads the simpler statement files: OFX and QFX, QIF, Money Talks, and CSV. Each gives the same Statement
//! as a PDF. A port of the C# Money Grove's StatementFiles.

use std::sync::LazyLock;

use chrono::{Datelike, NaiveDate};
use regex::Regex;
use rust_decimal::Decimal;

use crate::{
    model::Account,
    pdf_text::ReadError,
    s, schedule,
    statement::{self, MONTH_NAMES, Statement, StatementLine},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileType {
    Pdf,
    Csv,
    Ofx,
    Qif,
    Mtf,
}

fn err<T>(m: impl Into<String>) -> Result<T, ReadError> {
    Err(ReadError(m.into()))
}

/// What kind of file this is, from its contents first and its name second.
pub fn detect(path: &str, data: &[u8]) -> FileType {
    // As .NET's ASCII decoding: anything past 127 becomes a question mark.
    let head: String = data[..data.len().min(2048)].iter().map(|&b| if b < 128 { b as char } else { '?' }).collect();
    let upper = head.to_ascii_uppercase();
    if head.contains("%PDF") {
        return FileType::Pdf;
    }
    if upper.contains("OFXHEADER") || upper.contains("<OFX>") || upper.contains("<?OFX") {
        return FileType::Ofx;
    }
    let trimmed = head.trim_start_matches(['\u{feff}', ' ', '\r', '\n', '\t']);
    if trimmed.starts_with('{') && trimmed.contains("#ver") {
        return FileType::Mtf;
    }
    if trimmed.starts_with('!') {
        return FileType::Qif;
    }
    let ext = std::path::Path::new(path).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    match ext.as_str() {
        "ofx" | "qfx" => FileType::Ofx,
        "qif" => FileType::Qif,
        "mtf" => FileType::Mtf,
        _ => FileType::Csv,
    }
}

/// The file's text: UTF-8 when it's valid, otherwise the Windows code page most banks use.
pub fn text(data: &[u8]) -> String {
    match std::str::from_utf8(data) {
        Ok(t) => t.trim_start_matches('\u{feff}').to_owned(),
        Err(_) => data.iter().map(|&b| windows_1252(b)).collect(),
    }
}

fn windows_1252(b: u8) -> char {
    const HIGH: [u16; 32] = [
        0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x8D, 0x017D, 0x8F, 0x90, 0x2018, 0x2019,
        0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x9D, 0x017E, 0x0178,
    ];
    if (0x80..0xA0).contains(&b) { char::from_u32(HIGH[(b - 0x80) as usize] as u32).unwrap_or('?') } else { b as char }
}

/// Money written loosely: "-1,234.56", "(12.40)", "1.234,56" with a comma decimal, "$5".
pub fn money(text: &str, comma_decimal: bool) -> Option<Decimal> {
    static PLAIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+(\.\d+)?$").unwrap());
    let mut t = text.trim().replace('−', "-").replace(['$', '€', '£', ' ', '\u{a0}'], "");
    if t.is_empty() {
        return None;
    }
    let mut negative = false;
    if t.starts_with('(') && t.ends_with(')') && t.len() >= 2 {
        negative = true;
        t = t[1..t.len() - 1].to_owned();
    }
    if let Some(x) = t.strip_suffix('-') {
        negative = true;
        t = x.to_owned();
    }
    if let Some(x) = t.strip_prefix('-') {
        negative = !negative;
        t = x.to_owned();
    } else if let Some(x) = t.strip_prefix('+') {
        t = x.to_owned();
    }
    let up = t.to_ascii_uppercase();
    if up.ends_with("CR") {
        t.truncate(t.len() - 2);
    } else if up.ends_with("DR") {
        negative = true;
        t.truncate(t.len() - 2);
    }
    let t = if comma_decimal { t.replace('.', "").replace(',', ".") } else { t.replace(',', "") };
    if !PLAIN.is_match(&t) {
        return None;
    }
    let v: Decimal = t.parse().ok()?;
    Some(if negative { -v } else { v })
}

fn long_date(d: NaiveDate, with_year: bool) -> String {
    let m = MONTH_NAMES[d.month0() as usize];
    if with_year { format!("{m} {}, {}", d.day(), d.year()) } else { format!("{m} {}", d.day()) }
}

fn period_of(dates: impl IntoIterator<Item = NaiveDate>) -> Option<String> {
    let list: Vec<NaiveDate> = dates.into_iter().collect();
    let first = *list.iter().min()?;
    let last = *list.iter().max()?;
    if first.year() == last.year() && first.month() == last.month() {
        return Some(format!("{} {}", MONTH_NAMES[first.month0() as usize], first.year()));
    }
    Some(format!("{} to {}", long_date(first, first.year() != last.year()), long_date(last, true)))
}

fn sort_by_date(lines: &mut [StatementLine]) {
    // Oldest first, whatever order the file used (a stable sort, as LINQ's OrderBy).
    lines.sort_by_key(|l| l.date);
}

// ---------------------------------------------------------------------- OFX and QFX

/// Decodes HTML entities, as .NET's WebUtility.HtmlDecode does for what banks write.
fn html_decode(s: &str) -> String {
    if !s.contains('&') {
        return s.to_owned();
    }
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let end = after.find(';').filter(|&e| e > 0 && e <= 10);
        let decoded = end.and_then(|e| {
            let name = &after[..e];
            let ch = if let Some(n) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
                u32::from_str_radix(n, 16).ok().and_then(char::from_u32)
            } else if let Some(n) = name.strip_prefix('#') {
                n.parse::<u32>().ok().and_then(char::from_u32)
            } else {
                match name {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    "nbsp" => Some('\u{a0}'),
                    _ => None,
                }
            };
            ch.map(|c| (c, e))
        });
        match decoded {
            Some((c, e)) => {
                out.push(c);
                rest = &after[e + 1..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn tag(block: &str, name: &str) -> Option<String> {
    // SGML OFX leaves tags unclosed: the value runs to the next "<" or the end of the line.
    static CACHE: LazyLock<std::sync::Mutex<std::collections::HashMap<String, Regex>>> = LazyLock::new(Default::default);
    let re = {
        let mut c = CACHE.lock().unwrap();
        c.entry(name.to_owned()).or_insert_with(|| Regex::new(&format!(r"(?i)<{}>\s*([^<\r\n]*)", regex::escape(name))).unwrap()).clone()
    };
    re.captures(block).map(|c| html_decode(c[1].trim()))
}

fn ofx_date(s: Option<&str>) -> Option<NaiveDate> {
    let s = s?;
    if s.chars().count() < 8 {
        return None;
    }
    let head: String = s.chars().take(8).collect();
    if !head.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    NaiveDate::parse_from_str(&head, "%Y%m%d").ok()
}

/// The text between `open` and the first of `ends` after it, for each `open` in turn; `keep` says, for each
/// end, whether the end is part of the match (and so skipped) or only looked ahead to. Case is ignored.
fn blocks<'a>(text: &'a str, open: &str, ends: &[(&str, bool)], only_first: bool) -> Vec<&'a str> {
    let lower = text.to_ascii_lowercase();
    let open = open.to_ascii_lowercase();
    let mut found = Vec::new();
    let mut pos = 0;
    while let Some(i) = lower[pos..].find(&open) {
        let start = pos + i + open.len();
        let mut best: Option<(usize, usize)> = None;
        for (e, keep) in ends {
            if let Some(j) = lower[start..].find(&e.to_ascii_lowercase()) {
                let at = start + j;
                if best.is_none_or(|(b, _)| at < b) {
                    best = Some((at, if *keep { e.len() } else { 0 }));
                }
            }
        }
        let Some((at, skip)) = best else { break };
        found.push(&text[start..at]);
        if only_first {
            break;
        }
        pos = at + skip;
    }
    found
}

pub fn read_ofx(text: &str) -> Result<Statement, ReadError> {
    let mut st = Statement { file_kind: "OFX file".into(), unsigned_is_out: false, ..Default::default() };
    for b in blocks(text, "<STMTTRN>", &[("</STMTTRN>", true), ("<STMTTRN>", false), ("</BANKTRANLIST>", false)], false) {
        let date = ofx_date(tag(b, "DTPOSTED").as_deref()).or_else(|| ofx_date(tag(b, "DTUSER").as_deref()));
        let amt = tag(b, "TRNAMT");
        let amount = amt.as_deref().and_then(|a| money(a, a.contains(',') && !a.contains('.')));
        let (Some(date), Some(amount)) = (date, amount) else {
            return err(s::file_bad_row("transaction", st.lines.len() + 1));
        };
        let mut name = tag(b, "NAME").unwrap_or_default();
        let mut memo = tag(b, "MEMO").unwrap_or_default();
        let check = tag(b, "CHECKNUM");
        if name.is_empty() {
            name = memo;
            memo = String::new();
        }
        if let Some(c) = check.filter(|c| !c.is_empty()) {
            memo = format!("{} {}", s::check_number(&c), memo).trim().to_owned();
        }
        st.lines.push(StatementLine { date, description: name, details: memo, amount, id: tag(b, "FITID"), ..Default::default() });
    }
    if st.lines.is_empty() {
        return err(s::FILE_NO_TRANSACTIONS);
    }
    if let Some(ledger) = blocks(text, "<LEDGERBAL>", &[("</LEDGERBAL>", true), ("<AVAILBAL>", true), ("</STMTRS>", true), ("</CCSTMTRS>", true)], true).first()
        && let Some(end) = tag(ledger, "BALAMT").and_then(|t| money(&t, false))
    {
        st.end_balance = Some(end);
    }
    let start = ofx_date(tag(text, "DTSTART").as_deref());
    let stop = ofx_date(tag(text, "DTEND").as_deref());
    sort_by_date(&mut st.lines);
    st.period = match (start, stop) {
        // An end of midnight on the 1st means the month before ended there.
        (Some(a), Some(b)) => period_of([a, if b.day() == 1 { b.pred_opt().unwrap_or(b) } else { b }]),
        _ => period_of(st.lines.iter().map(|l| l.date)),
    };
    st.has_signed = true;
    Ok(st)
}

// ---------------------------------------------------------------------- QIF

/// The dates of a QIF file, for working out their order before reading it.
pub fn qif_dates(text: &str) -> Vec<String> {
    text.split('\n').map(|l| l.trim_end_matches('\r')).filter(|l| l.starts_with('D')).map(|l| l[1..].to_owned()).collect()
}

pub fn read_qif(text: &str, day_first: Option<bool>) -> Result<Statement, ReadError> {
    read_qif_with(text, day_first, false)
}

fn read_qif_with(text: &str, day_first: Option<bool>, number_is_text: bool) -> Result<Statement, ReadError> {
    static COMMA_CENTS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r",\d{2}$").unwrap());
    let mut st = Statement { file_kind: "QIF file".into(), unsigned_is_out: false, ..Default::default() };
    let dates = qif_dates(text);
    st.day_first = day_first.or_else(|| statement::day_first_from(dates.iter().map(String::as_str))).unwrap_or(false);
    let mut section = String::new();
    let mut cur: Option<StatementLine> = None;
    let (mut have_date, mut have_amount) = (false, false);
    let mut record = 0;
    let mut type_text: Option<String> = None;
    for raw in text.split('\n') {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        if line.starts_with('!') {
            section = line.to_lowercase();
            continue;
        }
        // Only transaction sections: not account lists, categories, classes or memorized items.
        if !(section.starts_with("!type:bank") || section.starts_with("!type:ccard") || section.starts_with("!type:cash") || section.starts_with("!type:oth")) {
            continue;
        }
        let code = line.chars().next().unwrap();
        let val = line[code.len_utf8()..].trim().to_owned();
        if cur.is_none() {
            cur = Some(StatementLine::default());
            have_date = false;
            have_amount = false;
        }
        let c = cur.as_mut().unwrap();
        match code {
            'D' => {
                let Some((d, amb)) = statement::try_parse_date(&val, st.day_first, schedule::today().year(), 0) else {
                    return err(s::file_bad_date(&val, record + 1));
                };
                if amb {
                    st.has_numeric_dates = true;
                }
                c.date = d;
                have_date = true;
            }
            'T' | 'U' => {
                if have_amount && code == 'U' {
                    continue;
                }
                let Some(a) = money(&val, COMMA_CENTS.is_match(&val)) else {
                    return err(s::file_bad_amount(&val, record + 1));
                };
                c.amount = a;
                have_amount = true;
            }
            'P' => c.description = val,
            'M' => c.details = format!("{}{val}", if c.details.starts_with("Check ") { format!("{} ", c.details) } else { String::new() }),
            'N' => {
                if !val.is_empty() && val.chars().all(|c| c.is_ascii_digit()) {
                    c.details = format!("{} {}", s::check_number(&val), c.details).trim().to_owned();
                } else if number_is_text && !val.is_empty() {
                    type_text = Some(val);
                }
            }
            'C' => c.not_cleared = val.is_empty(),
            'L' => {
                if val.starts_with('[') && val.ends_with(']') && val.len() >= 2 {
                    c.transfer_account_name = Some(val[1..val.len() - 1].trim().to_owned());
                } else if !val.is_empty() {
                    c.category = Some(val.replace(':', ": ").replace("  ", " "));
                }
            }
            '^' => {
                record += 1;
                if let Some(t) = type_text.take() {
                    // Money Talks keeps a word like "bill" or "deposit" in the number field: keep it with the memo.
                    c.details = if c.details.is_empty() { t } else { format!("{t}: {}", c.details) };
                }
                let mut done = cur.take().unwrap();
                if have_date && have_amount {
                    if done.description.is_empty() {
                        done.description = std::mem::take(&mut done.details);
                    }
                    st.lines.push(done);
                }
            }
            _ => {}
        }
    }
    if let Some(c) = cur
        && have_date
        && have_amount
    {
        st.lines.push(c);
    }
    if st.lines.is_empty() {
        return err(s::FILE_NO_TRANSACTIONS);
    }
    sort_by_date(&mut st.lines);
    st.period = period_of(st.lines.iter().map(|l| l.date));
    st.has_signed = true;
    Ok(st)
}

// ---------------------------------------------------------------------- Money Talks

/// A Money Talks (APH) data file: a few settings between braces, then QIF-style transactions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MtfInfo {
    pub start_balance: Decimal,
    pub min_balance: Decimal,
    pub institution: Option<String>,
}

static MTF_HEAD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)^\s*\{(.*?)\}").unwrap());

pub fn mtf_header(text: &str) -> MtfInfo {
    let mut info = MtfInfo::default();
    let Some(m) = MTF_HEAD.captures(text) else { return info };
    for raw in m[1].split('\n') {
        let line = raw.trim();
        if !line.starts_with('#') {
            continue;
        }
        let (key, val) = match line.find(' ') {
            Some(sp) => (line[1..sp].to_lowercase(), line[sp + 1..].trim()),
            None => (line[1..].to_lowercase(), ""),
        };
        match key.as_str() {
            "startbal" => info.start_balance = money(val, false).unwrap_or_default(),
            "minbal" => info.min_balance = money(val, false).unwrap_or_default(),
            "inst" => info.institution = Some(val.to_owned()),
            // The account number is left alone on purpose: Money Grove doesn't keep it.
            _ => {}
        }
    }
    info
}

pub fn read_mtf(text: &str, day_first: Option<bool>) -> Result<Statement, ReadError> {
    let info = mtf_header(text);
    let body = MTF_HEAD.replace(text, "");
    let mut st = read_qif_with(&format!("!Type:Bank\n{body}"), day_first, true)?;
    st.file_kind = "Money Talks file".into();
    st.start_balance = Some(info.start_balance);
    Ok(st)
}

// ---------------------------------------------------------------------- CSV

pub type Rows = Vec<Vec<String>>;

pub fn csv_rows(text: &str) -> Rows {
    // The separator: whichever of comma, semicolon and tab splits the first lines most evenly.
    let sample: Vec<&str> = text.split('\n').take(15).collect();
    let score = |c: char| sample.iter().filter(|l| l.contains(c)).count() * 100 + sample.iter().map(|l| l.matches(c).count()).sum::<usize>();
    let mut sep = ',';
    for c in [';', '\t'] {
        if score(c) > score(sep) {
            sep = c;
        }
    }
    let chars: Vec<char> = text.chars().collect();
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut i = 0;
    let end_row = |row: &mut Vec<String>, rows: &mut Rows| {
        if row.iter().any(|x| !x.is_empty()) {
            rows.push(std::mem::take(row));
        } else {
            row.clear();
        }
    };
    while i < chars.len() {
        let c = chars[i];
        if quoted {
            if c == '"' && i + 1 < chars.len() && chars[i + 1] == '"' {
                cell.push('"');
                i += 1;
            } else if c == '"' {
                quoted = false;
            } else {
                cell.push(c);
            }
        } else if c == '"' {
            quoted = true;
        } else if c == sep {
            row.push(cell.trim().to_owned());
            cell.clear();
        } else if c == '\n' || c == '\r' {
            if c == '\r' && i + 1 < chars.len() && chars[i + 1] == '\n' {
                i += 1;
            }
            row.push(cell.trim().to_owned());
            cell.clear();
            end_row(&mut row, &mut rows);
        } else {
            cell.push(c);
        }
        i += 1;
    }
    row.push(cell.trim().to_owned());
    end_row(&mut row, &mut rows);
    rows
}

fn looks_like_date(s: &str) -> bool {
    statement::try_parse_date(s, false, 2000, 0).is_some() || statement::try_parse_date(s, true, 2000, 0).is_some()
}

fn looks_like_money(s: &str) -> bool {
    !s.trim().is_empty() && money(s, false).is_some()
}

/// The row with the column headings: the last row before the data that isn't data itself. -1: none.
pub fn header_row(rows: &Rows) -> i32 {
    // The first row that has a date in it and is followed by another like it is where the data starts.
    for i in 0..rows.len() {
        let is_data = rows[i].iter().any(|c| looks_like_date(c)) && rows[i].iter().any(|c| looks_like_money(c) && !looks_like_date(c));
        if !is_data {
            continue;
        }
        if i + 1 < rows.len() && !rows[i + 1].iter().any(|c| looks_like_date(c)) {
            continue;
        }
        return if i == 0 { -1 } else { i as i32 - 1 };
    }
    0
}

const NAMES: [&[&str]; 8] = [
    &["date", "transaction date", "trans date", "trans. date", "date of transaction", "booking date", "posting date", "posted date", "post date", "value date", "date posted"],
    &["description", "payee", "name", "merchant", "merchant name", "transaction description", "narrative", "details", "transaction"],
    &["amount", "transaction amount", "amt", "amount (usd)", "value"],
    &["debit", "debits", "withdrawal", "withdrawals", "money out", "paid out", "debit amount", "charges", "outflow"],
    &["credit", "credits", "deposit", "deposits", "money in", "paid in", "credit amount", "inflow"],
    &["type", "transaction type", "credit/debit", "debit/credit", "dr/cr", "cr/dr"],
    &["memo", "notes", "note", "reference", "additional info", "extended description"],
    &["category"],
];

/// Which column of a CSV file holds what. -1 for none. Saved with the account.
#[derive(Clone, Debug, PartialEq)]
pub struct CsvMap {
    /// -1: no headings.
    pub header_row: i32,
    pub date: i32,
    pub description: i32,
    pub amount: i32,
    pub out: i32,
    pub r#in: i32,
    pub kind: i32,
    pub memo: i32,
    pub category: i32,
    pub comma_decimal: bool,
    pub day_first: bool,
}

impl Default for CsvMap {
    fn default() -> Self {
        CsvMap { header_row: 0, date: -1, description: -1, amount: -1, out: -1, r#in: -1, kind: -1, memo: -1, category: -1, comma_decimal: false, day_first: false }
    }
}

impl std::fmt::Display for CsvMap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let v = [self.header_row, self.date, self.description, self.amount, self.out, self.r#in, self.kind, self.memo, self.category];
        write!(f, "{};{}", v.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(";"), if self.comma_decimal { "1" } else { "0" })
    }
}

impl CsvMap {
    pub fn parse(s: &str) -> Option<CsvMap> {
        let p: Vec<&str> = s.split(';').collect();
        if p.len() < 10 {
            return None;
        }
        let mut v = [0i32; 9];
        for i in 0..9 {
            v[i] = p[i].trim().parse().ok()?;
        }
        Some(CsvMap {
            header_row: v[0],
            date: v[1],
            description: v[2],
            amount: v[3],
            out: v[4],
            r#in: v[5],
            kind: v[6],
            memo: v[7],
            category: v[8],
            comma_decimal: p[9] == "1",
            day_first: false,
        })
    }

    /// Does a saved map still fit this file (enough columns, and the date where it was)?
    pub fn fits(&self, rows: &Rows) -> bool {
        let start = (self.header_row + 1).max(0) as usize;
        let Some(r) = rows.get(start) else { return false };
        let max = [self.date, self.description, self.amount, self.out, self.r#in, self.kind, self.memo, self.category].into_iter().max().unwrap();
        max < r.len() as i32 && self.date >= 0 && looks_like_date(&r[self.date as usize])
    }
}

fn cell(r: &[String], i: i32) -> &str {
    if i >= 0 && (i as usize) < r.len() { r[i as usize].trim() } else { "" }
}

/// Works out which column is which, from the headings if there are any, otherwise from the values.
pub fn guess(rows: &Rows) -> CsvMap {
    static TYPE_WORDS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(debit|credit|dr|cr|check|dslip|deposit)?$").unwrap());
    static COMMA_AMOUNT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^-?[\d.]*\d,\d{2}$").unwrap());
    static POINT_AMOUNT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^-?\$?[\d,]*\d\.\d{2}$").unwrap());
    let mut map = CsvMap::default();
    let header = header_row(rows);
    map.header_row = header;
    let cols = rows.iter().map(|r| r.len()).max().unwrap_or(0) as i32;
    let data: Vec<&Vec<String>> = rows.iter().skip((header + 1) as usize).take(40).collect();
    if header >= 0 {
        let heads: Vec<String> = rows[header as usize].iter().map(|h| h.trim().to_lowercase().trim_end_matches([':', '.']).to_owned()).collect();
        let find = |kind: usize| -> i32 {
            for name in NAMES[kind] {
                if let Some(i) = heads.iter().position(|h| h == name) {
                    return i as i32;
                }
            }
            -1
        };
        map.date = find(0);
        map.description = find(1);
        map.amount = find(2);
        map.out = find(3);
        map.r#in = find(4);
        map.kind = find(5);
        map.memo = find(6);
        map.category = find(7);
        // Chase calls its DEBIT/CREDIT column "Details": a column of only debit and credit is the type, not the description.
        if map.description >= 0 && data.iter().all(|r| r.len() as i32 <= map.description || TYPE_WORDS.is_match(&r[map.description as usize])) {
            if map.kind < 0 {
                map.kind = map.description;
            }
            map.description = -1;
            for (i, h) in heads.iter().enumerate() {
                if map.description >= 0 {
                    break;
                }
                if i as i32 != map.kind && NAMES[1].contains(&h.as_str()) {
                    map.description = i as i32;
                }
            }
        }
        if map.amount >= 0 && map.out == map.amount {
            map.out = -1;
        }
    }
    // Fill in what the headings didn't say, from the values.
    if map.date < 0 {
        map.date = (0..cols).find(|&i| !data.is_empty() && data.iter().all(|r| (i as usize) < r.len() && looks_like_date(&r[i as usize]))).unwrap_or(-1);
    }
    if map.amount < 0 && map.out < 0 && map.r#in < 0 {
        if let Some(i) = (0..cols).find(|&i| i != map.date && !data.is_empty() && data.iter().all(|r| (i as usize) < r.len() && looks_like_money(&r[i as usize]))) {
            map.amount = i;
        }
    }
    if map.description < 0 {
        let used = [map.date, map.amount, map.out, map.r#in, map.kind, map.memo, map.category];
        let mut best: Option<(i32, usize)> = None;
        for i in 0..cols {
            if used.contains(&i) {
                continue;
            }
            let has_text = data.iter().any(|r| (i as usize) < r.len() && !r[i as usize].is_empty() && !looks_like_money(&r[i as usize]) && !looks_like_date(&r[i as usize]));
            if !has_text {
                continue;
            }
            let len: usize = data.iter().map(|r| r.get(i as usize).map_or(0, |c| c.chars().count())).sum();
            if best.is_none_or(|(_, bl)| len > bl) {
                best = Some((i, len));
            }
        }
        if let Some((i, _)) = best {
            map.description = i;
        }
    }
    map.comma_decimal = data.iter().any(|r| r.iter().any(|c| COMMA_AMOUNT.is_match(c.trim()))) && !data.iter().any(|r| r.iter().any(|c| POINT_AMOUNT.is_match(c.trim())));
    let dates: Vec<&str> = if map.date < 0 { Vec::new() } else { data.iter().filter(|r| (map.date as usize) < r.len()).map(|r| r[map.date as usize].as_str()).collect() };
    map.day_first = statement::day_first_from(dates).unwrap_or(false);
    map
}

/// Whether the guessed columns are sure enough to use without asking: the headings name the date, the
/// description and the amount (or money in and out), and every row reads with them.
pub fn confident(rows: &Rows, guess: &CsvMap) -> bool {
    if guess.header_row < 0 || guess.date < 0 || guess.description < 0 {
        return false;
    }
    if guess.amount < 0 && (guess.out < 0 || guess.r#in < 0) {
        return false;
    }
    read_csv(rows, guess, true, guess.day_first).is_ok_and(|st| !st.lines.is_empty())
}

/// Reads a CSV file with the given columns. Errors name the row, counting from the top of the file.
pub fn read_csv(rows: &Rows, map: &CsvMap, unsigned_is_out: bool, day_first: bool) -> Result<Statement, ReadError> {
    static EXPLICIT_SIGN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^[\-+(−]|[\-)]$|CR$|DR$").unwrap());
    let mut st = Statement { file_kind: "CSV file".into(), unsigned_is_out, day_first, ..Default::default() };
    if map.date < 0 || (map.amount < 0 && map.out < 0 && map.r#in < 0) {
        return err(s::CSV_NEED_COLUMNS);
    }
    let first = (map.header_row + 1).max(0) as usize;
    for ri in first..rows.len() {
        let r = &rows[ri];
        let date_text = cell(r, map.date);
        if date_text.is_empty() && r.iter().all(|c| !looks_like_money(c)) {
            continue; // a blank or note row
        }
        let Some((date, amb)) = statement::try_parse_date(date_text, day_first, schedule::today().year(), 0) else {
            // Totals and notes at the end of the file have no date: skip them; anything else is a real problem.
            if !looks_like_date(date_text) && ri as i32 > map.header_row + 1 {
                continue;
            }
            return err(s::file_bad_date(date_text, ri + 1));
        };
        if amb {
            st.has_numeric_dates = true;
        }
        let no_amount = if map.amount >= 0 { cell(r, map.amount).is_empty() } else { cell(r, map.out).is_empty() && cell(r, map.r#in).is_empty() };
        if no_amount {
            continue; // a balance line, such as "Beginning balance as of 10/01"
        }
        let amount;
        if map.amount >= 0 {
            let t = cell(r, map.amount);
            let Some(a) = money(t, map.comma_decimal) else { return err(s::file_bad_amount(t, ri + 1)) };
            let explicit = EXPLICIT_SIGN.is_match(t.trim());
            let kind = cell(r, map.kind).to_lowercase();
            amount = if kind.starts_with("debit") || kind == "dr" || kind.starts_with("withdraw") || kind == "check" {
                -a.abs()
            } else if kind.starts_with("credit") || kind == "cr" || kind.starts_with("deposit") {
                a.abs()
            } else if explicit {
                // When plain amounts are money out (a card's charges), a minus marks the exception: money in.
                if unsigned_is_out && a < Decimal::ZERO { -a } else { a }
            } else if unsigned_is_out {
                -a
            } else {
                a
            };
            if explicit {
                st.has_signed = true;
            } else {
                st.has_unsigned = true;
            }
        } else {
            let o = money(cell(r, map.out), map.comma_decimal);
            let i = money(cell(r, map.r#in), map.comma_decimal);
            if o.is_none() && i.is_none() {
                return err(s::file_bad_amount(&format!("{}{}", cell(r, map.out), cell(r, map.r#in)), ri + 1));
            }
            let mut a = i.unwrap_or_default() - o.unwrap_or_default().abs();
            // Some put money out as a negative in the same column.
            if let Some(iv) = i
                && iv < Decimal::ZERO
                && o.is_none()
            {
                a = iv;
            }
            amount = a;
        }
        st.lines.push(StatementLine {
            date,
            description: cell(r, map.description).to_owned(),
            details: cell(r, map.memo).to_owned(),
            amount,
            category: (map.category >= 0).then(|| cell(r, map.category).to_owned()),
            pending: cell(r, map.kind).to_lowercase().contains("pending"),
            ..Default::default()
        });
    }
    if st.lines.is_empty() {
        return err(s::FILE_NO_TRANSACTIONS);
    }
    sort_by_date(&mut st.lines);
    st.period = period_of(st.lines.iter().map(|l| l.date));
    Ok(st)
}

/// Whether amounts without a sign are money out, before the reader has a choice saved.
pub fn guess_unsigned_is_out(rows: &Rows, map: &CsvMap, a: Option<&Account>) -> bool {
    if map.amount < 0 {
        return false;
    }
    let vals: Vec<&str> = rows.iter().skip((map.header_row + 1).max(0) as usize).map(|r| cell(r, map.amount)).filter(|t| !t.is_empty()).collect();
    let any_minus = vals.iter().any(|t| t.starts_with('-') || t.starts_with('(') || t.starts_with('−'));
    let any_plus = vals.iter().any(|t| t.starts_with('+'));
    if any_plus && !any_minus {
        return true;
    }
    if any_minus {
        // Cards that show charges as plain numbers.
        return a.is_some_and(|a| a.is_credit() && vals.iter().filter(|t| t.starts_with('-')).count() * 2 < vals.len());
    }
    true // nothing signed at all: most lines are spending
}
