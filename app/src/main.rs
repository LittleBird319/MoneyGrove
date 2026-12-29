//! Money Grove, a talking budget for Windows: the main window. One list shows Home, an account's
//! transactions, bills and income, baskets or goals; the menus hold every command, and the keys from the
//! C# Money Grove work the same way (plain letters while the list has focus, as there).
#![cfg_attr(windows, windows_subsystem = "windows")]

mod actions;
mod garden_ui;
mod reports_ui;
mod import_ui;
mod setup_ui;
mod own_voice;
mod sounds_ui;
mod password_ui;
mod sharing_ui;
mod net;
mod updates_ui;
mod settings_ui;
mod month_end;
mod view_cmds;
mod baskets_ui;
mod bills_goals;
mod dialogs;
mod forms;
mod list;
mod preview;
mod sounds;
mod speech;
mod winsys;

use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::{Rc, Weak},
};

use moneygrove_core::{
    baskets, model::Budget, s, schedule,
    storage::{self, AppSettings, BudgetSession, OpenError},
    views::{self, GoalTag, HomeKind},
};
use wxdragon::{prelude::*, timer::Timer};

use crate::{
    list::{List, Row},
    sounds::Sound,
    speech::{say, say_after},
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The same settings folder as the C# Money Grove, so 5.0 carries on with its settings.
const SETTINGS_FOLDER: &str = "Money Grove";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Area {
    Home,
    Account,
    Bills,
    Baskets,
    Goals,
    Reports,
    /// A command that works on any screen.
    Anywhere,
}

/// What the list's rows are about, row by row.
pub enum Tags {
    Home(Vec<views::Entry>),
    Ids(Vec<Option<String>>),
    Goals(Vec<GoalTag>),
}

pub struct App {
    pub frame: Frame,
    panel: Panel,
    label: StaticText,
    pub list: List,
    /// The report choices above the list, on the Reports screen.
    pub reports: reports_ui::ReportBar,
    /// The picture beside the list.
    pub garden: garden_ui::Garden,
    pub settings: RefCell<AppSettings>,
    pub session: RefCell<Option<BudgetSession>>,
    pub area: Cell<Area>,
    /// The account shown on the account screen.
    pub account_id: RefCell<Option<String>>,
    /// The month the baskets screen shows ("2026-12").
    pub month: RefCell<String>,
    /// Income that came in during a command, to ask where it goes once the command is done.
    pub pending_fills: RefCell<Vec<String>>,
    pub tags: RefCell<Tags>,
    /// The row to put the user on after the next change.
    pub select_after: RefCell<Option<String>>,
    /// The budget open before the practice budget, to go back to.
    pub before_practice: RefCell<Option<String>>,
    /// A password to remember once it's known to be right: (budget id, password).
    remember: RefCell<Option<(String, String)>>,
    /// Said a moment after something opens, so the screen reader finishes the window title first.
    soon: Timer<Panel>,
    soon_text: RefCell<Option<(String, bool)>>,
    /// How deep in commands we are, so things waiting are said once the outermost one finishes.
    depth: Cell<u32>,
}

// ----- commands, their menus and keys -----

#[derive(Clone, Copy)]
pub struct Key {
    ctrl: bool,
    shift: bool,
    alt: bool,
    code: i32,
}

const fn key(code: i32) -> Key {
    Key { ctrl: false, shift: false, alt: false, code }
}
const fn ctrl(code: i32) -> Key {
    Key { ctrl: true, shift: false, alt: false, code }
}
const fn ctrl_shift(code: i32) -> Key {
    Key { ctrl: true, shift: true, alt: false, code }
}
const fn ctrl_alt(code: i32) -> Key {
    Key { ctrl: true, shift: false, alt: true, code }
}
const fn alt(code: i32) -> Key {
    Key { ctrl: false, shift: false, alt: true, code }
}
const NONE: Option<Key> = None;

impl Key {
    /// As shown in the menu after the command: "Ctrl+Shift+A", "N", "F1".
    fn text(self) -> String {
        let mut t = String::new();
        if self.ctrl {
            t.push_str("Ctrl+");
        }
        if self.alt {
            t.push_str("Alt+");
        }
        if self.shift {
            t.push_str("Shift+");
        }
        t.push_str(&match self.code {
            WXK_RETURN => "Enter".to_owned(),
            WXK_ESCAPE => "Escape".to_owned(),
            WXK_DELETE => "Delete".to_owned(),
            WXK_SPACE => "Space".to_owned(),
            WXK_PAGEUP => "PageUp".to_owned(),
            WXK_PAGEDOWN => "PageDown".to_owned(),
            WXK_UP => "Up".to_owned(),
            WXK_DOWN => "Down".to_owned(),
            c if (WXK_F1..=WXK_F12).contains(&c) => format!("F{}", c - WXK_F1 + 1),
            c => char::from_u32(c as u32).map(|c| c.to_string()).unwrap_or_default(),
        });
        t
    }
}

pub struct Cmd {
    pub id: &'static str,
    menu: &'static str,
    label: &'static str,
    key: Option<Key>,
    area: Area,
    run: fn(&Rc<App>),
    enabled: fn(&App) -> bool,
}

fn always(_: &App) -> bool {
    true
}
fn has_budget(app: &App) -> bool {
    app.session.borrow().is_some()
}
fn has_accounts(app: &App) -> bool {
    app.with_budget(|b| b.open_accounts().next().is_some()).unwrap_or(false)
}
fn on_txn(app: &App) -> bool {
    app.area.get() == Area::Account && app.selected_id().is_some()
}
fn not_home(app: &App) -> bool {
    app.area.get() != Area::Home
}
fn is_practice(app: &App) -> bool {
    app.with_budget(|b| b.is_practice).unwrap_or(false)
}
fn not_practice(app: &App) -> bool {
    !is_practice(app)
}
fn has_context_account(app: &App) -> bool {
    app.context_account(false).is_some()
}
fn has_context_bill(app: &App) -> bool {
    app.context_recurring().is_some()
}
fn goal_selected(app: &App) -> bool {
    app.area.get() == Area::Goals && matches!(app.goal_selected(), Some(GoalTag::Goal(_)))
}

fn bill_selected(app: &App) -> bool {
    app.area.get() == Area::Bills && app.selected_id().is_some()
}
fn can_undo(app: &App) -> bool {
    app.session.borrow().as_ref().is_some_and(BudgetSession::can_undo)
}
fn can_redo(app: &App) -> bool {
    app.session.borrow().as_ref().is_some_and(BudgetSession::can_redo)
}
fn can_move_account(app: &App) -> bool {
    has_budget(app) && app.area.get() == Area::Home && app.home_selected().is_some_and(|e| e.kind == HomeKind::Account)
}
fn on_baskets(app: &App) -> bool {
    app.area.get() == Area::Baskets
}

pub const MENUS: [&str; 11] =
    [s::MENU_FILE, s::MENU_EDIT, s::MENU_ACCOUNTS, s::MENU_TRANSACTIONS, s::MENU_BILLS, s::MENU_BASKETS, s::MENU_GOALS, s::MENU_REPORTS, s::MENU_VIEW, s::MENU_SPEAK, s::MENU_HELP_TOP];
const SOUNDS_MENU: &str = s::MENU_SOUNDS;

macro_rules! cmd {
    ($id:literal, $menu:expr, $label:expr, $key:expr, $area:ident, $run:expr) => {
        cmd!($id, $menu, $label, $key, $area, $run, always)
    };
    ($id:literal, $menu:expr, $label:expr, $key:expr, $area:ident, $run:expr, $enabled:expr) => {
        Cmd { id: $id, menu: $menu, label: $label, key: $key, area: Area::$area, run: $run, enabled: $enabled }
    };
}

pub fn commands() -> Vec<Cmd> {
    use s::*;
    vec![
        // File
        cmd!("newbudget", MENU_FILE, MENU_NEW_BUDGET, NONE, Anywhere, |a| a.new_budget()),
        cmd!("openbudget", MENU_FILE, MENU_OPEN_BUDGET, Some(ctrl('O' as i32)), Anywhere, |a| a.open_budget_dialog()),
        cmd!("save", MENU_FILE, MENU_SAVE, Some(ctrl('S' as i32)), Anywhere, |a| a.save_and_backup(), has_budget),
        cmd!("restore", MENU_FILE, MENU_RESTORE, NONE, Anywhere, |a| a.restore_backup(), has_budget),
        cmd!("practice", MENU_FILE, MENU_PRACTICE, NONE, Anywhere, |a| a.open_practice(), not_practice),
        cmd!("leavepractice", MENU_FILE, MENU_LEAVE_PRACTICE, NONE, Anywhere, |a| a.leave_practice(), is_practice),
        cmd!("restartpractice", MENU_FILE, MENU_RESTART_PRACTICE, NONE, Anywhere, |a| a.restart_practice(), is_practice),
        cmd!("settings", MENU_FILE, MENU_SETTINGS, Some(ctrl_shift('S' as i32)), Anywhere, |a| a.open_settings()),
        cmd!("setup", MENU_FILE, MENU_SETUP, NONE, Anywhere, |a| a.run_setup_assistant(), has_budget),
        cmd!("password", MENU_FILE, MENU_PASSWORD, NONE, Anywhere, |a| a.manage_password(), |a| has_budget(a) && not_practice(a)),
        cmd!("startup", MENU_FILE, MENU_OPEN_AT_STARTUP, NONE, Anywhere, |a| a.toggle_startup()),
        cmd!("closebudget", MENU_FILE, MENU_CLOSE_BUDGET, NONE, Anywhere, |a| a.close_budget(), has_budget),
        cmd!("exit", MENU_FILE, MENU_EXIT, NONE, Anywhere, |a| {
            a.frame.close(false);
        }),
        // Edit
        cmd!("undo", MENU_EDIT, MENU_UNDO, Some(ctrl('Z' as i32)), Anywhere, |a| a.undo(), can_undo),
        cmd!("redo", MENU_EDIT, MENU_REDO, Some(ctrl('Y' as i32)), Anywhere, |a| a.redo(), can_redo),
        // Accounts
        cmd!("open", MENU_ACCOUNTS, MENU_OPEN, Some(key(WXK_RETURN)), Home, |a| a.open_selected(), |a| a.area.get() == Area::Home),
        cmd!("home", MENU_ACCOUNTS, MENU_BACK_HOME, Some(key(WXK_ESCAPE)), Anywhere, |a| a.back_home(), not_home),
        cmd!("addaccount", MENU_ACCOUNTS, MENU_ADD_ACCOUNT, Some(ctrl_shift('A' as i32)), Anywhere, |a| a.add_account_ask(), has_budget),
        cmd!("editaccount", MENU_ACCOUNTS, MENU_EDIT_ACCOUNT, Some(alt(WXK_RETURN)), Anywhere, |a| a.edit_account(), has_context_account),
        cmd!("closeaccount", MENU_ACCOUNTS, MENU_CLOSE_ACCOUNT, NONE, Anywhere, |a| a.close_account(), has_context_account),
        cmd!("closedaccounts", MENU_ACCOUNTS, MENU_CLOSED_ACCOUNTS, NONE, Anywhere, |a| a.closed_accounts(), has_budget),
        cmd!("accountup", MENU_ACCOUNTS, MENU_ACCOUNT_UP, Some(ctrl_shift(WXK_UP)), Home, |a| a.move_account(-1), can_move_account),
        cmd!("accountdown", MENU_ACCOUNTS, MENU_ACCOUNT_DOWN, Some(ctrl_shift(WXK_DOWN)), Home, |a| a.move_account(1), can_move_account),
        cmd!("deleteaccount", MENU_ACCOUNTS, MENU_DELETE_ACCOUNT, NONE, Anywhere, |a| a.delete_account(), |a| a.with_budget(|b| !b.accounts.is_empty()).unwrap_or(false)),
        // Transactions
        cmd!("new", MENU_TRANSACTIONS, MENU_NEW_TXN, Some(key('N' as i32)), Anywhere, |a| a.new_transaction(), has_accounts),
        cmd!("edit", MENU_TRANSACTIONS, MENU_EDIT_TXN, Some(key(WXK_RETURN)), Account, |a| a.edit_transaction(), on_txn),
        cmd!("clear", MENU_TRANSACTIONS, MENU_CLEAR, Some(key(WXK_SPACE)), Account, |a| a.toggle_cleared(), on_txn),
        cmd!("delete", MENU_TRANSACTIONS, MENU_DELETE, Some(key(WXK_DELETE)), Account, |a| a.delete_transaction(), on_txn),
        cmd!("details", MENU_TRANSACTIONS, MENU_DETAILS, Some(key('D' as i32)), Anywhere, |a| a.speak_details(), has_budget),
        cmd!("import", MENU_TRANSACTIONS, MENU_IMPORT, Some(ctrl('I' as i32)), Anywhere, |a| { a.import_statement(false); }, has_budget),
        cmd!("find", MENU_TRANSACTIONS, MENU_FIND_TXNS, Some(ctrl('F' as i32)), Anywhere, |a| a.find_transactions(), |a| a.with_budget(|b| !b.transactions.is_empty()).unwrap_or(false)),
        cmd!("makerepeat", MENU_TRANSACTIONS, MENU_MAKE_REPEAT, NONE, Account, |a| a.make_repeat_cmd(), on_txn),
        // Bills
        cmd!("bills", MENU_BILLS, MENU_BILLS_SCREEN, Some(key('B' as i32)), Anywhere, |a| a.show_bills(None), |a| has_budget(a) && a.area.get() != Area::Bills),
        cmd!("newrec", MENU_BILLS, MENU_NEW_REC, Some(key('N' as i32)), Bills, |a| a.new_recurring_cmd(), has_accounts),
        cmd!("editrec", MENU_BILLS, MENU_EDIT_REC, Some(key(WXK_RETURN)), Bills, |a| a.edit_recurring_cmd(), bill_selected),
        cmd!("paid", MENU_BILLS, MENU_MARK_PAID, Some(key('P' as i32)), Anywhere, |a| a.mark_paid(), has_context_bill),
        cmd!("skip", MENU_BILLS, MENU_SKIP, Some(key('K' as i32)), Anywhere, |a| a.skip_once(), has_context_bill),
        cmd!("billclear", MENU_BILLS, MENU_BILL_CLEAR, Some(key(WXK_SPACE)), Bills, |a| a.toggle_bill_cleared(), bill_selected),
        cmd!("postpone", MENU_BILLS, MENU_POSTPONE, Some(key('L' as i32)), Anywhere, |a| a.postpone_once(), has_context_bill),
        cmd!("pause", MENU_BILLS, MENU_PAUSE, NONE, Anywhere, |a| a.pause_or_resume(), has_context_bill),
        cmd!("endrec", MENU_BILLS, MENU_END_REC, Some(key(WXK_DELETE)), Bills, |a| a.end_recurring(), bill_selected),
        cmd!("dismissnote", MENU_BILLS, MENU_DISMISS_NOTE, Some(key(WXK_DELETE)), Home, |a| a.dismiss_bills_note(), |a| a.home_selected().is_some_and(|e| e.kind == HomeKind::BillsNote)),
        // Baskets
        cmd!("baskets", MENU_BASKETS, MENU_BASKETS_SCREEN, Some(key('F' as i32)), Anywhere, |a| a.show_baskets(None, baskets::this_month()), |a| has_budget(a) && a.area.get() != Area::Baskets),
        cmd!("setamount", MENU_BASKETS, MENU_SET_AMOUNT, Some(key(WXK_RETURN)), Baskets, |a| a.set_basket_amount(), |a| a.area.get() == Area::Baskets && a.selected_basket_name().is_some() && a.with_budget(baskets::uses_plans).unwrap_or(false)),
        cmd!("fillbaskets", MENU_BASKETS, MENU_FILL_BASKETS, Some(ctrl_shift('F' as i32)), Anywhere, |a| a.fill_baskets_cmd(), |a| a.can_fill_baskets()),
        cmd!("movebasket", MENU_BASKETS, MENU_MOVE_BASKET, Some(key('M' as i32)), Baskets, |a| a.move_basket_cmd(), |a| a.area.get() == Area::Baskets && a.with_budget(baskets::uses_plans).unwrap_or(false)),
        cmd!("basketup", MENU_BASKETS, MENU_BASKET_UP, Some(ctrl_shift(WXK_UP)), Baskets, |a| a.move_basket_in_order(-1), |a| a.can_move_basket()),
        cmd!("basketdown", MENU_BASKETS, MENU_BASKET_DOWN, Some(ctrl_shift(WXK_DOWN)), Baskets, |a| a.move_basket_in_order(1), |a| a.can_move_basket()),
        cmd!("prevmonth", MENU_BASKETS, MENU_PREV_MONTH, Some(key(WXK_PAGEUP)), Baskets, |a| a.change_month(-1), on_baskets),
        cmd!("nextmonth", MENU_BASKETS, MENU_NEXT_MONTH, Some(key(WXK_PAGEDOWN)), Baskets, |a| a.change_month(1), on_baskets),
        // Goals
        cmd!("style", MENU_BASKETS, MENU_STYLE, NONE, Anywhere, |a| a.choose_style(), has_budget),
        cmd!("categories", MENU_BASKETS, MENU_CATEGORIES, NONE, Anywhere, |a| a.manage_categories(), has_budget),
        cmd!("coverfrom", MENU_BASKETS, MENU_COVER_FROM, NONE, Anywhere, |a| a.choose_cover_from(), has_budget),
        cmd!("covernow", MENU_BASKETS, MENU_COVER_NOW, NONE, Anywhere, |a| a.cover_all_now(), has_budget),

        cmd!("goals", MENU_GOALS, MENU_GOALS_SCREEN, Some(key('G' as i32)), Anywhere, |a| a.show_goals(None), |a| has_budget(a) && a.area.get() != Area::Goals),
        cmd!("newgoal", MENU_GOALS, MENU_NEW_GOAL, Some(key('N' as i32)), Goals, |a| a.new_goal_cmd(), has_accounts),
        cmd!("editgoal", MENU_GOALS, MENU_EDIT_GOAL, Some(key(WXK_RETURN)), Goals, |a| a.edit_goal(), goal_selected),
        cmd!("movegoal", MENU_GOALS, MENU_MOVE_GOAL, Some(key('M' as i32)), Goals, |a| a.move_between_goals(), |a| a.area.get() == Area::Goals),
        cmd!("endgoal", MENU_GOALS, MENU_END_GOAL, Some(key(WXK_DELETE)), Goals, |a| a.end_goal(), goal_selected),
        cmd!("calculator", MENU_GOALS, MENU_CALCULATOR, Some(key('X' as i32)), Anywhere, |a| a.open_calculator(), has_budget),
        cmd!("leftovers", MENU_GOALS, MENU_LEFTOVERS, NONE, Anywhere, |a| a.open_leftovers(), |a| a.with_budget(|b| b.open_accounts().next().is_some()).unwrap_or(false)),
        cmd!("skipleftovers", MENU_GOALS, MENU_SKIP_LEFTOVERS, Some(key(WXK_DELETE)), Home, |a| a.skip_leftovers(), |a| a.area.get() == Area::Home && a.home_selected().is_some_and(|e| e.kind == HomeKind::Leftovers)),
        // Speak
        cmd!("total", MENU_SPEAK, MENU_SAY_TOTAL, Some(key('T' as i32)), Anywhere, |a| a.speak_balance(false), has_budget),
        cmd!("cleared", MENU_SPEAK, MENU_SAY_CLEARED, Some(key('C' as i32)), Anywhere, |a| a.speak_balance(true), has_budget),
        cmd!("all", MENU_SPEAK, MENU_SAY_ALL, Some(key('A' as i32)), Anywhere, |a| a.speak_all(), has_budget),
        cmd!("quick", MENU_SPEAK, MENU_QUICK_STATUS, Some(key('Q' as i32)), Anywhere, |a| a.quick_status(), has_budget),
        cmd!("summary", MENU_SPEAK, MENU_SUMMARY, Some(key('S' as i32)), Anywhere, |a| {
            if let Some(t) = a.with_budget(moneygrove_core::ledger::opening_summary) {
                say(&t);
            }
        }, has_budget),
        cmd!("ownvoice", MENU_SPEAK, MENU_OWN_VOICE, Some(ctrl_alt('V' as i32)), Anywhere, |_| own_voice::toggle()),
        cmd!("sayfocus", MENU_SPEAK, MENU_SAY_FOCUS, Some(ctrl_alt('F' as i32)), Anywhere, |_| own_voice::say_focus(), |_| own_voice::active()),
        // View
        cmd!("reports", MENU_REPORTS, MENU_REPORTS_SCREEN, Some(key('R' as i32)), Anywhere, |a| a.show_reports(), |a| has_budget(a) && a.area.get() != Area::Reports),
        cmd!("reportsummary", MENU_REPORTS, MENU_REPORT_SUMMARY, Some(key('S' as i32)), Reports, |a| a.speak_report_summary(), |a| a.area.get() == Area::Reports),
        cmd!("savereport", MENU_REPORTS, MENU_SAVE_REPORT, NONE, Reports, |a| a.save_report(), |a| a.area.get() == Area::Reports),
        cmd!("printreport", MENU_REPORTS, MENU_PRINT_REPORT, NONE, Reports, |a| a.print_report(), |a| a.area.get() == Area::Reports),
        cmd!("autosummary", MENU_REPORTS, MENU_AUTO_SUMMARY, NONE, Anywhere, |a| a.toggle_auto_summary()),
        cmd!("tsort-date", MENU_VIEW, menu_txn_sort("date"), NONE, Anywhere, |a| a.set_txn_sort("date", a.settings.borrow().txn_sort_reversed)),
        cmd!("tsort-payee", MENU_VIEW, menu_txn_sort("payee"), NONE, Anywhere, |a| a.set_txn_sort("payee", a.settings.borrow().txn_sort_reversed)),
        cmd!("tsort-amount", MENU_VIEW, menu_txn_sort("amount"), NONE, Anywhere, |a| a.set_txn_sort("amount", a.settings.borrow().txn_sort_reversed)),
        cmd!("tsort-category", MENU_VIEW, menu_txn_sort("category"), NONE, Anywhere, |a| a.set_txn_sort("category", a.settings.borrow().txn_sort_reversed)),
        cmd!("tsort-status", MENU_VIEW, menu_txn_sort("status"), NONE, Anywhere, |a| a.set_txn_sort("status", a.settings.borrow().txn_sort_reversed)),
        cmd!("tsortreverse", MENU_VIEW, MENU_REVERSE_TXNS, Some(ctrl_shift('R' as i32)), Anywhere, |a| a.reverse_txn_sort()),
        cmd!("asort-mine", MENU_VIEW, menu_account_sort("mine"), NONE, Anywhere, |a| a.set_account_sort("mine", a.settings.borrow().account_sort_reversed)),
        cmd!("asort-name", MENU_VIEW, menu_account_sort("name"), NONE, Anywhere, |a| a.set_account_sort("name", a.settings.borrow().account_sort_reversed)),
        cmd!("asort-balance", MENU_VIEW, menu_account_sort("balance"), NONE, Anywhere, |a| a.set_account_sort("balance", a.settings.borrow().account_sort_reversed)),
        cmd!("asort-type", MENU_VIEW, menu_account_sort("type"), NONE, Anywhere, |a| a.set_account_sort("type", a.settings.borrow().account_sort_reversed)),
        cmd!("asortreverse", MENU_VIEW, MENU_REVERSE_ACCOUNTS, NONE, Anywhere, |a| a.reverse_account_sort()),
        cmd!("columns", MENU_VIEW, MENU_COLUMNS, Some(ctrl_shift('C' as i32)), Anywhere, |a| a.choose_columns()),
        cmd!("onelinerows", MENU_VIEW, preview::MENU_ONE_LINE_ROWS, NONE, Anywhere, |a| a.toggle_one_line_rows()),
        // Sounds
        cmd!("quicksounds", SOUNDS_MENU, MENU_QUICK_SOUNDS, Some(ctrl_alt('S' as i32)), Anywhere, |a| a.quick_sounds()),
        cmd!("soundson", SOUNDS_MENU, MENU_SOUNDS_ON, NONE, Anywhere, |a| a.toggle_sounds()),
        cmd!("altsounds", SOUNDS_MENU, MENU_ALT_SOUNDS, NONE, Anywhere, |a| a.toggle_alt_sounds()),
        cmd!("choosesounds", SOUNDS_MENU, MENU_CHOOSE_SOUNDS, NONE, Anywhere, |a| a.choose_sounds()),
        // Pictures
        cmd!("describepicture", MENU_PICTURES, MENU_DESCRIBE_PICTURE, Some(key('W' as i32)), Anywhere, |a| a.describe_picture(), has_budget),
        cmd!("quickpictures", MENU_PICTURES, MENU_QUICK_PICTURES, Some(ctrl_alt('P' as i32)), Anywhere, |a| a.quick_pictures()),
        cmd!("pictures", MENU_PICTURES, MENU_SHOW_PICTURES, NONE, Anywhere, |a| a.toggle_pictures()),
        cmd!("largerpictures", MENU_PICTURES, MENU_LARGER_PICTURES, NONE, Anywhere, |a| a.toggle_larger_pictures()),
        cmd!("darkmode", MENU_PICTURES, MENU_DARK_MODE, NONE, Anywhere, |a| a.choose_dark_mode()),
        cmd!("speakpictures", MENU_PICTURES, MENU_SPEAK_PICTURES, NONE, Anywhere, |a| a.toggle_speak_pictures()),
        cmd!("motion", MENU_PICTURES, MENU_MOTION, NONE, Anywhere, |a| a.toggle_motion()),
        cmd!("bird", MENU_PICTURES, MENU_BIRD, NONE, Anywhere, |a| a.toggle_bird()),
        cmd!("birdname", MENU_PICTURES, MENU_BIRD_NAME, NONE, Anywhere, |a| a.name_bird()),
        cmd!("treenumbers", MENU_PICTURES, MENU_TREE_NUMBERS, NONE, Anywhere, |a| a.toggle_tree_numbers()),
        cmd!("growing", MENU_PICTURES, MENU_GROWING, NONE, Anywhere, |a| a.toggle_growing(), has_budget),
        cmd!("milestones", MENU_PICTURES, MENU_MILESTONES, NONE, Anywhere, |a| a.edit_milestones(), has_budget),
        cmd!("growthstyle", MENU_PICTURES, MENU_GROWTH_STYLE, NONE, Anywhere, |a| a.toggle_growth_style(), has_budget),
        // Help
        cmd!("help", MENU_HELP_TOP, MENU_HELP, Some(key(WXK_F1)), Anywhere, |a| a.show_help(None)),
        cmd!("readme", MENU_HELP_TOP, MENU_READ_ME, Some(key(WXK_F2)), Anywhere, |a| a.show_read_me()),
        cmd!("whatsnew", MENU_HELP_TOP, MENU_WHATS_NEW, Some(key(WXK_F3)), Anywhere, |a| a.show_help(Some("whats-new"))),
        cmd!("soundcheck", MENU_HELP_TOP, MENU_SOUND_CHECK, NONE, Anywhere, |a| a.sound_check()),
        cmd!("checkupdates", MENU_HELP_TOP, MENU_CHECK_UPDATES, NONE, Anywhere, |a| a.check_for_updates(true), |a| !a.checking_for_updates()),
        cmd!("autoupdates", MENU_HELP_TOP, MENU_CHECK_AT_START, NONE, Anywhere, |a| a.toggle_update_check()),
        cmd!("about", MENU_HELP_TOP, MENU_ABOUT, NONE, Anywhere, |a| dialogs::info(&a.frame, &s::about_text(true))),
    ]
}

thread_local! {
    static COMMANDS: Vec<Cmd> = commands();
    /// The app itself, held for as long as the window is open. Every key, menu and timer reaches it
    /// through a weak link, so without this it would be gone as soon as the window was set up, and
    /// nothing would answer.
    static RUNNING: RefCell<Option<Rc<App>>> = const { RefCell::new(None) };
}

/// The running app, for work queued to run once the current event is done.
fn running() -> Option<Rc<App>> {
    RUNNING.with(|r| r.borrow().clone())
}

const FIRST_COMMAND_ID: i32 = 5000;

fn main() {
    storage::use_app_folder_name(SETTINGS_FOLDER);
    // A log of what the app did (keys, commands, problems), never what's in a budget: kept in the
    // settings folder, with the run before it, for hunting bugs.
    let _ = std::fs::create_dir_all(storage::app_folder());
    let _log = logkeeper::Logkeeper::new(storage::app_folder(), "moneygrove").with_crates(["MoneyGrove", "moneygrove_core", "quiet_list"]).init(logkeeper::Level::Debug);
    tracing::info!("Money Grove {VERSION} starting");
    let args: Vec<String> = std::env::args().collect();
    let open_path = args.iter().skip(1).find(|a| !a.starts_with('/')).cloned();
    match doorbell::ring("MoneyGrove", &[] as &[&str]) {
        Ok(doorbell::Ring::Delivered) => return,
        Ok(doorbell::Ring::First(door)) => door.listen(|_| {}),
        Err(_) => {}
    }
    let _ = wxdragon::main(move |_| App::run(open_path));
}

impl App {
    fn run(open_path: Option<String>) {
        let mut settings = storage::load_app_settings();
        settings.fix_up();
        // Dark colors are chosen before any window opens; a change takes effect the next time the app starts.
        let _ = wxdragon::app::set_appearance(match settings.dark_mode.as_deref() {
            Some("dark") => wxdragon::appearance::Appearance::Dark,
            Some("light") => wxdragon::appearance::Appearance::Light,
            _ => wxdragon::appearance::Appearance::System,
        });
        let frame = Frame::builder().with_title(&s::title(s::SCREEN_HOME, None)).with_size(Size::new(960, 640)).build();
        let panel = Panel::builder(&frame).build();
        let sizer = BoxSizer::builder(Orientation::Vertical).build();
        let label = StaticText::builder(&panel).with_label(s::SCREEN_HOME).build();
        sizer.add(&label, 0, SizerFlag::Left | SizerFlag::Top, 12);
        let reports = reports_ui::ReportBar::new(&panel);
        sizer.add(&reports.panel, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 12);
        reports.panel.show(false);
        let list = List::new(&panel, s::SCREEN_HOME, settings.rows_on_one_line);
        sizer.add(&list.ctrl, 1, SizerFlag::Expand | SizerFlag::All, 12);
        sizer.add(list.quiet(), 1, SizerFlag::Expand | SizerFlag::All, 12);
        // The report, as text to read line by line, in place of the list on the Reports screen.
        let report_label = StaticText::builder(&panel).with_label(s::REPORT_TABLE_NAME).build();
        let report_text = TextCtrl::builder(&panel).with_style(TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly | TextCtrlStyle::DontWrap).build();
        sizer.add(&report_label, 0, SizerFlag::Left | SizerFlag::Right, 12);
        sizer.add(&report_text, 1, SizerFlag::Expand | SizerFlag::All, 12);
        report_label.show(false);
        report_text.show(false);
        let reports = reports.with_text(report_label, report_text);
        // The picture goes to the right of everything else, and is hidden while pictures are off.
        let garden = garden_ui::Garden::new(&panel);
        let row = BoxSizer::builder(Orientation::Horizontal).build();
        row.add_sizer(&sizer, 1, SizerFlag::Expand, 0);
        row.add(&garden.host, 0, SizerFlag::Expand | SizerFlag::Top | SizerFlag::Bottom | SizerFlag::Right, 12);
        panel.set_sizer(row, true);
        let outer = BoxSizer::builder(Orientation::Vertical).build();
        outer.add(&panel, 1, SizerFlag::Expand, 0);
        frame.set_sizer(outer, true);
        let status = frame.create_status_bar(1, 0, -1, "status");
        speech::init(move |text| status.set_status_text(text, 0));
        crate::sounds_ui::apply(&settings);
        let soon = Timer::new(&panel);
        let app = Rc::new(Self {
            frame,
            panel,
            label,
            list,
            reports,
            garden,
            settings: RefCell::new(settings),
            session: RefCell::new(None),
            area: Cell::new(Area::Home),
            account_id: RefCell::new(None),
            month: RefCell::new(baskets::this_month()),
            pending_fills: RefCell::new(Vec::new()),
            tags: RefCell::new(Tags::Ids(Vec::new())),
            select_after: RefCell::new(None),
            before_practice: RefCell::new(None),
            remember: RefCell::new(None),
            soon,
            soon_text: RefCell::new(None),
            depth: Cell::new(0),
        });
        RUNNING.with(|r| *r.borrow_mut() = Some(app.clone()));
        app.build_menu();
        app.wire();
        app.reports.wire();
        app.garden.wire();
        app.start_sharing();
        own_voice::start(&app);
        app.frame.centre();
        app.frame.show(true);
        app.frame.raise();
        sounds::play(Sound::Startup);
        app.startup(open_path);
    }

    fn build_menu(&self) {
        let mut names: Vec<&str> = MENUS.to_vec();
        names.insert(names.len() - 1, SOUNDS_MENU);
        names.insert(names.len() - 1, s::MENU_PICTURES);
        let items: Vec<(i32, &'static str, String, bool)> = COMMANDS.with(|cmds| {
            cmds.iter()
                .enumerate()
                .map(|(i, c)| {
                    // Only Ctrl, Alt and function keys go after a tab, where Windows makes them menu
                    // shortcuts. A plain key (Enter, Space, N) would then be taken by the menu before the
                    // list saw it, and one key can mean different things on different screens, so those
                    // are shown in the name instead and handled by the list.
                    let label = match c.key {
                        Some(k) if k.ctrl || k.alt || (WXK_F1..=WXK_F24).contains(&k.code) => format!("{}\t{}", c.label, k.text()),
                        Some(k) => format!("{} ({})", c.label, k.text()),
                        None => c.label.to_owned(),
                    };
                    (FIRST_COMMAND_ID + i as i32, c.menu, label, matches!(c.id, "startup" | "soundson" | "altsounds" | "onelinerows" | "tsortreverse" | "asortreverse" | "autosummary" | "autoupdates" | "pictures" | "speakpictures" | "motion" | "bird" | "treenumbers" | "largerpictures" | "growthstyle") || c.id.starts_with("tsort-") || c.id.starts_with("asort-"))
                })
                .collect()
        });
        let mut bar = MenuBar::builder();
        for menu_name in names {
            let menu = Menu::builder().build();
            for (id, _, label, check) in items.iter().filter(|(_, m, _, _)| *m == menu_name) {
                menu.append(*id, label, "", if *check { ItemKind::Check } else { ItemKind::Normal });
            }
            bar = bar.append(menu, menu_name);
        }
        self.frame.set_menu_bar(bar.build());
        self.update_checks();
    }

    fn update_enabled(&self) {
        let Some(bar) = self.frame.get_menu_bar() else { return };
        COMMANDS.with(|cmds| {
            for (i, c) in cmds.iter().enumerate() {
                bar.enable_item(FIRST_COMMAND_ID + i as i32, (c.enabled)(self));
            }
        });
    }

    /// The check marks on the menu items that are settings.
    pub fn update_checks(&self) {
        let Some(bar) = self.frame.get_menu_bar() else { return };
        let st = self.settings.borrow();
        COMMANDS.with(|cmds| {
            for (i, c) in cmds.iter().enumerate() {
                let on = match c.id {
                    "startup" => st.startup.as_deref() == Some(storage::STARTUP_LAST),
                    "soundson" => !st.sounds_muted,
                    "altsounds" => st.alt_sounds,
                    "onelinerows" => st.rows_on_one_line,
                    "autosummary" => st.report_summary_auto,
                    "autoupdates" => st.check_updates_at_start,
                    "pictures" => !st.pictures_off,
                    "speakpictures" => !st.pictures_silent,
                    "motion" => !st.motion_off,
                    "bird" => !st.bird_off,
                    "treenumbers" => st.tree_numbers_only,
                    "largerpictures" => st.larger_pictures,
                    "growthstyle" => self.with_budget(|b| b.settings.tree_growth.as_deref() == Some("growth")).unwrap_or(false),
                    id => match self.view_checked(id) {
                        Some(on) => on,
                        None => continue,
                    },
                };
                bar.check_item(FIRST_COMMAND_ID + i as i32, on);
            }
        });
    }

    fn wire(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        let w = || weak.clone();
        self.frame.on_menu({
            let a = w();
            move |event| {
                let i = event.get_id() - FIRST_COMMAND_ID;
                with(&a, |app| {
                    if let Ok(i) = usize::try_from(i) {
                        app.run_command(i, false);
                    }
                });
            }
        });
        // Commands that can't run here are greyed out when a menu opens, as in the C# Money Grove.
        self.frame.on_menu_opened({
            let a = w();
            move |_| with(&a, |app| app.update_enabled())
        });
        // The keys: a command's key works where it belongs. The one-line list sees keys first; for
        // the column list, the window catches them before the list does.
        let on_key = {
            let a = w();
            move |event: &WindowEventData, from_list: bool| -> bool {
                let WindowEventData::Keyboard(k) = event else { return false };
                let pressed = Key { ctrl: k.control_down(), shift: k.shift_down(), alt: k.alt_down(), code: k.get_key_code().unwrap_or(0) };
                let mut handled = false;
                with(&a, |app| handled = app.key_pressed(pressed, from_list));
                handled
            }
        };
        let k = on_key.clone();
        self.list.quiet().on_key_down(move |event| k(event, true));
        let k = on_key.clone();
        self.frame.on_char_hook(move |event| {
            event.skip(false);
            if !k(&event, false) {
                event.skip(true);
            }
        });
        // A double-click (or a screen reader's click) opens what the row is, in either kind of list.
        let activate = {
            let a = w();
            move || {
                with(&a, |app| {
                    let id = match app.area.get() {
                        Area::Home => "open",
                        Area::Account => "edit",
                        _ => return,
                    };
                    app.run_by_id(id);
                });
            }
        };
        let act = activate.clone();
        self.list.ctrl.on_item_activated(move |_| act());
        self.list.quiet().on_activate(activate);
        self.soon.on_tick({
            let a = w();
            move |_| {
                with(&a, |app| {
                    if let Some((text, cue)) = app.soon_text.borrow_mut().take() {
                        if cue {
                            app.opening_cue();
                        }
                        say_after(&text);
                    }
                });
            }
        });
        // A wider or narrower window gives the picture more or less room; drawn again once the size settles.
        self.frame.on_size(|event| {
            event.skip(true);
            wxdragon::call_after(Box::new(|| {
                if let Some(app) = crate::running() {
                    app.update_garden();
                }
            }));
        });
        self.frame.on_close({
            let a = w();
            move |event| {
                with(&a, |app| app.closing());
                // Let go of the app while wxWidgets is still running, so nothing is cleaned up after it.
                let held = RUNNING.with(|r| r.borrow_mut().take());
                drop(held);
                event.skip(true);
            }
        });
    }

    fn key_pressed(self: &Rc<Self>, k: Key, from_list: bool) -> bool {
        let code = match k.code {
            WXK_NUMPAD_ENTER => WXK_RETURN,
            WXK_NUMPAD_DELETE => WXK_DELETE,
            WXK_NUMPAD_PAGEUP => WXK_PAGEUP,
            WXK_NUMPAD_PAGEDOWN => WXK_PAGEDOWN,
            WXK_NUMPAD_UP => WXK_UP,
            WXK_NUMPAD_DOWN => WXK_DOWN,
            c => c,
        };
        let k = Key { code, ..k };
        let list_focused = from_list || self.list.has_focus() || (self.area.get() == Area::Reports && self.reports.text.has_focus());
        let fkey = (WXK_F1..=WXK_F24).contains(&k.code);
        let plain = !k.ctrl && !k.alt && !fkey;
        if plain && !list_focused {
            return false;
        }
        let area = self.area.get();
        let found = COMMANDS.with(|cmds| {
            // A command for this screen wins over one that works anywhere (Enter, Delete, N).
            let matches = |c: &Cmd| c.key.is_some_and(|ck| ck.ctrl == k.ctrl && ck.alt == k.alt && ck.shift == k.shift && ck.code == k.code);
            cmds.iter()
                .position(|c| matches(c) && c.area == area && (c.enabled)(self))
                .or_else(|| cmds.iter().position(|c| matches(c) && c.area == Area::Anywhere && (c.enabled)(self)))
        });
        match found {
            Some(i) => {
                tracing::debug!("key {} runs {}", k.text(), COMMANDS.with(|c| c[i].id));
                // Run it once this key has been dealt with, not inside the key's handler: a form opened from
                // inside it would lose some of its own keys to that busy handler, which wxDragon won't re-enter.
                wxdragon::call_after(Box::new(move || {
                    if let Some(app) = running() {
                        app.run_command(i, true);
                    }
                }));
                true
            }
            None => false,
        }
    }

    fn run_by_id(self: &Rc<Self>, id: &str) {
        if let Some(i) = COMMANDS.with(|c| c.iter().position(|c| c.id == id)) {
            self.run_command(i, false);
        }
    }

    fn run_command(self: &Rc<Self>, i: usize, from_key: bool) {
        let Some((run, enabled, label)) = COMMANDS.with(|c| c.get(i).map(|c| (c.run, c.enabled, c.label))) else { return };
        tracing::debug!("command {} on {:?}, enabled {}", COMMANDS.with(|c| c[i].id), self.area.get(), enabled(self));
        if !enabled(self) {
            say(&preview::not_available(&dialogs::bare(label)));
            return;
        }
        let _ = from_key;
        self.depth.set(self.depth.get() + 1);
        run(self);
        self.depth.set(self.depth.get() - 1);
        if self.depth.get() == 0 {
            speech::flush_after_next();
            if !self.pending_fills.borrow().is_empty() {
                self.depth.set(1);
                self.offer_pending_fills();
                self.depth.set(0);
                speech::flush_after_next();
            }
            self.focus_list();
            // Windows hands the focus back by itself once a form has closed, sometimes to the window rather
            // than the list: put it on the list again after that.
            wxdragon::call_after(Box::new(|| {
                if let Some(app) = running()
                    && app.depth.get() == 0
                {
                    app.focus_list();
                }
            }));
        }
    }



    // ----- the open budget -----

    /// Runs `f` with the open budget, if there is one.
    pub fn with_budget<T>(&self, f: impl FnOnce(&Budget) -> T) -> Option<T> {
        self.session.borrow().as_ref().map(|s| f(&s.budget))
    }

    /// A copy of the open budget, for a window that shows it while it's open.
    pub fn budget_copy(&self) -> Option<Budget> {
        self.with_budget(Clone::clone)
    }

    /// Makes a change that can be undone, saves, and shows it. Celebrates what it brings about.
    pub fn change(&self, description: &str, select_after: Option<String>, action: impl FnOnce(&mut Budget)) {
        if select_after.is_some() {
            *self.select_after.borrow_mut() = select_after;
        }
        let (problem, txns_before) = {
            let mut session = self.session.borrow_mut();
            let Some(session) = session.as_mut() else { return };
            let before = actions::Before::of(&session.budget);
            // Income this change brings in, to ask where it goes once the command is done.
            let txns_before: std::collections::HashSet<String> = session.budget.transactions.iter().map(|t| t.id.clone()).collect();
            let ok = session.change(description, |b| {
                action(b);
                before.celebrate(b, &self.settings.borrow());
            });
            ((!ok).then(|| session.last_error.clone()).flatten(), txns_before)
        };
        self.note_new_income(&txns_before);
        self.garden.set_trouble(self, problem.is_some());
        self.refresh();
        if let Some(p) = problem {
            sounds::play(Sound::SaveFailed);
            dialogs::problem(&self.frame, &p);
        }
    }

    fn startup(self: &Rc<Self>, open_path: Option<String>) {
        s::set_version(VERSION);
        self.install_style_lookup();
        let updated = {
            let mut st = self.settings.borrow_mut();
            let updated = st.first_run_done && st.last_version.as_deref().is_some_and(|v| v != VERSION);
            st.last_version = Some(VERSION.to_owned());
            storage::save_app_settings(&st);
            updated
        };
        self.show_home(None, false);
        if !self.settings.borrow().first_run_done && open_path.is_none() {
            // The very first time: where to keep the files, then setup. Once the window is up.
            wxdragon::call_after(Box::new(|| {
                if let Some(app) = running() {
                    app.first_run();
                }
            }));
            return;
        }
        if let Some(p) = open_path.filter(|p| Path::new(p).exists()) {
            self.open_budget(&p, true);
        } else {
            let (last, at_startup) = {
                let st = self.settings.borrow();
                (st.last_budget.clone(), st.startup.as_deref() == Some(storage::STARTUP_LAST))
            };
            match last.filter(|_| at_startup) {
                Some(l) if Path::new(&l).exists() => {
                    self.open_budget(&l, true);
                }
                Some(l) => self.say_soon(&s::last_budget_missing(&l), false),
                None => self.say_soon(s::WELCOME_BACK_NO_BUDGET, false),
            }
        }
        if updated {
            say_after(&s::updated_to(VERSION));
        }
        if self.settings.borrow().check_updates_at_start {
            self.check_for_updates(false);
        }
        self.focus_list();
    }

    /// Opens a budget file, asking for its password if it has one. False if it didn't open.
    pub fn open_budget(self: &Rc<Self>, path: &str, speak_summary: bool) -> bool {
        let p = PathBuf::from(path);
        // Shared budgets: one person at a time.
        if !self.may_open_shared(&p) {
            return false;
        }
        let name = p.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let saved = {
            let st = self.settings.borrow();
            st.saved_passwords.clone()
        };
        let mut asked: Option<(String, bool)> = None;
        let mut ask = |id: &str, tries: u32| -> Option<String> {
            let remembered = AppSettings::local_get(&saved, id);
            if tries == 0
                && let Some(pw) = remembered.as_deref().and_then(winsys::unprotect)
            {
                return Some(pw);
            }
            // A remembered password that didn't work is out of date, so it's forgotten.
            if tries == 1 && asked.is_none() && remembered.is_some() {
                let mut st = self.settings.borrow_mut();
                AppSettings::local_set(&mut st.saved_passwords, id, None);
                storage::save_app_settings(&st);
            }
            let hint = (tries > 0).then(|| AppSettings::local_get(&self.settings.borrow().password_hints, id)).flatten();
            let (pw, remember) = dialogs::password_to_open(&self.frame, &name, tries > 0 && asked.is_some(), hint.as_deref())?;
            asked = Some((id.to_owned(), remember));
            if remember {
                *self.remember.borrow_mut() = Some((id.to_owned(), pw.clone()));
            }
            Some(pw)
        };
        let (mut b, key) = match storage::load_budget(&p, Some(&mut ask), None) {
            Ok(x) => x,
            Err(OpenError::Cancelled) => return false,
            Err(OpenError::Problem(p)) => {
                dialogs::problem(&self.frame, &p);
                return false;
            }
        };
        if let Some(old) = self.session.borrow_mut().as_mut() {
            old.save_with_backup();
        }
        let mut upgraded = false;
        if b.format_version < moneygrove_core::model::CURRENT_FORMAT_VERSION {
            // A newer Money Grove stores more: keep a copy of the file as it was before saving it the new way.
            if let Err(e) = storage::make_backup(&p) {
                dialogs::problem(&self.frame, &s::backup_failed(&e.to_string()));
                return false;
            }
            b.format_version = moneygrove_core::model::CURRENT_FORMAT_VERSION;
            if let Err(e) = storage::save_budget(&p, &b, key.as_ref()) {
                dialogs::problem(&self.frame, &s::save_failed(&e.to_string()));
                return false;
            }
            upgraded = true;
        }
        schedule::set_bank_holidays(b.settings.uses_bank_holidays());
        let practice = b.is_practice;
        let mut session = BudgetSession::new(b, p);
        session.key = key;
        session.who_am_i = Some(moneygrove_core::sharing::my_name(&self.settings.borrow()));
        self.release_shared();
        *self.session.borrow_mut() = Some(session);
        if !practice {
            self.claim_shared(Path::new(path));
        }
        // Remember the password once it's known to be right.
        if let Some((id, pw)) = self.remember.borrow_mut().take()
            && let Some(locked) = winsys::protect(&pw)
        {
            let mut st = self.settings.borrow_mut();
            AppSettings::local_set(&mut st.saved_passwords, &id, Some(&locked));
            storage::save_app_settings(&st);
        }
        if !practice {
            let mut st = self.settings.borrow_mut();
            st.remember_recent(path);
            st.last_budget = Some(path.to_owned());
            storage::save_app_settings(&st);
        }
        self.notice_arrivals();
        // Open where Settings says: an account, or Home. On Home the opening summary says the balances, so no
        // row is chosen yet; otherwise the screen reader reads a balance twice.
        match self.with_budget(|b| moneygrove_core::ledger::start_account(b).map(|a| a.id.clone())).flatten() {
            Some(id) => self.show_account(&id, None),
            None => self.show_home(None, true),
        }
        if speak_summary {
            let mut prefix = String::new();
            if practice {
                prefix.push_str(s::PRACTICE_OPENED);
                prefix.push(' ');
            }
            if upgraded {
                prefix.push_str(s::FORMAT_UPGRADED);
                prefix.push(' ');
            }
            let summary = self.with_budget(moneygrove_core::ledger::opening_summary).unwrap_or_default();
            self.say_soon(&format!("{prefix}{summary}"), true);
        }
        true
    }

    /// One cue before the opening summary: the overdraw sound if an account could go below its cushion,
    /// otherwise the bill bell if a bill is due.
    fn opening_cue(&self) {
        let cue = self.with_budget(|b| {
            let att = moneygrove_core::ledger::attention(b);
            if att.iter().any(|i| i.urgency == 0) {
                Some(Sound::Overdraw)
            } else if att.iter().any(|i| i.urgency == 1 && i.recurring_id.as_deref().and_then(|id| b.find_recurring(Some(id))).is_some_and(|r| !r.is_income())) {
                Some(Sound::BillDue)
            } else {
                None
            }
        });
        if let Some(Some(c)) = cue {
            sounds::play(c);
        }
    }

    /// Says something after a short pause (so the screen reader finishes the window title first).
    pub fn say_soon(&self, text: &str, cue: bool) {
        *self.soon_text.borrow_mut() = Some((text.to_owned(), cue));
        self.soon.start(700, true);
    }

    /// A new day: entries dated later whose day has come now count, and what they bring about is celebrated.
    fn notice_arrivals(&self) {
        let mut session = self.session.borrow_mut();
        let Some(session) = session.as_mut() else { return };
        let today = schedule::today();
        let b = &mut session.budget;
        let last = b.settings.arrivals_checked_through.clone().filter(|l| !l.is_empty());
        let Some(last) = last else {
            b.settings.arrivals_checked_through = Some(moneygrove_core::model::date_text(today));
            session.save();
            return;
        };
        let since = moneygrove_core::model::parse_date(&last);
        if since >= today {
            return;
        }
        let arrived: Vec<String> = moneygrove_core::ledger::arrived(b, since).iter().map(|t| t.id.clone()).collect();
        if !arrived.is_empty() {
            let before = schedule::as_of(since, || actions::Before::of(b));
            before.celebrate(b, &self.settings.borrow());
            let came: Vec<String> = arrived.into_iter().filter(|id| b.find_txn(Some(id)).is_some_and(|t| baskets::asks_where_it_goes(b, t))).collect();
            self.pending_fills.borrow_mut().extend(came);
        }
        // Opening a budget outside any command: ask about it once things have settled.
        if !self.pending_fills.borrow().is_empty() && self.depth.get() == 0 {
            wxdragon::call_after(Box::new(|| {
                if let Some(app) = running()
                    && app.depth.get() == 0
                {
                    app.depth.set(1);
                    app.offer_pending_fills();
                    app.depth.set(0);
                    speech::flush_after_next();
                    app.focus_list();
                }
            }));
        }
        b.settings.arrivals_checked_through = Some(moneygrove_core::model::date_text(today));
        session.save();
    }

    fn closing(&self) {
        if let Some(s) = self.session.borrow_mut().as_mut() {
            s.save_with_backup();
        }
        self.release_shared();
        storage::save_app_settings(&self.settings.borrow());
    }

    // ----- screens -----

    fn show(&self, area: Area, title: &str, list_name: &str) {
        if self.area.get() != area {
            self.list.forget();
        }
        self.area.set(area);
        // The report choices show only on the Reports screen.
        if self.reports.panel.is_shown() != (area == Area::Reports) {
            let on = area == Area::Reports;
            self.reports.panel.show(on);
            self.reports.label.show(on);
            self.reports.text.show(on);
            self.list.set_visible(!on);
            self.panel.layout();
        }
        let budget = self.with_budget(|b| b.name.clone());
        self.frame.set_title(&s::title(title, budget.as_deref()));
        self.label.set_label(list_name);
        self.list.set_name(list_name);
    }

    pub fn show_home(&self, select_account: Option<&str>, opening: bool) {
        self.show(Area::Home, s::SCREEN_HOME, s::SCREEN_HOME);
        self.fill_home(select_account.map(|id| format!("0|Account|{id}")).as_deref(), opening && has_accounts(self));
        self.focus_list();
    }

    fn fill_home(&self, select: Option<&str>, select_nothing: bool) {
        let session = self.session.borrow();
        let st = self.settings.borrow();
        let rows = views::home(session.as_ref().map(|s| &s.budget), &st);
        let tags: Vec<views::Entry> = rows.rows.iter().map(|(_, r)| r.tag.clone()).collect();
        let shown: Vec<Row> = rows.rows.into_iter().map(|(g, r)| Row { key: r.key, group: Some(g), cells: r.cells }).collect();
        self.list.fill(&[s::SCREEN_HOME.to_owned()], &rows.groups, shown, select, select_nothing);
        *self.tags.borrow_mut() = Tags::Home(tags);
    }

    pub fn show_account(&self, id: &str, select_txn: Option<&str>) {
        let Some(name) = self.with_budget(|b| b.find_account(Some(id)).map(|a| a.name.clone())).flatten() else { return };
        *self.account_id.borrow_mut() = Some(id.to_owned());
        self.show(Area::Account, &name, &name);
        self.fill_account(select_txn);
        self.focus_list();
    }

    fn fill_account(&self, select: Option<&str>) {
        let session = self.session.borrow();
        let Some(b) = session.as_ref().map(|s| &s.budget) else { return };
        let Some(a) = self.account_id.borrow().as_deref().and_then(|id| b.find_account(Some(id))) else { return };
        let st = self.settings.borrow();
        let headings: Vec<String> = views::register_headings(&st).into_iter().map(|(h, _)| h).collect();
        let rows = views::register(b, a, &st);
        let tags = rows.iter().map(|r| r.tag.clone()).collect();
        self.list.fill(&headings, &[], rows.into_iter().map(|r| Row { key: r.key, group: None, cells: r.cells }).collect(), select, false);
        *self.tags.borrow_mut() = Tags::Ids(tags);
    }

    pub fn show_bills(&self, select: Option<&str>) {
        self.show(Area::Bills, s::SCREEN_BILLS, s::SCREEN_BILLS);
        self.fill_bills(select);
        self.focus_list();
    }

    fn fill_bills(&self, select: Option<&str>) {
        let session = self.session.borrow();
        let Some(b) = session.as_ref().map(|s| &s.budget) else { return };
        let rows = views::bills(b);
        let tags = rows.iter().map(|r| r.tag.clone()).collect();
        let headings: Vec<String> = s::BILLS_COLUMNS.iter().map(|h| (*h).to_owned()).collect();
        self.list.fill(&headings, &[], rows.into_iter().map(|r| Row { key: r.key, group: None, cells: r.cells }).collect(), select, false);
        *self.tags.borrow_mut() = Tags::Ids(tags);
    }

    pub fn show_baskets(&self, select: Option<&str>, month: String) {
        *self.month.borrow_mut() = month.clone();
        let title = s::screen_baskets(&month);
        self.show(Area::Baskets, &title, &title);
        self.fill_baskets(select);
        self.focus_list();
        let note = self.with_budget(|b| (!baskets::uses_plans(b)).then(|| s::undecided_or_tracking(&baskets::style(b)))).flatten();
        if let Some(n) = note {
            say_after(&n);
        }
    }

    fn fill_baskets(&self, select: Option<&str>) {
        let session = self.session.borrow();
        let Some(b) = session.as_ref().map(|s| &s.budget) else { return };
        let (headings, rows) = views::baskets_rows(b, &self.month.borrow());
        let tags = rows.iter().map(|r| r.tag.clone()).collect();
        let headings: Vec<String> = headings.iter().map(|h| (*h).to_owned()).collect();
        self.list.fill(&headings, &[], rows.into_iter().map(|r| Row { key: r.key, group: None, cells: r.cells }).collect(), select, false);
        *self.tags.borrow_mut() = Tags::Ids(tags);
    }

    pub fn show_goals(&self, select: Option<&str>) {
        self.show(Area::Goals, s::SCREEN_GOALS, s::SCREEN_GOALS);
        self.fill_goals(select);
        self.focus_list();
    }

    fn fill_goals(&self, select: Option<&str>) {
        let session = self.session.borrow();
        let Some(b) = session.as_ref().map(|s| &s.budget) else { return };
        let rows = views::goals_rows(b);
        let tags = rows.iter().map(|r| r.tag.clone()).collect();
        let headings: Vec<String> = s::GOAL_COLUMNS.iter().map(|h| (*h).to_owned()).collect();
        self.list.fill(&headings, &[], rows.into_iter().map(|r| Row { key: r.key, group: None, cells: r.cells }).collect(), select, false);
        *self.tags.borrow_mut() = Tags::Goals(tags);
    }

    /// Shows the current screen again after a change, keeping the user's place.
    pub fn refresh(&self) {
        if let Some(b) = self.session.borrow().as_ref().map(|s| &s.budget) {
            schedule::set_bank_holidays(b.settings.uses_bank_holidays());
        }
        let select = self.select_after.borrow_mut().take();
        let select = select.as_deref();
        match self.area.get() {
            Area::Account => {
                let open = self.with_budget(|b| self.account_id.borrow().as_deref().and_then(|id| b.find_account(Some(id))).is_some_and(|a| !a.closed)).unwrap_or(false);
                if open {
                    self.fill_account(select);
                } else {
                    self.show_home(None, false);
                }
            }
            Area::Bills => self.fill_bills(select),
            Area::Baskets => {
                self.fill_baskets(select);
                let title = s::screen_baskets(&self.month.borrow());
                let budget = self.with_budget(|b| b.name.clone());
                self.frame.set_title(&s::title(&title, budget.as_deref()));
            }
            Area::Goals => self.fill_goals(select),
            Area::Reports => self.fill_report(false),
            _ => self.fill_home(select.map(|id| format!("0|Account|{id}")).as_deref().or(select), false),
        }
        self.update_garden();
    }

    /// Lays the window out again, after the picture panel shows, hides or changes width.
    pub fn relayout(&self) {
        self.panel.layout();
    }

    pub fn focus_list(&self) {
        if self.area.get() == Area::Reports {
            // There, the focus stays in the report's choices, or goes to the report itself.
            if !self.reports.has_focus() {
                self.reports.text.set_focus();
            }
            return;
        }
        if !self.list.has_focus() {
            self.list.set_focus();
        }
    }

    // ----- what the user is on -----

    /// The id of what the selected row is about (a transaction, bill or basket).
    pub fn selected_id(&self) -> Option<String> {
        let i = self.list.selected_index()?;
        match &*self.tags.borrow() {
            Tags::Ids(ids) => ids.get(i).cloned().flatten(),
            Tags::Home(e) => e.get(i).and_then(|e| e.id.clone()),
            Tags::Goals(g) => match g.get(i) {
                Some(GoalTag::Goal(id) | GoalTag::NotInAGoal(id)) => Some(id.clone()),
                _ => None,
            },
        }
    }

    pub fn home_selected(&self) -> Option<views::Entry> {
        let i = self.list.selected_index()?;
        match &*self.tags.borrow() {
            Tags::Home(e) => e.get(i).cloned(),
            _ => None,
        }
    }

    pub fn goal_selected(&self) -> Option<GoalTag> {
        let i = self.list.selected_index()?;
        match &*self.tags.borrow() {
            Tags::Goals(g) => g.get(i).cloned(),
            _ => None,
        }
    }

    /// The id of the row after the selected one (or before it), to land on after deleting it.
    pub fn neighbor_id(&self) -> Option<String> {
        let i = self.list.selected_index()?;
        let tags = self.tags.borrow();
        let at = |k: usize| match &*tags {
            Tags::Ids(ids) => ids.get(k).cloned().flatten(),
            _ => None,
        };
        at(i + 1).or_else(|| i.checked_sub(1).and_then(at))
    }

    /// The account being worked with: the account screen's, the selected bill's, or the one chosen on Home.
    /// With `only_one`, the only open account counts too.
    pub fn context_account(&self, only_one: bool) -> Option<String> {
        let session = self.session.borrow();
        let b = &session.as_ref()?.budget;
        let open = |id: Option<&str>| b.find_account(id).filter(|a| !a.closed).map(|a| a.id.clone());
        let only = || if only_one { let o: Vec<_> = b.open_accounts().collect(); (o.len() == 1).then(|| o[0].id.clone()) } else { None };
        match self.area.get() {
            Area::Account => open(self.account_id.borrow().as_deref()),
            Area::Bills => {
                let r = self.selected_id();
                open(b.find_recurring(r.as_deref()).and_then(|r| r.account_id.as_deref())).or_else(only)
            }
            _ => {
                let e = self.home_selected();
                e.filter(|e| matches!(e.kind, HomeKind::Account | HomeKind::Attention)).and_then(|e| open(e.id.as_deref())).or_else(only)
            }
        }
    }

    /// The bill, income or repeating transfer being worked with.
    pub fn context_recurring(&self) -> Option<String> {
        let id = match self.area.get() {
            Area::Bills => self.selected_id(),
            Area::Home => self.home_selected().filter(|e| e.kind == HomeKind::Bill).and_then(|e| e.id),
            _ => None,
        }?;
        self.with_budget(|b| b.find_recurring(Some(&id)).map(|r| r.id.clone())).flatten()
    }

    // ----- settings -----

    fn toggle_startup(&self) {
        let on = {
            let mut st = self.settings.borrow_mut();
            let on = st.startup.as_deref() != Some(storage::STARTUP_LAST);
            st.startup = Some(if on { storage::STARTUP_LAST } else { storage::STARTUP_NOTHING }.to_owned());
            storage::save_app_settings(&st);
            on
        };
        self.update_checks();
        say(&s::on_off(&dialogs::bare(s::MENU_OPEN_AT_STARTUP), on));
    }

    /// Each row as one line, or in separate columns.
    fn toggle_one_line_rows(&self) {
        let on = {
            let mut st = self.settings.borrow_mut();
            st.rows_on_one_line = !st.rows_on_one_line;
            storage::save_app_settings(&st);
            st.rows_on_one_line
        };
        let keep = self.list.selected_key();
        self.list.set_one_line(on, &self.panel);
        if self.area.get() == Area::Reports {
            self.list.set_visible(false);
            self.panel.layout();
        }
        *self.select_after.borrow_mut() = None;
        match self.area.get() {
            Area::Home => self.fill_home(keep.as_deref(), false),
            Area::Account => self.fill_account(keep.as_deref()),
            Area::Bills => self.fill_bills(keep.as_deref()),
            Area::Baskets => self.fill_baskets(keep.as_deref()),
            Area::Goals => self.fill_goals(keep.as_deref()),
            Area::Reports => self.fill_report(false),
            Area::Anywhere => {}
        }
        self.update_checks();
        self.list.set_focus();
        say(if on { preview::ONE_LINE_ROWS_ON } else { preview::ONE_LINE_ROWS_OFF });
    }

    fn toggle_sounds(&self) {
        let muted = {
            let mut st = self.settings.borrow_mut();
            st.sounds_muted = !st.sounds_muted;
            crate::sounds_ui::apply(&st);
            storage::save_app_settings(&st);
            st.sounds_muted
        };
        self.update_checks();
        say(if muted { s::SOUNDS_OFF_SAID } else { s::SOUNDS_ON_SAID });
    }

    fn toggle_alt_sounds(&self) {
        let alt = {
            let mut st = self.settings.borrow_mut();
            st.alt_sounds = !st.alt_sounds;
            crate::sounds_ui::apply(&st);
            storage::save_app_settings(&st);
            st.alt_sounds
        };
        self.update_checks();
        sounds::play(Sound::Saved);
        say(&s::on_off(&dialogs::bare(s::MENU_ALT_SOUNDS), alt));
    }

    // ----- help -----

    /// The help page in the web browser, at a section if one is given.
    fn show_help(&self, section: Option<&str>) {
        let page = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("Money Grove Help.html")));
        match page.filter(|p| p.exists()) {
            Some(p) => {
                let target = match section {
                    Some(sec) => format!("file:///{}#{sec}", p.to_string_lossy().replace('\\', "/").replace(' ', "%20")),
                    None => p.to_string_lossy().into_owned(),
                };
                winsys::open(&target);
                say(preview::HELP_OPENED);
            }
            None => dialogs::problem(&self.frame, preview::HELP_MISSING),
        }
    }

    fn show_read_me(&self) {
        let page = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("README.txt")));
        match page.and_then(|p| std::fs::read_to_string(p).ok()) {
            Some(text) => wx_utils::show_text(&self.frame, &dialogs::bare(s::MENU_READ_ME), &text),
            None => dialogs::problem(&self.frame, preview::HELP_MISSING),
        }
    }
}

/// Runs `f` with the app if it's still there.
pub fn with(weak: &Weak<App>, f: impl FnOnce(&Rc<App>)) {
    if let Some(app) = weak.upgrade() {
        f(&app);
    }
}

pub fn data_folder(st: &AppSettings) -> String {
    st.data_folder
        .clone()
        .filter(|f| Path::new(f).is_dir())
        .unwrap_or_else(|| storage::default_data_folder().to_string_lossy().into_owned())
}

