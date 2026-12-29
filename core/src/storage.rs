//! Files: the budget file, backups and the app's own settings. The budget file is plain indented JSON.
//! Saving writes a temporary file first and then swaps it in, so a power cut while saving never leaves a
//! half-written budget.

use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::{
    lock::{self, LockKey},
    model::{Budget, CURRENT_FORMAT_VERSION},
    s,
    serde_util::or_default,
};

pub const EXTENSION: &str = ".moneygrove";
pub const BACKUPS_TO_KEEP: usize = 10;

#[derive(Debug)]
pub enum OpenError {
    /// Asked for a password and given none (Cancel).
    Cancelled,
    /// The words to show.
    Problem(String),
}

pub mod txn_sorts {
    pub const DATE: &str = "date";
    pub const PAYEE: &str = "payee";
    pub const AMOUNT: &str = "amount";
    pub const CATEGORY: &str = "category";
    pub const STATUS: &str = "status";
    pub const ALL: [&str; 5] = [DATE, PAYEE, AMOUNT, CATEGORY, STATUS];
}

pub mod account_sorts {
    pub const MINE: &str = "mine";
    pub const NAME: &str = "name";
    pub const BALANCE: &str = "balance";
    pub const TYPE: &str = "type";
    pub const ALL: [&str; 4] = [MINE, NAME, BALANCE, TYPE];
}

pub mod voice_modes {
    pub const SCREEN_READER: &str = "";
    pub const OWN: &str = "own";
    pub const AUTO: &str = "auto";
    pub const ALL: [&str; 3] = [SCREEN_READER, OWN, AUTO];
}

pub const STARTUP_NOTHING: &str = "nothing";
pub const STARTUP_LAST: &str = "last";

/// The app's own settings (not part of any budget): %APPDATA%\Money Grove\settings.json, shared with the C# Money Grove.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct AppSettings {
    pub first_run_done: bool,
    pub data_folder: Option<String>,
    #[serde(deserialize_with = "or_default")]
    pub recent: Vec<String>,
    pub startup: Option<String>,
    pub last_budget: Option<String>,
    pub check_updates_at_start: bool,
    pub skipped_version: Option<String>,
    pub update_feed_url: Option<String>,
    pub last_version: Option<String>,
    pub sounds_muted: bool,
    pub alt_sounds: bool,
    #[serde(deserialize_with = "or_default")]
    pub sounds_off: Vec<String>,
    pub last_import_folder: Option<String>,
    pub report_summary_auto: bool,
    pub pictures_off: bool,
    pub pictures_silent: bool,
    pub motion_off: bool,
    pub bird_off: bool,
    pub tree_numbers_only: bool,
    pub bird_name: Option<String>,
    pub larger_pictures: bool,
    /// Dark colors: empty follows Windows, "dark" always, "light" never.
    pub dark_mode: Option<String>,
    pub allow_many_copies: bool,
    pub txn_sort: Option<String>,
    pub txn_sort_reversed: bool,
    pub account_sort: Option<String>,
    pub account_sort_reversed: bool,
    #[serde(deserialize_with = "or_default")]
    pub register_columns: Vec<String>,
    /// Read each list row as one line (all its columns together), instead of in separate columns.
    pub rows_on_one_line: bool,
    /// When a sound plays: say everything (empty), "brief", or the sound only ("none").
    pub sound_words: Option<String>,
    /// Each sound's volume, as "money-in=150" (percent).
    #[serde(deserialize_with = "or_default")]
    pub sound_volumes: Vec<String>,
    /// Speak with: the screen reader (empty), Money Grove's own voice ("own"), or "auto".
    pub voice_mode: Option<String>,
    pub voice_name: Option<String>,
    pub voice_rate: i32,
    pub voice_volume: i32,
    pub backup_voice_name: Option<String>,
    /// On this computer only, by budget id: password hints ("id=hint") and remembered passwords ("id=protected").
    #[serde(deserialize_with = "or_default")]
    pub password_hints: Vec<String>,
    #[serde(deserialize_with = "or_default")]
    pub saved_passwords: Vec<String>,
    pub your_name: Option<String>,
    /// Each budget's style on this computer ("id=baskets").
    #[serde(deserialize_with = "or_default")]
    pub style_by_budget: Vec<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        AppSettings {
            first_run_done: false,
            data_folder: None,
            recent: Vec::new(),
            startup: Some(STARTUP_NOTHING.into()),
            last_budget: None,
            check_updates_at_start: false,
            skipped_version: None,
            update_feed_url: None,
            last_version: None,
            sounds_muted: false,
            alt_sounds: false,
            sounds_off: Vec::new(),
            last_import_folder: None,
            report_summary_auto: false,
            pictures_off: false,
            pictures_silent: false,
            motion_off: false,
            bird_off: false,
            tree_numbers_only: false,
            bird_name: None,
            larger_pictures: false,
            dark_mode: None,
            allow_many_copies: false,
            txn_sort: None,
            txn_sort_reversed: false,
            account_sort: None,
            account_sort_reversed: false,
            register_columns: Vec::new(),
            rows_on_one_line: false,
            sound_words: None,
            sound_volumes: Vec::new(),
            voice_mode: None,
            voice_name: None,
            voice_rate: 0,
            voice_volume: 100,
            backup_voice_name: None,
            password_hints: Vec::new(),
            saved_passwords: Vec::new(),
            your_name: None,
            style_by_budget: Vec::new(),
        }
    }
}

impl AppSettings {
    pub fn local_get(list: &[String], id: &str) -> Option<String> {
        if id.is_empty() {
            return None;
        }
        let start = format!("{id}=");
        list.iter().find(|x| x.starts_with(&start)).map(|l| l[start.len()..].to_owned())
    }

    pub fn local_set(list: &mut Vec<String>, id: &str, value: Option<&str>) {
        if id.is_empty() {
            return;
        }
        let start = format!("{id}=");
        list.retain(|x| !x.starts_with(&start));
        if let Some(v) = value.filter(|v| !v.is_empty()) {
            list.push(format!("{start}{v}"));
        }
    }

    pub fn volume_of(&self, sound: &str) -> i32 {
        for v in &self.sound_volumes {
            if let Some((name, pct)) = v.split_once('=')
                && name == sound
                && let Ok(p) = pct.parse::<i32>()
            {
                return p.clamp(0, 400);
            }
        }
        100
    }

    pub fn set_volume(&mut self, sound: &str, percent: i32) {
        let start = format!("{sound}=");
        self.sound_volumes.retain(|v| !v.starts_with(&start));
        if percent != 100 {
            self.sound_volumes.push(format!("{start}{percent}"));
        }
    }

    pub fn fix_up(&mut self) {
        if !voice_modes::ALL.contains(&self.voice_mode.as_deref().unwrap_or("")) {
            self.voice_mode = Some(voice_modes::SCREEN_READER.into());
        }
        if self.voice_volume <= 0 || self.voice_volume > 100 {
            self.voice_volume = 100;
        }
        self.voice_rate = self.voice_rate.clamp(-10, 10);
        if !txn_sorts::ALL.contains(&self.txn_sort.as_deref().unwrap_or("-")) {
            self.txn_sort = Some(txn_sorts::DATE.into());
        }
        if !account_sorts::ALL.contains(&self.account_sort.as_deref().unwrap_or("-")) {
            self.account_sort = Some(account_sorts::MINE.into());
        }
        if self.startup.as_deref() != Some(STARTUP_LAST) {
            self.startup = Some(STARTUP_NOTHING.into());
        }
    }

    pub fn remember_recent(&mut self, path: &str) {
        self.recent.retain(|p| !p.eq_ignore_ascii_case(path));
        self.recent.insert(0, path.to_owned());
        self.recent.truncate(8);
        self.last_budget = Some(path.to_owned());
    }

    pub fn voice_mode(&self) -> &str {
        self.voice_mode.as_deref().unwrap_or("")
    }
}

/// The budget as the C# Money Grove writes it: indented JSON.
pub fn serialize<T: Serialize>(value: &T) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default()
}

pub fn deserialize_budget(json: &str) -> Option<Budget> {
    serde_json::from_str::<Budget>(json.trim_start_matches('\u{feff}')).ok()
}

/// Opens a budget. A locked one is opened with the key given (when it fits), or a password asked for: `ask`
/// is given the budget's id and how many tries have failed, and returns the password, or None to give up.
pub fn load_budget(path: &Path, mut ask: Option<&mut dyn FnMut(&str, u32) -> Option<String>>, try_first: Option<&LockKey>) -> Result<(Budget, Option<LockKey>), OpenError> {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if !path.exists() {
        return Err(OpenError::Problem(s::file_missing(&path.to_string_lossy())));
    }
    let data = fs::read(path).map_err(|_| OpenError::Problem(s::file_unreadable(&name)))?;
    let (text, key) = if lock::is_locked(&data) {
        match try_first.filter(|k| lock::fits(&data, k)) {
            Some(k) => (lock::open(&data, k).map_err(|_| OpenError::Problem(s::file_unreadable(&name)))?, Some(k.clone())),
            None => {
                let Some(ask) = ask.as_mut() else { return Err(OpenError::Problem(s::file_locked(&name))) };
                let id = lock::budget_id(&data).unwrap_or_default();
                let mut attempt = 0;
                loop {
                    let Some(pw) = ask(&id, attempt) else { return Err(OpenError::Cancelled) };
                    if let Ok(k) = lock::key_for(&data, &pw)
                        && let Ok(t) = lock::open(&data, &k)
                    {
                        break (t, Some(k));
                    }
                    attempt += 1;
                }
            }
        }
    } else {
        (String::from_utf8_lossy(&data).trim_start_matches('\u{feff}').to_owned(), None)
    };
    let mut b = deserialize_budget(&text).ok_or_else(|| OpenError::Problem(s::file_unreadable(&name)))?;
    if b.format_version > CURRENT_FORMAT_VERSION {
        return Err(OpenError::Problem(s::FILE_TOO_NEW.into()));
    }
    b.fix_up();
    Ok((b, key))
}

/// Saves the budget, locked with the key when there is one.
pub fn save_budget(path: &Path, b: &Budget, key: Option<&LockKey>) -> std::io::Result<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".saving");
    let tmp = PathBuf::from(tmp);
    let text = serialize(b);
    let bytes = match key {
        None => text.into_bytes(),
        Some(k) => lock::seal(&text, k, b.id.as_deref()),
    };
    fs::write(&tmp, bytes)?;
    // Rename over the old file: on Windows this replaces it in one step.
    fs::rename(&tmp, path)
}

pub fn backup_folder(budget_path: &Path) -> PathBuf {
    budget_path.parent().unwrap_or(Path::new("")).join("Backups")
}

fn stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Copies the saved budget into the Backups folder and keeps the newest few.
pub fn make_backup(budget_path: &Path) -> std::io::Result<Option<PathBuf>> {
    if !budget_path.exists() {
        return Ok(None);
    }
    let folder = backup_folder(budget_path);
    fs::create_dir_all(&folder)?;
    let target = folder.join(format!("{} {}{EXTENSION}", stem(budget_path), Local::now().format("%Y-%m-%d %H-%M-%S")));
    fs::copy(budget_path, &target)?;
    for old in list_backups(budget_path).into_iter().skip(BACKUPS_TO_KEEP) {
        let _ = fs::remove_file(old);
    }
    Ok(Some(target))
}

/// Backups of this budget, newest first.
pub fn list_backups(budget_path: &Path) -> Vec<PathBuf> {
    let folder = backup_folder(budget_path);
    let prefix = format!("{} ", stem(budget_path));
    let Ok(dir) = fs::read_dir(&folder) else { return Vec::new() };
    let mut found: Vec<(SystemTime, PathBuf)> = dir
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with(&prefix) && n.to_lowercase().ends_with(EXTENSION)
        })
        .map(|e| (e.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH), e.path()))
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|f| f.1).collect()
}

/// After the password is set, changed or removed: the backups get the same lock (or none). Returns how
/// many couldn't be changed (locked with an even older password).
pub fn relock_backups(budget_path: &Path, old_key: Option<&LockKey>, new_key: Option<&LockKey>, budget_id: &str) -> usize {
    let mut skipped = 0;
    for f in list_backups(budget_path) {
        let result = (|| -> Result<bool, ()> {
            let data = fs::read(&f).map_err(|_| ())?;
            let text = if lock::is_locked(&data) {
                if let Some(k) = old_key.filter(|k| lock::fits(&data, k)) {
                    lock::open(&data, k).map_err(|_| ())?
                } else if new_key.is_some_and(|k| lock::fits(&data, k)) {
                    return Ok(true);
                } else {
                    return Err(());
                }
            } else {
                String::from_utf8_lossy(&data).trim_start_matches('\u{feff}').to_owned()
            };
            let stamp = fs::metadata(&f).and_then(|m| m.modified()).ok();
            let bytes = match new_key {
                None => text.into_bytes(),
                Some(k) => lock::seal(&text, k, Some(budget_id)),
            };
            fs::write(&f, bytes).map_err(|_| ())?;
            if let Some(t) = stamp
                && let Ok(file) = fs::File::options().write(true).open(&f)
            {
                let _ = file.set_modified(t);
            }
            Ok(true)
        })();
        if result.is_err() {
            skipped += 1;
        }
    }
    skipped
}

// ----- app settings -----

static APP_FOLDER_NAME: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// A preview keeps its settings (and practice budget) in a folder of its own, so it never changes what the
/// installed Money Grove uses. Call before anything reads settings.
pub fn use_app_folder_name(name: &str) {
    let _ = APP_FOLDER_NAME.set(name.to_owned());
}

pub fn app_folder() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(APP_FOLDER_NAME.get().map_or("Money Grove", String::as_str))
}

fn app_settings_path() -> PathBuf {
    app_folder().join("settings.json")
}

pub fn load_app_settings() -> AppSettings {
    let mut s = fs::read_to_string(app_settings_path())
        .ok()
        .and_then(|t| serde_json::from_str::<AppSettings>(t.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default();
    s.fix_up();
    s
}

pub fn save_app_settings(s: &AppSettings) {
    let _ = fs::create_dir_all(app_folder());
    let _ = fs::write(app_settings_path(), serialize(s));
}

pub fn default_data_folder() -> PathBuf {
    let docs = std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("Documents")).unwrap_or_else(|| PathBuf::from("."));
    docs.join("Money Grove")
}

// ----- an open budget: autosave and undo -----

/// An open budget: the data, where it lives, autosave and undo.
pub struct BudgetSession {
    pub budget: Budget,
    pub path: PathBuf,
    pub last_error: Option<String>,
    /// The password key while a locked budget is open.
    pub key: Option<LockKey>,
    undo: Vec<(String, String)>,
    redo: Vec<(String, String)>,
    /// Who is entering things on this computer (for budgets that note who entered each transaction).
    pub who_am_i: Option<String>,
}

const UNDO_LIMIT: usize = 100;

impl BudgetSession {
    pub fn new(budget: Budget, path: PathBuf) -> Self {
        BudgetSession { budget, path, last_error: None, key: None, undo: Vec::new(), redo: Vec::new(), who_am_i: None }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Makes a change that can be undone, then saves automatically. False when saving failed.
    pub fn change(&mut self, description: &str, action: impl FnOnce(&mut Budget)) -> bool {
        let before = serialize(&self.budget);
        let had: Option<HashSet<String>> = self.budget.settings.note_entered_by.then(|| self.budget.transactions.iter().map(|t| t.id.clone()).collect());
        action(&mut self.budget);
        if let Some(had) = had
            && self.budget.settings.note_entered_by
            && let Some(who) = self.who_am_i.clone()
        {
            for t in self.budget.transactions.iter_mut().filter(|t| !had.contains(&t.id) && t.entered_by.as_deref().unwrap_or("").is_empty()) {
                t.entered_by = Some(who.clone());
            }
        }
        self.undo.push((description.to_owned(), before));
        if self.undo.len() > UNDO_LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.save()
    }

    /// Undoes the last change; its description, or None when there's nothing to undo.
    pub fn undo(&mut self) -> Option<String> {
        let (what, json) = self.undo.pop()?;
        self.redo.push((what.clone(), serialize(&self.budget)));
        self.restore(&json);
        Some(what)
    }

    pub fn redo(&mut self) -> Option<String> {
        let (what, json) = self.redo.pop()?;
        self.undo.push((what.clone(), serialize(&self.budget)));
        self.restore(&json);
        Some(what)
    }

    fn restore(&mut self, json: &str) {
        if let Some(mut b) = deserialize_budget(json) {
            b.fix_up();
            self.budget = b;
        }
        self.save();
    }

    pub fn save(&mut self) -> bool {
        match save_budget(&self.path, &self.budget, self.key.as_ref()) {
            Ok(()) => {
                self.last_error = None;
                true
            }
            Err(e) => {
                self.last_error = Some(s::save_failed(&e.to_string()));
                false
            }
        }
    }

    /// Ctrl+S: save and make a backup copy.
    pub fn save_with_backup(&mut self) -> bool {
        if !self.save() {
            return false;
        }
        match make_backup(&self.path) {
            Ok(_) => true,
            Err(e) => {
                self.last_error = Some(s::backup_failed(&e.to_string()));
                false
            }
        }
    }

    pub fn replace_with(&mut self, b: Budget) {
        self.undo.clear();
        self.redo.clear();
        self.budget = b;
        self.save();
    }
}
