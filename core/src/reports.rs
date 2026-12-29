//! Reports: money in and out, spending by category, balances over time, bills paid and coming up, goal
//! progress, and finding transactions, each as a table and a sentence or two saying its main point.
//! Ported line by line from the C# Money Grove's Reports.cs.

use std::collections::HashMap;

use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;

use crate::{
    baskets,
    dates::{add_days, add_months},
    goals,
    model::{parse_date, txn_kinds, Account, Budget, Txn},
    money, s, schedule,
    serde_util::cmp_ci,
};

const ZERO: Decimal = Decimal::ZERO;

pub mod periods {
    pub const THIS_MONTH: &str = "this month";
    pub const LAST_MONTH: &str = "last month";
    pub const THIS_YEAR: &str = "this year";
    pub const LAST_YEAR: &str = "last year";
    pub const ALL: &str = "all";
    pub const CUSTOM: &str = "custom";
    pub const KINDS: [&str; 6] = [THIS_MONTH, LAST_MONTH, THIS_YEAR, LAST_YEAR, ALL, CUSTOM];
}

pub const SPENDING: &str = "spending";
pub const IN_OUT: &str = "in and out";
pub const BALANCES: &str = "balances";
pub const BILLS: &str = "bills";
pub const GOAL_PROGRESS: &str = "goals";
pub const FIND: &str = "find";
pub const ALL: [&str; 6] = [IN_OUT, SPENDING, BALANCES, BILLS, GOAL_PROGRESS, FIND];

/// A stretch of time a report covers, first and last day included.
#[derive(Debug, Clone)]
pub struct Period {
    pub kind: String,
    pub start: NaiveDate,
    pub end: NaiveDate,
    /// "November 2026", "2026", "October 3 to November 2, 2026".
    pub name: String,
}

fn first_of(d: NaiveDate) -> NaiveDate {
    NaiveDate::from_ymd_opt(d.year(), d.month(), 1).expect("valid")
}

fn last_of_month(start: NaiveDate) -> NaiveDate {
    add_days(add_months(start, 1), -1)
}

fn ymd(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("valid")
}

impl Period {
    pub fn so_far(&self) -> bool {
        let t = schedule::today();
        self.start <= t && self.end > t
    }

    pub fn make(kind: &str, b: &Budget, from: Option<NaiveDate>, to: Option<NaiveDate>) -> Period {
        let t = schedule::today();
        let mut kind = kind.to_owned();
        let (start, end) = match kind.as_str() {
            periods::LAST_MONTH => {
                let s = add_months(first_of(t), -1);
                (s, last_of_month(s))
            }
            periods::THIS_YEAR => (ymd(t.year(), 1, 1), ymd(t.year(), 12, 31)),
            periods::LAST_YEAR => (ymd(t.year() - 1, 1, 1), ymd(t.year() - 1, 12, 31)),
            periods::ALL => {
                let mut s = b.accounts.iter().map(|a| parse_date(&a.starting_date)).min().unwrap_or(t);
                if let Some(first) = b.transactions.iter().map(Txn::when).min()
                    && first < s
                {
                    s = first;
                }
                (s, t)
            }
            periods::CUSTOM => {
                let (a, c) = (from.unwrap_or(t), to.unwrap_or(t));
                if c < a { (c, a) } else { (a, c) }
            }
            _ => {
                kind = periods::THIS_MONTH.to_owned();
                let s = first_of(t);
                (s, last_of_month(s))
            }
        };
        let mut p = Period { kind, start, end, name: String::new() };
        p.name = p.name_of();
        p
    }

    fn whole_month(&self) -> bool {
        self.start.day() == 1 && self.end == last_of_month(self.start)
    }

    fn whole_year(&self) -> bool {
        self.start.month() == 1 && self.start.day() == 1 && self.end.month() == 12 && self.end.day() == 31
    }

    fn name_of(&self) -> String {
        if self.kind == periods::ALL {
            return s::ALL_TIME.to_owned();
        }
        if self.whole_month() {
            return self.start.format("%B %Y").to_string();
        }
        if self.whole_year() && self.start.year() == self.end.year() {
            return self.start.year().to_string();
        }
        let first = if self.start.year() == self.end.year() { self.start.format("%B %-d").to_string() } else { self.start.format("%B %-d, %Y").to_string() };
        format!("{first} to {}", self.end.format("%B %-d, %Y"))
    }

    /// The period just before, of the same kind and length. None for all time.
    pub fn previous(&self) -> Option<Period> {
        if self.kind == periods::ALL {
            return None;
        }
        let (start, end) = if self.whole_month() {
            (add_months(self.start, -1), add_days(self.start, -1))
        } else if self.whole_year() {
            (add_months(self.start, -12), add_months(self.end, -12))
        } else {
            let days = (self.end - self.start).num_days() + 1;
            let end = add_days(self.start, -1);
            (add_days(end, -(days - 1)), end)
        };
        let mut p = Period { kind: periods::CUSTOM.to_owned(), start, end, name: String::new() };
        p.name = p.name_of();
        Some(p)
    }

    pub fn contains(&self, t: &Txn) -> bool {
        let d = t.when();
        d >= self.start && d <= self.end
    }
}

/// A finished report: a real table, and the one or two sentences that say its main point.
#[derive(Debug, Clone, Default)]
pub struct Report {
    pub title: String,
    pub period: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub summary: String,
    /// What to show when there are no rows.
    pub empty: String,
}

/// Money that came in: not a transfer between your own accounts, and not a refund.
pub fn is_income(t: &Txn) -> bool {
    !t.is_transfer() && t.amount > ZERO && t.kind != txn_kinds::REFUND
}

/// Spending, as a positive number; a refund counts against it.
pub fn spent_by(t: &Txn) -> Decimal {
    if t.is_transfer() {
        return ZERO;
    }
    if t.amount < ZERO || t.kind == txn_kinds::REFUND {
        return -t.amount;
    }
    ZERO
}

fn in_period<'a>(b: &'a Budget, p: &'a Period) -> impl Iterator<Item = &'a Txn> + 'a {
    b.transactions.iter().filter(move |t| p.contains(t))
}

pub fn money_in(b: &Budget, p: &Period) -> Decimal {
    in_period(b, p).filter(|t| is_income(t)).map(|t| t.amount).sum()
}

pub fn money_out(b: &Budget, p: &Period) -> Decimal {
    in_period(b, p).map(spent_by).sum()
}

fn category_of(t: &Txn) -> String {
    if t.category.trim().is_empty() { s::NO_CATEGORY.to_owned() } else { baskets::top_level(&t.category) }
}

fn has_data(b: &Budget, p: &Option<Period>) -> bool {
    p.as_ref().is_some_and(|p| b.transactions.iter().any(|t| p.contains(t)))
}

pub fn make(b: &Budget, kind: &str, p: &Period, search: &str) -> Report {
    match kind {
        SPENDING => spending_report(b, p),
        BALANCES => balances_report(b, p),
        BILLS => bills_report(b, p),
        GOAL_PROGRESS => goals_report(b),
        FIND => find_report(b, p, search),
        _ => in_out_report(b, p),
    }
}

fn row(cells: &[&str]) -> Vec<String> {
    cells.iter().map(|c| (*c).to_owned()).collect()
}

// ----- money in and out -----

fn in_out_report(b: &Budget, p: &Period) -> Report {
    let mut r = Report { title: s::report_name(IN_OUT).into(), period: p.name.clone(), empty: s::report_nothing_in(&p.name), ..Report::default() };
    let one_month = p.start.year() == p.end.year() && p.start.month() == p.end.month();
    if one_month {
        r.columns = row(&[s::COL_ACCOUNT, s::COL_MONEY_IN, s::COL_MONEY_OUT, s::COL_DIFFERENCE]);
        for a in b.accounts.iter().filter(|a| !a.closed || in_period(b, p).any(|t| t.account_id.as_deref() == Some(a.id.as_str()))) {
            let ts: Vec<&Txn> = in_period(b, p).filter(|t| t.account_id.as_deref() == Some(a.id.as_str())).collect();
            let i: Decimal = ts.iter().filter(|t| is_income(t)).map(|t| t.amount).sum();
            let o: Decimal = ts.iter().map(|t| spent_by(t)).sum();
            if i == ZERO && o == ZERO {
                continue;
            }
            r.rows.push(vec![a.name.clone(), money::show(i), money::show(o), s::difference(i - o)]);
        }
    } else {
        r.columns = row(&[s::COL_MONTH, s::COL_MONEY_IN, s::COL_MONEY_OUT, s::COL_DIFFERENCE]);
        // No rows for months still to come.
        let last = p.end.min(schedule::today());
        let mut m = first_of(p.start);
        while m <= last {
            let month_end = last_of_month(m);
            let mp = Period::make(periods::CUSTOM, b, Some(m.max(p.start)), Some(month_end.min(p.end)));
            let (i, o) = (money_in(b, &mp), money_out(b, &mp));
            // Skip empty months before anything happened.
            if !(i == ZERO && o == ZERO && r.rows.is_empty()) {
                r.rows.push(vec![m.format("%B %Y").to_string(), money::show(i), money::show(o), s::difference(i - o)]);
            }
            m = add_months(m, 1);
        }
    }
    let (tin, tout) = (money_in(b, p), money_out(b, p));
    if !r.rows.is_empty() {
        r.rows.push(vec![s::TOTAL.into(), money::show(tin), money::show(tout), s::difference(tin - tout)]);
    }
    let prev = p.previous();
    let prev_out = prev.as_ref().map_or(ZERO, |x| money_out(b, x));
    r.summary = s::in_out_summary(p, tin, tout, prev.as_ref(), prev_out, has_data(b, &prev));
    r
}

// ----- spending by category -----

fn by_category(b: &Budget, p: &Period) -> Vec<(String, Decimal)> {
    let mut map: Vec<(String, Decimal)> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for t in in_period(b, p) {
        let c = category_of(t);
        match index.get(&c) {
            Some(i) => map[*i].1 += spent_by(t),
            None => {
                index.insert(c.clone(), map.len());
                map.push((c, spent_by(t)));
            }
        }
    }
    map
}

fn get(list: &[(String, Decimal)], k: &str) -> Option<Decimal> {
    list.iter().find(|x| x.0 == k).map(|x| x.1)
}

fn spending_report(b: &Budget, p: &Period) -> Report {
    let mut r = Report { title: s::report_name(SPENDING).into(), period: p.name.clone(), empty: s::report_nothing_spent(&p.name), ..Report::default() };
    let prev = p.previous();
    r.columns = row(&[s::COL_CATEGORY, s::COL_SPENT, s::COL_SHARE]);
    if let Some(pr) = &prev {
        r.columns.push(pr.name.clone());
        r.columns.push(s::COL_COMPARED.into());
    }
    let now = by_category(b, p);
    let before = prev.as_ref().map(|x| by_category(b, x)).unwrap_or_default();
    let total: Decimal = now.iter().map(|x| x.1).filter(|v| *v > ZERO).sum();
    let mut keys: Vec<String> = Vec::new();
    for k in now.iter().map(|x| &x.0).chain(before.iter().map(|x| &x.0)) {
        if !keys.contains(k) {
            keys.push(k.clone());
        }
    }
    keys.retain(|k| get(&now, k).is_some_and(|v| v != ZERO) || get(&before, k).is_some_and(|v| v != ZERO));
    keys.sort_by(|x, y| get(&now, y).unwrap_or(ZERO).cmp(&get(&now, x).unwrap_or(ZERO)).then_with(|| cmp_ci(x, y)));
    for k in &keys {
        let (v, pv) = (get(&now, k).unwrap_or(ZERO), get(&before, k).unwrap_or(ZERO));
        let share = if total > ZERO && v > ZERO { format!("{} percent", (v * Decimal::from(100) / total).round_dp_with_strategy(0, rust_decimal::RoundingStrategy::MidpointNearestEven)) } else { String::new() };
        let mut cells = vec![k.clone(), money::show(v), share];
        if prev.is_some() {
            cells.push(money::show(pv));
            cells.push(s::compared(v - pv));
        }
        r.rows.push(cells);
    }
    let now_sum: Decimal = now.iter().map(|x| x.1).sum();
    let before_sum: Decimal = before.iter().map(|x| x.1).sum();
    if !r.rows.is_empty() {
        let mut cells = vec![s::TOTAL.to_owned(), money::show(now_sum), String::new()];
        if prev.is_some() {
            cells.push(money::show(before_sum));
            cells.push(s::compared(now_sum - before_sum));
        }
        r.rows.push(cells);
    }
    // The biggest: the first one with the largest amount, as C#'s OrderByDescending keeps order for ties.
    let mut top: Option<&(String, Decimal)> = None;
    for x in now.iter().filter(|x| x.1 > ZERO) {
        if top.is_none_or(|t| x.1 > t.1) {
            top = Some(x);
        }
    }
    let categories = now.iter().filter(|x| x.1 > ZERO).count();
    r.summary = s::spending_summary(p, now_sum, categories, top.map_or("", |t| t.0.as_str()), top.map_or(ZERO, |t| t.1), prev.as_ref(), before_sum, has_data(b, &prev));
    r
}

// ----- balances over time -----

pub fn balance_on(b: &Budget, a: &Account, d: NaiveDate) -> Decimal {
    let ds = crate::model::date_text(d);
    a.starting_balance + b.transactions.iter().filter(|t| t.account_id.as_deref() == Some(a.id.as_str()) && t.date.as_str() <= ds.as_str()).map(|t| t.amount).sum::<Decimal>()
}

fn balances_report(b: &Budget, p: &Period) -> Report {
    let mut r = Report { title: s::report_name(BALANCES).into(), period: p.name.clone(), empty: s::REPORT_NO_ACCOUNTS.into(), ..Report::default() };
    let accounts: Vec<&Account> = b
        .accounts
        .iter()
        .filter(|a| parse_date(&a.starting_date) <= p.end && (!a.closed || b.transactions.iter().any(|t| t.account_id.as_deref() == Some(a.id.as_str()) && p.contains(t))))
        .collect();
    if accounts.is_empty() {
        return r;
    }
    r.columns.push(s::COL_DATE.into());
    r.columns.extend(accounts.iter().map(|a| a.name.clone()));
    if accounts.len() > 1 {
        r.columns.push(s::ALL_ACCOUNTS_COL.into());
    }
    // Points: weekly within a month or two, monthly beyond that; always the first and last day.
    let end = p.end.min(schedule::today());
    let mut points: Vec<NaiveDate> = Vec::new();
    if (end - p.start).num_days() <= 62 {
        let mut d = p.start;
        while d < end {
            points.push(d);
            d = add_days(d, 7);
        }
    } else {
        let mut d = last_of_month(first_of(p.start));
        while d < end {
            points.push(d.max(p.start));
            d = add_days(add_months(add_days(d, 1), 1), -1);
        }
    }
    if points.first() != Some(&p.start) {
        points.insert(0, p.start);
    }
    if points.last() != Some(&end) {
        points.push(end);
    }
    let mut seen = Vec::new();
    points.retain(|d| if seen.contains(d) { false } else { seen.push(*d); true });
    let (mut first_total, mut last_total) = (ZERO, ZERO);
    for d in &points {
        let mut cells = vec![d.format("%b %-d, %Y").to_string()];
        let mut total = ZERO;
        for a in &accounts {
            if parse_date(&a.starting_date) > *d {
                cells.push(String::new());
                continue;
            }
            let v = balance_on(b, a, *d);
            total += v;
            cells.push(money::balance(Some(a), v, false));
        }
        if accounts.len() > 1 {
            cells.push(money::show(total));
        }
        if r.rows.is_empty() {
            first_total = total;
        }
        last_total = total;
        r.rows.push(cells);
    }
    let only = (accounts.len() == 1).then(|| accounts[0]);
    r.summary = s::balances_summary(accounts.len() > 1, only, points[0], first_total, *points.last().expect("points"), last_total);
    r
}

// ----- bills paid and coming up -----

fn bills_report(b: &Budget, p: &Period) -> Report {
    let mut r = Report { title: s::report_name(BILLS).into(), period: p.name.clone(), empty: s::REPORT_NO_BILLS.into(), ..Report::default() };
    r.columns = row(&[s::COL_NAME, s::COL_DATE, s::COL_AMOUNT, s::COL_ACCOUNT, s::COL_STATUS]);
    let mut paid: Vec<(&Txn, &crate::model::Recurring)> = b
        .transactions
        .iter()
        .filter(|t| t.recurring_id.is_some() && p.contains(t) && (!t.is_transfer() || t.amount < ZERO))
        .filter_map(|t| b.find_recurring(t.recurring_id.as_deref()).map(|rec| (t, rec)))
        .collect();
    paid.sort_by(|x, y| x.0.date.cmp(&y.0.date));
    for (t, rec) in &paid {
        let a = b.find_account(t.account_id.as_deref()).map(|a| a.name.clone()).unwrap_or_default();
        r.rows.push(vec![rec.name.clone(), t.when().format("%b %-d").to_string(), money::show(t.amount), a, (if rec.is_income() { s::STATUS_RECEIVED } else { s::STATUS_PAID }).into()]);
    }
    let today = schedule::today();
    let until = add_days(today, 30);
    let mut coming: Vec<(NaiveDate, &crate::model::Recurring, Decimal)> = Vec::new();
    for rec in b.recurring.iter().filter(|x| !x.paused) {
        let mut scheduled = schedule::scheduled(rec);
        let mut due = schedule::due(rec);
        let mut amount = rec.next_amount();
        let mut guard = 0;
        while guard < 60 && due <= until {
            coming.push((due, rec, amount));
            scheduled = schedule::next_after(rec, scheduled);
            due = schedule::adjust_weekend(scheduled, &rec.weekend);
            amount = rec.amount;
            guard += 1;
        }
    }
    // A stable sort by date, as C#'s OrderBy is.
    coming.sort_by_key(|c| c.0);
    for (d, rec, amt) in &coming {
        let a = b.find_account(rec.account_id.as_deref()).map(|a| a.name.clone()).unwrap_or_default();
        let shown = format!("{}{}{}", if rec.is_income() { "" } else { "-" }, if rec.amount_varies { s::ABOUT } else { "" }, money::plain(*amt));
        let status = if *d < today { s::status_not_yet(rec.is_income()) } else { s::STATUS_COMING };
        r.rows.push(vec![rec.name.clone(), d.format("%b %-d").to_string(), shown, a, status.into()]);
    }
    let bills: Vec<&(&Txn, &crate::model::Recurring)> = paid.iter().filter(|x| !x.1.is_income()).collect();
    let coming_bills: Vec<&(NaiveDate, &crate::model::Recurring, Decimal)> = coming.iter().filter(|c| !c.1.is_income() && c.0 >= today).collect();
    let late = coming.iter().filter(|c| !c.1.is_income() && c.0 < today).count();
    r.summary = s::bills_summary(p, bills.len(), bills.iter().map(|x| -x.0.amount).sum(), coming_bills.len(), coming_bills.iter().map(|c| c.2).sum(), late);
    r
}

// ----- goals -----

fn goals_report(b: &Budget) -> Report {
    let mut r = Report { title: s::report_name(GOAL_PROGRESS).into(), period: s::TODAY.into(), empty: s::NO_GOALS_YET.into(), ..Report::default() };
    r.columns = row(&[s::COL_GOAL, s::COL_SAVED, s::COL_TARGET, s::COL_PROGRESS, s::COL_REACH_BY, s::COL_EACH_MONTH]);
    let mut list: Vec<&crate::model::Goal> = b.goals.iter().collect();
    list.sort_by(|x, y| cmp_ci(&x.name, &y.name));
    for g in list {
        let saved = goals::saved(b, g);
        let (mut by, mut monthly) = (String::new(), String::new());
        if let Some(td) = g.target_date.as_deref().filter(|d| !d.is_empty()) {
            let d = parse_date(td);
            by = d.format("%B %Y").to_string();
            let months = goals::months_until(d);
            if g.target > saved && months > 0 {
                monthly = money::show(goals::monthly_needed(g.target, saved, months, ZERO));
            }
        }
        r.rows.push(vec![
            g.name.clone(),
            money::show(saved),
            if g.target > ZERO { money::show(g.target) } else { String::new() },
            if g.target > ZERO { format!("{} percent", goals::percent(b, g)) } else { String::new() },
            by,
            if goals::is_reached(b, g) { s::GOAL_REACHED_WORD.to_owned() } else { monthly },
        ]);
    }
    r.summary = s::goals_summary(b);
    r
}

// ----- finding transactions -----

fn has(s: &str, q: &str) -> bool {
    !s.is_empty() && s.to_lowercase().contains(&q.to_lowercase())
}

fn find_report(b: &Budget, p: &Period, search: &str) -> Report {
    let mut r = Report { title: s::report_name(FIND).into(), period: p.name.clone(), ..Report::default() };
    r.columns = row(&[s::COL_DATE, s::COL_ACCOUNT, s::COL_PAYEE, s::COL_AMOUNT, s::COL_CATEGORY, s::COL_MEMO, s::COL_CLEARED]);
    let q = search.trim();
    if q.is_empty() {
        r.empty = s::FIND_TYPE_SOMETHING.into();
        r.summary = s::FIND_TYPE_SOMETHING.into();
        return r;
    }
    let amount: Option<Decimal> = q.replace(['$', ','], "").parse().ok();
    let mut found: Vec<&Txn> = in_period(b, p)
        .filter(|t| {
            if amount.is_some_and(|a| t.amount.abs() == a.abs()) {
                return true;
            }
            let a = b.find_account(t.account_id.as_deref());
            has(&t.payee, q) || has(&t.memo, q) || has(&t.category, q) || a.is_some_and(|a| has(&a.name, q))
        })
        .collect();
    found.sort_by(|x, y| y.date.cmp(&x.date));
    for t in &found {
        let a = b.find_account(t.account_id.as_deref()).map(|a| a.name.clone()).unwrap_or_default();
        r.rows.push(vec![t.when().format("%b %-d, %Y").to_string(), a, t.payee.clone(), money::show(t.amount), t.category.clone(), t.memo.clone(), (if t.cleared { s::YES } else { s::NO }).into()]);
    }
    r.empty = s::find_nothing(q, &p.name);
    r.summary = if found.is_empty() { s::find_nothing(q, &p.name) } else { s::find_summary(found.len(), q, &p.name, found.iter().map(|t| -t.amount).sum()) };
    r
}

// ----- saving -----

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

/// The report as a web page: a real table that screen readers read well, and that prints.
pub fn html(r: &Report) -> String {
    let mut sb = String::new();
    sb += &format!("<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>{}</title>\n", esc(&format!("{}, {}", r.title, r.period)));
    sb += "<style>body{font-family:Segoe UI,Arial,sans-serif;font-size:12pt;margin:2em;color:#1d1d1d}table{border-collapse:collapse;margin-top:1em}th,td{border:1px solid #888;padding:.3em .6em;text-align:left}th{background:#eee}</style></head><body>\n";
    sb += &format!("<h1>{}</h1>\n<p>{}</p>\n<p>{}</p>\n", esc(&r.title), esc(&r.period), esc(&r.summary));
    if r.rows.is_empty() {
        sb += &format!("<p>{}</p>\n", esc(&r.empty));
    } else {
        sb += &format!("<table>\n<caption>{}</caption>\n<thead><tr>", esc(&format!("{}, {}", r.title, r.period)));
        for c in &r.columns {
            sb += &format!("<th scope=\"col\">{}</th>", esc(c));
        }
        sb += "</tr></thead>\n<tbody>\n";
        for row in &r.rows {
            sb += "<tr>";
            for (i, cell) in row.iter().enumerate() {
                if i == 0 { sb += &format!("<th scope=\"row\">{}</th>", esc(cell)) } else { sb += &format!("<td>{}</td>", esc(cell)) }
            }
            sb += "</tr>\n";
        }
        sb += "</tbody></table>\n";
    }
    sb += &format!("<p>{}</p>\n</body></html>\n", esc(&s::report_made_by(schedule::today())));
    sb
}

/// The report as a spreadsheet file (CSV).
pub fn csv(r: &Report) -> String {
    let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut out = r.columns.iter().map(|c| q(c)).collect::<Vec<_>>().join(",") + "\r\n";
    for row in &r.rows {
        out += &(row.iter().map(|c| q(c)).collect::<Vec<_>>().join(",") + "\r\n");
    }
    out
}
