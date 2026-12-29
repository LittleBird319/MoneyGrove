//! Sharing a budget, one person at a time (for example in a Dropbox folder both of you use). As in the C#
//! Money Grove, whose notes and copies it reads and writes the same way, so the two can share a budget.
//!
//! While a budget is open, Money Grove keeps a small "in use" note beside it ("Home.moneygrove.inuse"): who has
//! it open, on which computer, since when, and the last time that computer was heard from (every two minutes).
//! Someone else opening it waits: Money Grove says who has it, and opens it by itself as soon as it's closed. A
//! note that hasn't been touched for fifteen minutes is from a computer that crashed or went to sleep with the
//! budget open; then it asks whether to open it anyway.
//!
//! If both of you change the budget at once anyway (say one computer was offline), Dropbox keeps both, making a
//! "conflicted copy". Money Grove finds those and offers to combine them: what's new in the copy is added, and
//! anything changed in both is asked about.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use chrono::{DateTime, Local, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{model::Budget, s, storage};

pub const STALE_MINUTES: i64 = 15;

/// This run of Money Grove: so two windows on one computer aren't mistaken for each other.
pub static THIS_SESSION: LazyLock<String> = LazyLock::new(crate::model::new_long_id);

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct InUseNote {
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    #[serde(rename = "Computer", default)]
    pub computer: Option<String>,
    #[serde(rename = "Opened", default)]
    pub opened: Option<String>,
    #[serde(rename = "Seen", default)]
    pub seen: Option<String>,
    #[serde(rename = "Session", default)]
    pub session: Option<String>,
}

fn local(stamp: Option<&str>) -> NaiveDateTime {
    stamp
        .and_then(|s| DateTime::parse_from_rfc3339(s.trim()).ok())
        .map(|d| d.with_timezone(&Local).naive_local())
        .unwrap_or(NaiveDateTime::MIN)
}

/// Now, as the C# Money Grove writes it ("o": seven decimal places, UTC).
pub fn stamp_now() -> String {
    stamp_at(Utc::now())
}

pub fn stamp_at(t: DateTime<Utc>) -> String {
    use chrono::Timelike;
    format!("{}.{:07}Z", t.format("%Y-%m-%dT%H:%M:%S"), t.nanosecond() % 1_000_000_000 / 100)
}

impl InUseNote {
    pub fn seen_at(&self) -> NaiveDateTime {
        local(self.seen.as_deref())
    }
    pub fn opened_at(&self) -> NaiveDateTime {
        local(self.opened.as_deref())
    }
    fn ours(&self) -> bool {
        self.session.as_deref() == Some(THIS_SESSION.as_str())
    }
    fn minutes_since_seen(&self, now: NaiveDateTime) -> i64 {
        let seen = self.seen_at();
        if seen == NaiveDateTime::MIN { i64::MAX } else { (now - seen).num_minutes() }
    }
}

pub fn note_path(budget_path: &Path) -> PathBuf {
    let mut p = budget_path.as_os_str().to_owned();
    p.push(".inuse");
    PathBuf::from(p)
}

pub fn read(budget_path: &Path) -> Option<InUseNote> {
    let text = std::fs::read_to_string(note_path(budget_path)).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

/// Someone else has it open: a note that isn't ours and has been heard from lately.
pub fn held_by_other(n: Option<&InUseNote>, now: NaiveDateTime) -> bool {
    n.is_some_and(|n| !n.ours() && n.minutes_since_seen(now) < STALE_MINUTES)
}

/// A note left by a computer that stopped (crashed or went to sleep) with the budget open.
pub fn stale(n: Option<&InUseNote>, now: NaiveDateTime) -> bool {
    n.is_some_and(|n| !n.ours() && n.minutes_since_seen(now) >= STALE_MINUTES)
}

pub fn computer_name() -> String {
    std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_default()
}

/// Writes (or refreshes) our note. Quietly does nothing where the folder can't be written.
pub fn claim(budget_path: &Path, name: &str, opened: &str) {
    let n = InUseNote {
        name: Some(name.to_owned()),
        computer: Some(computer_name()),
        opened: Some(opened.to_owned()),
        seen: Some(stamp_now()),
        session: Some(THIS_SESSION.clone()),
    };
    if let Ok(text) = serde_json::to_string_pretty(&n) {
        let _ = std::fs::write(note_path(budget_path), text);
    }
}

/// Removes our note when we close the budget (never someone else's).
pub fn release(budget_path: &Path) {
    if read(budget_path).is_some_and(|n| n.ours()) {
        let _ = std::fs::remove_file(note_path(budget_path));
    }
}

/// The name to show for this computer: the one in Settings, or the Windows account's.
pub fn my_name(app: &storage::AppSettings) -> String {
    match app.your_name.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
        Some(n) => n.to_owned(),
        None => std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default(),
    }
}

// ---------------------------------------------------------------------- Dropbox conflicted copies

/// Something in a conflicted copy that the budget doesn't have, or has differently.
#[derive(Clone, Debug)]
pub struct MergeItem {
    /// transaction, bill, account, goal
    pub kind: &'static str,
    pub id: String,
    /// In both, but different (otherwise only in the copy).
    pub changed: bool,
    /// The choice: take the copy's (for new ones: add it).
    pub use_copy: bool,
    /// How it's spoken and shown.
    pub said: String,
}

/// Dropbox's conflicted copies of a budget: "Home (Pat's conflicted copy 2026-11-25).moneygrove", oldest first.
pub fn find_conflicts(budget_path: &Path) -> Vec<PathBuf> {
    let (Some(dir), Some(name)) = (budget_path.parent(), budget_path.file_stem().and_then(|n| n.to_str())) else { return Vec::new() };
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let start = format!("{name} (").to_lowercase();
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = entries
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let file = e.file_name().to_string_lossy().into_owned();
            let lower = file.to_lowercase();
            (lower.starts_with(&start) && lower.ends_with(storage::EXTENSION) && lower.contains("conflicted copy"))
                .then(|| (e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), e.path()))
        })
        .collect();
    found.sort_by_key(|(t, _)| *t);
    found.into_iter().map(|(_, p)| p).collect()
}

/// Who made a conflicted copy, from its name ("Pat's conflicted copy" gives "Pat"), or None.
pub fn who(copy_path: &Path) -> Option<String> {
    let n = copy_path.file_stem()?.to_str()?;
    let open = n.rfind('(')?;
    let at = n.to_lowercase().find("'s conflicted copy")?;
    (at > open).then(|| n[open + 1..at].trim().to_owned())
}

fn same<T: Serialize>(a: &T, b: &T) -> bool {
    serde_json::to_string(a).ok() == serde_json::to_string(b).ok()
}

/// What the copy has that the budget doesn't, or has differently.
pub fn compare(budget: &Budget, copy: &Budget) -> Vec<MergeItem> {
    let mut items = Vec::new();
    let item = |kind, id: &str, changed, use_copy, said| MergeItem { kind, id: id.to_owned(), changed, use_copy, said };
    for a in &copy.accounts {
        match budget.find_account(Some(&a.id)) {
            None => items.push(item("account", &a.id, false, true, s::merge_new_account(a))),
            Some(mine) if !same(mine, a) => items.push(item("account", &a.id, true, false, s::merge_changed_account(a))),
            _ => {}
        }
    }
    for t in &copy.transactions {
        match budget.find_txn(Some(&t.id)) {
            // An interest charge or the other half of a transfer comes with its transaction, not on its own.
            None => items.push(item("transaction", &t.id, false, true, s::merge_new_txn(copy, t))),
            Some(mine) if !same(mine, t) => {
                let copy_newer = t.changed_at.as_deref().unwrap_or("") > mine.changed_at.as_deref().unwrap_or("");
                items.push(item("transaction", &t.id, true, copy_newer, s::merge_changed_txn(t, mine)));
            }
            _ => {}
        }
    }
    for r in &copy.recurring {
        match budget.find_recurring(Some(&r.id)) {
            None => items.push(item("bill", &r.id, false, true, s::merge_new_rec(r))),
            Some(mine) if !same(mine, r) => items.push(item("bill", &r.id, true, false, s::merge_changed_rec(r))),
            _ => {}
        }
    }
    for g in &copy.goals {
        match budget.goals.iter().find(|x| x.id == g.id) {
            None => items.push(item("goal", &g.id, false, true, s::merge_new_goal(g))),
            Some(mine) if !same(mine, g) => items.push(item("goal", &g.id, true, false, s::merge_changed_goal(g))),
            _ => {}
        }
    }
    items
}

/// Puts the chosen items from the copy into the budget. How many were taken.
pub fn apply(budget: &mut Budget, copy: &Budget, items: &[MergeItem]) -> usize {
    let mut n = 0;
    for it in items.iter().filter(|i| i.use_copy) {
        match it.kind {
            "account" => {
                if let Some(a) = copy.accounts.iter().find(|a| a.id == it.id) {
                    budget.accounts.retain(|x| x.id != it.id);
                    budget.accounts.push(a.clone());
                }
            }
            "transaction" => {
                if let Some(t) = copy.transactions.iter().find(|t| t.id == it.id) {
                    budget.transactions.retain(|x| x.id != it.id);
                    budget.transactions.push(t.clone());
                    // The copy's money put in baskets from it comes along.
                    for f in copy.basket_fills.iter().filter(|f| f.txn_id.as_deref() == Some(it.id.as_str())) {
                        if !budget.basket_fills.iter().any(|x| x.txn_id == f.txn_id && x.basket == f.basket && x.month == f.month) {
                            budget.basket_fills.push(f.clone());
                        }
                    }
                }
            }
            "bill" => {
                if let Some(r) = copy.recurring.iter().find(|r| r.id == it.id) {
                    budget.recurring.retain(|x| x.id != it.id);
                    budget.recurring.push(r.clone());
                }
            }
            "goal" => {
                if let Some(g) = copy.goals.iter().find(|g| g.id == it.id) {
                    budget.goals.retain(|x| x.id != it.id);
                    budget.goals.push(g.clone());
                }
            }
            _ => continue,
        }
        n += 1;
    }
    // Categories and baskets the copy has that the budget doesn't.
    for c in &copy.categories {
        if !budget.categories.iter().any(|x| x.name.to_lowercase() == c.name.to_lowercase()) {
            budget.categories.push(c.clone());
        }
    }
    budget.fix_up();
    n
}
