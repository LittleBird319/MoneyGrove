//! Every word Money Grove shows or says, kept in one place. Wording rules from the design: state facts
//! neutrally, then offer choices. No shame, no alarm words, never "overdue", "missed", "overspent" or "behind".

#![allow(clippy::too_many_arguments)]

use std::sync::OnceLock;

use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};
use rust_decimal::Decimal;

use crate::{
    ledger::OverdrawInfo,
    model::{account_types, txn_kinds, Account, Budget, Recurring, Txn},
    money,
    schedule::{self, DueState},
    txn_editor,
};

// ----- dates and numbers in words -----

static VERSION: OnceLock<String> = OnceLock::new();

/// The app's version, as Help, About says it. The app sets it as it starts.
pub fn set_version(v: &str) {
    let _ = VERSION.set(v.to_owned());
}

pub fn version() -> &'static str {
    VERSION.get().map_or("0.1", String::as_str)
}

/// "December 24".
pub fn month_day(d: NaiveDate) -> String {
    format!("{} {}", money::month_name(d.month()), d.day())
}

/// "December 24, 2026".
pub fn month_day_year(d: NaiveDate) -> String {
    money::say_date(d)
}

/// "December 24", with the year when it isn't this year.
pub fn month_day_maybe_year(d: NaiveDate) -> String {
    if d.year() == schedule::today().year() { month_day(d) } else { month_day_year(d) }
}

/// "Thursday, December 24", with the year when it isn't this year.
fn day_name_date(d: NaiveDate) -> String {
    format!("{}, {}", money::day_name(d), month_day_maybe_year(d))
}

/// "December 2026".
pub fn month_year(d: NaiveDate) -> String {
    format!("{} {}", money::month_name(d.month()), d.year())
}

/// The short time, as the United States writes it: "6:29 PM".
pub fn short_time(t: NaiveDateTime) -> String {
    let (pm, h) = t.hour12();
    format!("{h}:{:02} {}", t.minute(), if pm { "PM" } else { "AM" })
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// "1 transaction", "2 transactions": never a plural for one.
pub fn count(n: i64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

pub const APP_NAME: &str = "Money Grove";
pub const TAGLINE: &str = "Grow your own way.";
pub const MINUS: &str = "minus";
pub const DEFAULT_BUDGET_FILE_NAME: &str = "Budget.moneygrove";

pub fn title(screen: &str, budget: Option<&str>) -> String {
    match budget {
        None => format!("{screen} - {APP_NAME}"),
        Some(b) => format!("{screen} - {b} - {APP_NAME}"),
    }
}

pub fn crash(msg: &str) -> String {
    format!(
        "Something went wrong: {msg}\n\nYour budget is saved after every change, so your last change should be safe. If this keeps happening, please let the creator know what you were doing."
    )
}

pub fn about_text(updates: bool) -> String {
    format!(
        "{APP_NAME} {}\n{TAGLINE}{}",
        version(),
        if updates {
            "\n\nYour budget stays on your own computer. Money Grove only goes online to check for updates, and only when you ask it to or turn on the check at opening."
        } else {
            "\n\nYour budget stays on your own computer. Money Grove does not connect to the internet."
        }
    )
}

// ----- buttons and common -----
pub const OK_BUTTON: &str = "OK";
pub const CANCEL_BUTTON: &str = "Cancel";
pub const BACK_BUTTON: &str = "&Back";
pub const NEXT_BUTTON: &str = "&Next";
pub const FINISH_BUTTON: &str = "&Finish";
pub const SAVE_BUTTON: &str = "&Save";
pub const CLOSE_BUTTON: &str = "Close";
pub const CONTINUE_BUTTON: &str = "&Continue";
pub const BROWSE_BUTTON: &str = "B&rowse...";
pub const ADD_ACCOUNT_BUTTON: &str = "&Add account";
pub const REOPEN_BUTTON: &str = "&Reopen";
pub const RESTORE_BUTTON: &str = "&Restore";
pub const CHOICES_GROUP: &str = "Choices";
pub const STATUS_NAME: &str = "Last message";

// ----- menus -----
pub const MENU_FILE: &str = "&File";
pub const MENU_EDIT: &str = "&Edit";
pub const MENU_ACCOUNTS: &str = "&Accounts";
pub const MENU_TRANSACTIONS: &str = "&Transactions";
pub const MENU_SPEAK: &str = "&Speak";
pub const MENU_HELP_TOP: &str = "&Help";
pub const MENU_NEW_BUDGET: &str = "&New budget...";
pub const MENU_OPEN_BUDGET: &str = "&Open budget...";
pub const MENU_SAVE: &str = "&Save and back up";
pub const MENU_RESTORE: &str = "&Restore a backup...";
pub const MENU_SETUP: &str = "Setup &assistant...";
pub const MENU_OPEN_AT_STARTUP: &str = "Open &last budget at startup";
pub const MENU_CLOSE_BUDGET: &str = "&Close budget";
pub const MENU_EXIT: &str = "E&xit";
pub const MENU_UNDO: &str = "&Undo";
pub const MENU_REDO: &str = "&Redo";
pub const MENU_OPEN: &str = "&Open";
pub const MENU_BACK_HOME: &str = "&Back to Home";
pub const MENU_ADD_ACCOUNT: &str = "&Add account...";
pub const MENU_EDIT_ACCOUNT: &str = "&Edit account...";
pub const MENU_CLOSE_ACCOUNT: &str = "&Close account...";
pub const MENU_CLOSED_ACCOUNTS: &str = "Closed accou&nts...";
pub const MENU_NEW_TXN: &str = "&New transaction...";
pub const MENU_EDIT_TXN: &str = "&Edit transaction...";
pub const MENU_CLEAR: &str = "&Clear or unclear";
pub const MENU_DELETE: &str = "&Delete transaction";
pub const MENU_DETAILS: &str = "Read de&tails";
pub const MENU_SAY_TOTAL: &str = "&Total balance";
pub const MENU_SAY_CLEARED: &str = "&Cleared balance";
pub const MENU_SAY_ALL: &str = "&All accounts total";
pub const MENU_QUICK_STATUS: &str = "&Quick status";
pub const MENU_SUMMARY: &str = "&Summary";
pub const MENU_HELP: &str = "&Help and keys";
pub const MENU_ABOUT: &str = "&About Money Grove";

// ----- what each command does (help and shortcut list) -----
pub const HELP_NEW_BUDGET: &str = "Start a new, empty budget file.";
pub const HELP_OPEN_BUDGET: &str = "Open a budget file.";
pub const HELP_SAVE: &str = "Save now and make a backup copy. Changes are also saved automatically.";
pub const HELP_RESTORE: &str = "Go back to one of the recent backup copies.";
pub const HELP_SETUP: &str = "Run the Setup assistant again. It never erases anything.";
pub const HELP_OPEN_AT_STARTUP: &str = "When this is checked, the last budget opens by itself when Money Grove starts.";
pub const HELP_CLOSE_BUDGET: &str = "Save and close the budget.";
pub const HELP_EXIT: &str = "Close Money Grove.";
pub const HELP_UNDO: &str = "Undo the last change.";
pub const HELP_REDO: &str = "Redo a change you undid.";
pub const HELP_OPEN: &str = "Open the selected account or item.";
pub const HELP_BACK_HOME: &str = "Go back to the Home screen.";
pub const HELP_ADD_ACCOUNT: &str = "Add an account.";
pub const HELP_EDIT_ACCOUNT: &str =
    "Change the account you're on: its name, type, starting balance, safety buffer, and for a card or loan, its credit limit and interest.";
pub const HELP_CLOSE_ACCOUNT: &str = "Close the selected account. Its history is kept.";
pub const HELP_CLOSED_ACCOUNTS: &str = "See closed accounts and reopen one.";
pub const HELP_NEW_TXN: &str = "Add a transaction to the current account.";
pub const HELP_EDIT_TXN: &str = "Change the selected transaction.";
pub const HELP_CLEAR: &str = "Mark the selected transaction cleared, or not cleared.";
pub const HELP_DELETE: &str = "Delete the selected transaction. Ctrl+Z brings it back.";
pub const HELP_DETAILS: &str = "Read everything about the selected row.";
pub const HELP_SAY_TOTAL: &str = "Say the total balance of the current account, including transactions that haven't cleared.";
pub const HELP_SAY_CLEARED: &str = "Say the cleared balance of the current account, which is what the bank should show.";
pub const HELP_SAY_ALL: &str =
    "Say the all accounts total. It includes credit cards: money you owe on a card counts as a minus, so $1,000 owed takes $1,000 off the total.";
pub const HELP_QUICK_STATUS: &str = "Say the current account's balances and where it stands against its safety buffer.";
pub const HELP_SUMMARY: &str = "Say the opening summary again: balances, then anything that needs attention.";
pub const HELP_HELP: &str = "Open help for the screen you're on, with every key. F2 opens the read me and F3 What's new.";
pub const HELP_ABOUT: &str = "Which version of Money Grove this is.";

pub fn help_keys_here(area: &str) -> String {
    format!("Keys on the {area} (where you are now):")
}

pub fn help_keys_in(area: &str) -> String {
    if area == "Anywhere" { "Keys that work anywhere in the main window:".into() } else { format!("Keys on the {area}:") }
}

pub const HELP_TITLE: &str = "Money Grove help";

pub fn help_intro(area: &str) -> String {
    let here = match area {
        "Baskets screen" => "You're on the Baskets screen. Each row is a basket for the month shown: what's set aside (or its limit), anything carried in from last month, what's spent, and what's left. Baskets are the same idea as envelopes. Enter sets a basket's amount, M moves money between baskets, and Page Up and Page Down change the month. In the baskets style, the first row says how much of your everyday money isn't in a basket yet.",
        "Reports screen" => "You're on the Reports screen. First choose a report: money in and out, spending by category, balances over time, bills and income paid and coming up, goal progress, or finding transactions. Then choose the period: this month, last month, this year, last year, all time, or dates you choose. Tab to the table and use your screen reader's table commands; S speaks the report's main point. The Reports menu saves a report as a web page or CSV file, or prints it. Transfers between your own accounts aren't counted as money in or spending, and refunds lower spending.",
        "Goals screen" => "You're on the Goals screen. Each goal says how much is saved of its target, and the percent. Goals can share a savings account, and money in it that isn't in a goal is listed too; that's fine. N adds a goal, Enter changes it, M moves money between goals without moving it out of the account, D reads the details and pace, and X opens the goal calculator.",
        "Bills and income screen" => "You're on the Bills and income screen. It lists your bills, income and repeating transfers, soonest first. Each row gives the name, amount, when it's next due or expected, its status, the account, how often it repeats, and the last payment. P marks the selected one paid or received, and pressing P again takes the payment back. Space marks its last payment cleared or not cleared. K skips it this time, L postpones it this time, and Enter changes it. When you change the amount or date, Money Grove asks whether that's for this time only or from now on. A bill whose amount changes can suggest an estimate from your recent payments.",
        "Account screen" => "You're on an account screen. It lists the account's transactions, newest first. Arrow up and down to move through them. Each row gives the payee, amount, type, date, whether it has cleared, its category, and the balance after it.",
        _ => "You're on the Home screen. It's one list in two parts: Accounts, with each account's balance, and Needs attention: possible overdraws first, then bills by due date, then transactions waiting to clear. Arrow through it and press Enter to open an account. On a bill in Needs attention, P marks it paid. B opens Bills and income.",
    };
    format!(
        "Money Grove help. {TAGLINE}\n\n{here}\n\nTotal balance means one account including transactions that haven't cleared yet. Cleared balance is what your bank should show. All accounts total adds up every open account.\n\nEvery change is saved automatically. Ctrl+S also makes a backup copy, and a backup is made when Money Grove closes. Ctrl+Z undoes the last change.\n\nPress Alt to open the menus. Every command is in a menu, with its key beside it.\n"
    )
}

pub fn help_more() -> String {
    format!("This is Money Grove, version {}. Still to come, in later stages: changing keys, and scanned PDF statements.\n", version())
}

// ----- screens -----
pub const SCREEN_HOME: &str = "Home";
pub const HOME_LIST_NAME: &str = "Accounts and attention";
pub const REGISTER_LIST_NAME: &str = "Transactions";

pub fn register_column_name(id: &str) -> String {
    match id {
        "payee" => "Payee",
        "amount" => "Amount",
        "type" => "Type",
        "date" => "Date",
        "status" => "Status",
        "category" => "Category",
        "memo" => "Memo",
        "balance" => "Balance",
        "enteredby" => "Entered by",
        other => other,
    }
    .to_owned()
}

pub const GROUP_ACCOUNTS: &str = "Accounts";
pub const GROUP_ATTENTION: &str = "Needs attention";
pub const GROUP_START: &str = "Open a budget";
pub const NOTHING_NEEDS_ATTENTION: &str = "Nothing needs attention right now.";
pub const NO_ACCOUNTS_YET_ITEM: &str = "There are no accounts yet.";
pub const NO_ACCOUNTS_YET_SPOKEN: &str = "There are no accounts yet. Press Enter on Run setup, or on Add an account.";
pub const RUN_SETUP_ITEM: &str = "Run setup";
pub const ADD_ACCOUNT_ITEM: &str = "Add an account";
pub const NEW_BUDGET_ITEM: &str = "Start a new budget";
pub const OPEN_OTHER_ITEM: &str = "Open another budget file";

pub fn open_recent_item(name: &str, folder: &str) -> String {
    format!("Open {name}, in {folder}")
}

pub const NO_TRANSACTIONS_YET: &str = "No transactions yet. Press N to add one.";
pub const NO_PAYEE: &str = "(no payee)";
pub const STATUS_CLEARED: &str = "Cleared";
pub const STATUS_NOT_CLEARED: &str = "Not cleared";
pub const STATUS_LATER: &str = "Not yet: dated later";

// ----- entries dated later, and where a budget opens -----

/// "by December 1" (with the year when it isn't this year).
pub fn by_date(d: NaiveDate) -> String {
    format!("by {}", month_day_maybe_year(d))
}

/// After a balance: what it will be once entries dated later happen. "" when there are none.
pub fn projected_said(a: &Account, projected: Decimal, last_later: Option<NaiveDate>, total: Decimal) -> String {
    match last_later {
        Some(l) if projected != total => format!(" {}, with entries dated later: {}.", capital(&by_date(l)), money::balance(Some(a), projected, true)),
        _ => String::new(),
    }
}

pub fn later_entry_name(t: &Txn) -> String {
    if t.payee.trim().is_empty() { "an entry dated then".into() } else { t.payee.clone() }
}

pub fn saved_for_later(when: NaiveDate) -> String {
    format!("It's dated {}, so it isn't counted in the balance until then.", month_day_maybe_year(when))
}

pub fn cant_clear_later(when: NaiveDate) -> String {
    format!("That's dated {}, so it hasn't happened yet and can't be cleared. If the bank already shows it, change its date first.", month_day(when))
}

pub const CLEARED_LATER_HELP: &str = "Something dated later hasn't happened yet, so it can't be cleared until its date.";
pub const SET_OPEN_TO: &str = "&Open to:";
pub const SET_OPEN_TO_HELP: &str =
    "Where this budget opens. Automatic opens the account itself when there's only one, otherwise Home, the list of accounts.";
pub const OPEN_TO_AUTOMATIC: &str = "Automatic: the account when there's only one, otherwise Home";
pub const OPEN_TO_HOME_CHOICE: &str = "Home, the list of accounts";

pub fn account_row(a: &Account, total: Decimal, cleared: Decimal, projected: Option<Decimal>, last_later: Option<NaiveDate>) -> String {
    let mut s = format!("{}, {}", a.name, money::balance(Some(a), total, false));
    if cleared != total {
        s += &format!(", cleared {}", money::balance(Some(a), cleared, false));
    }
    if let (Some(p), Some(l)) = (projected, last_later)
        && p != total
    {
        s += &format!(", {} {}", by_date(l), money::balance(Some(a), p, false));
    }
    if a.closed {
        s += ", closed";
    }
    s
}

pub fn all_accounts_row(total: &str, cards: bool, kinds: &str) -> String {
    if cards { format!("All accounts total, including {kinds}, {total}") } else { format!("All accounts total, {total}") }
}

pub fn txn_type_name(t: &Txn) -> &'static str {
    match t.kind.as_str() {
        txn_kinds::TRANSFER => "Transfer",
        txn_kinds::REFUND => "Refund",
        txn_kinds::MONEY_IN => "Money in",
        _ => {
            if t.amount < Decimal::ZERO {
                "Money out"
            } else {
                "Money in"
            }
        }
    }
}

pub fn transfer_to(account: &str) -> String {
    format!("Transfer to {account}")
}

pub fn transfer_from(account: &str) -> String {
    format!("Transfer from {account}")
}

// ----- speech -----
pub fn owed(amount: &str) -> String {
    format!("{amount} owed")
}

pub fn credit_on_card(amount: &str) -> String {
    format!("{amount} credit")
}

pub fn summary_all_cleared(name: &str, balance: &str) -> String {
    format!("{name}: {balance}, all cleared.")
}

pub fn summary_total_and_cleared(name: &str, total: &str, cleared: &str) -> String {
    format!("{name}: total balance {total}, cleared balance {cleared}.")
}

pub fn all_accounts_total_spoken(total: &str) -> String {
    format!("All accounts total: {total}.")
}

pub fn all_accounts_total_with_cards(total: &str, kinds: &str) -> String {
    format!("All accounts total, including {kinds}: {total}.")
}

pub fn cards_owed_counted(owed: &str, kinds: &str) -> String {
    format!("The {owed} owed on {kinds} counts as a minus.")
}

pub fn needs_attention_count(n: i32) -> String {
    if n == 1 { "1 thing needs attention.".into() } else { format!("{n} things need attention.") }
}

pub fn say_total_balance(name: &str, v: &str) -> String {
    format!("{name} total balance: {v}.")
}

pub fn say_cleared_balance(name: &str, v: &str) -> String {
    format!("{name} cleared balance: {v}.")
}

pub const CHOOSE_ACCOUNT_FIRST: &str = "Move to an account first, then press the key again.";

pub fn quick_below_buffer(x: &str) -> String {
    format!("{x} below the safety buffer.")
}

pub fn quick_above_buffer(x: &str, credit: bool) -> String {
    if credit { format!("{x} of available credit above the safety buffer.") } else { format!("{x} above the safety buffer.") }
}

pub fn attention_below_buffer(a: &Account, total: Decimal, below: Decimal) -> String {
    if a.is_credit() {
        return format!(
            "{} has {} of available credit, {} below its safety buffer.",
            a.name,
            money::plain(a.credit_limit + total),
            money::plain(below)
        );
    }
    format!("{} is at {}, {} below its safety buffer.", a.name, money::say(total), money::plain(below))
}

pub fn attention_waiting(name: &str, n: i32) -> String {
    format!("{name}: {} waiting to clear.", count(n as i64, "transaction", "transactions"))
}

pub fn txn_details(t: &Txn, balance_after: &str) -> String {
    let mut parts = vec![if t.payee.is_empty() { NO_PAYEE.to_owned() } else { t.payee.clone() }];
    parts.push(format!("{} {}", txn_type_name(t).to_lowercase(), money::plain(t.amount)));
    parts.push(money::say_date(t.when()));
    parts.push(if t.cleared { "cleared".into() } else { "not cleared".into() });
    if !t.category.is_empty() {
        parts.push(format!("category {}", t.category));
    }
    if !t.memo.is_empty() {
        parts.push(format!("memo {}", t.memo));
    }
    format!("{}. Balance after it: {balance_after}.", parts.join(", "))
}

pub fn account_details(a: &Account, summary: &str, waiting: i32) -> String {
    let mut s = format!("{summary} {} account.", account_type_name(&a.kind));
    if waiting > 0 {
        s += &format!(" {} waiting to clear.", count(waiting as i64, "transaction", "transactions"));
    }
    s += &format!(" Safety buffer {}.", money::say(a.buffer));
    if a.is_credit() && a.credit_limit > Decimal::ZERO {
        s += &format!(" Credit limit {}.", money::plain(a.credit_limit));
    }
    s
}

// Each is in two parts: the words a sound already says, and the rest.
pub fn txn_saved_echo(is_new: bool) -> &'static str {
    if is_new { "Added." } else { "Saved." }
}

pub fn txn_saved_info(account: &str, total: &str) -> String {
    format!("{account} total balance {total}.")
}

pub fn cleared_echo(cleared: bool) -> &'static str {
    if cleared { "Cleared." } else { "Marked not cleared." }
}

pub fn cleared_balance_info(account: &str, cleared_balance: &str) -> String {
    if account.is_empty() { format!("Cleared balance {cleared_balance}.") } else { format!("{account} cleared balance {cleared_balance}.") }
}

pub fn deleted(total: &str) -> String {
    format!("Deleted. Total balance {total}. Ctrl+Z brings it back.")
}

pub fn undid(what: &str) -> String {
    format!("Undid: {what}.")
}

pub fn redid(what: &str) -> String {
    format!("Redid: {what}.")
}

pub const SAVED_AND_BACKED_UP: &str = "Saved, and a backup copy was made.";
pub const BUDGET_CLOSED: &str = "The budget is saved and closed.";
pub const WELCOME_BACK_NO_BUDGET: &str = "Money Grove. No budget is open. Choose one from the list.";

pub fn last_budget_missing(path: &str) -> String {
    format!("The last budget isn't where it was: {path}. It may have been moved or renamed. Choose a budget from the list.")
}

pub const STARTUP_ON: &str = "The last budget will open when Money Grove starts.";
pub const STARTUP_OFF: &str = "Money Grove will start without opening a budget.";

// ----- undo descriptions -----
pub const UNDO_ADD_TXN: &str = "add transaction";
pub const UNDO_EDIT_TXN: &str = "change transaction";
pub const UNDO_DELETE_TXN: &str = "delete transaction";
pub const UNDO_CLEAR: &str = "mark cleared";
pub const UNDO_UNCLEAR: &str = "mark not cleared";
pub const UNDO_CLEAR_ALL: &str = "mark all cleared";
pub const UNDO_SETTING: &str = "change setting";
pub const UNDO_SETUP: &str = "finish setup";
pub const UNDO_RECORD_WITHDRAWN: &str = "record money withdrawn";

pub fn undo_add_account(n: &str) -> String {
    format!("add account {n}")
}

pub fn undo_edit_account(n: &str) -> String {
    format!("change account {n}")
}

pub fn undo_close_account(n: &str) -> String {
    format!("close account {n}")
}

pub fn undo_reopen(n: &str) -> String {
    format!("reopen account {n}")
}

// ----- accounts -----
pub const ADD_ACCOUNT_TITLE: &str = "Add an account - Money Grove";

pub fn edit_account_title(n: &str) -> String {
    format!("Change {n} - Money Grove")
}

pub const ACCOUNT_NAME_LABEL: &str = "&Name:";
pub const ACCOUNT_TYPE_LABEL: &str = "Account &type:";
pub const BALANCE_NOW_LABEL: &str = "How &much is in it now:";
pub const OWED_NOW_LABEL: &str = "How &much do you owe on it now:";
pub const STARTING_BALANCE_LABEL: &str = "&Starting balance:";
pub const STARTING_OWED_LABEL: &str = "&Starting amount owed:";
pub const AS_OF_LABEL: &str = "&As of:";
pub const CREDIT_LIMIT_LABEL: &str = "Credit &limit:";
pub const BUFFER_LABEL: &str = "Safety &buffer, warn me below:";
pub const BUFFER_CREDIT_LABEL: &str = "Safety &buffer, warn me when available credit is below:";
pub const BUFFER_EXPLANATION: &str = "The safety buffer is the lowest you'd like the balance to go. At 0, Money Grove tells you before any overdraw. A higher amount gives you an early heads-up. A negative amount matches a grace amount your bank allows.";

pub fn account_type_name(t: &str) -> &'static str {
    match t {
        account_types::SAVINGS => "Savings",
        account_types::CREDIT_CARD => "Credit card",
        account_types::CASH => "Cash",
        account_types::LOAN => "Loan (a car loan, student loan or other debt)",
        _ => "Checking",
    }
}

pub const NEED_ACCOUNT_NAME: &str = "Please give the account a name, such as Checking.";

pub fn could_not_read_amount(field: &str) -> String {
    format!("I couldn't read the amount in {field}. Type a number, such as 12.40.")
}

pub fn account_added(n: &str, bal: &str) -> String {
    format!("{n} added, {bal}.")
}

pub fn account_saved(n: &str) -> String {
    format!("{n} saved.")
}

pub fn close_account_title(n: &str) -> String {
    format!("Close {n} - Money Grove")
}

pub fn close_money_left(a: &Account, total: Decimal) -> String {
    format!("{} still shows {}. What would you like to do about it before closing?", a.name, money::balance(Some(a), total, true))
}

pub const CLOSE_MOVE_IT: &str = "Move it to another account, as a transfer";
pub const CLOSE_RECORD_WITHDRAWN: &str = "Record it as withdrawn, so the account ends at zero";
pub const CLOSE_ANYWAY: &str = "Close anyway and leave it as it is";

pub fn close_uncleared(n: i32) -> String {
    format!(
        "{n}{} cleared yet. Would you like to mark them cleared, or leave them as they are?",
        if n == 1 { " transaction in this account hasn't" } else { " transactions in this account haven't" }
    )
}

pub const CLOSE_CLEAR_ALL: &str = "Mark them all cleared";
pub const CLOSE_LEAVE_UNCLEARED: &str = "Leave them as they are";
pub const CLOSING_PAYEE: &str = "Closing the account";
pub const CLOSING_MEMO: &str = "Closing the account";

pub fn account_closed(n: &str) -> String {
    format!("{n} is closed. Its history is kept, and you can reopen it from the Accounts menu, under Closed accounts.")
}

pub const NO_CLOSED_ACCOUNTS: &str = "There are no closed accounts.";
pub const CLOSED_ACCOUNTS_TITLE: &str = "Closed accounts - Money Grove";
pub const CLOSED_ACCOUNTS_QUESTION: &str = "Which account would you like to reopen? Everything comes back as it was.";

pub fn account_reopened(n: &str) -> String {
    format!("{n} is open again.")
}

pub const WHICH_ACCOUNT_QUESTION: &str = "Which account is this transaction for?";

// ----- transactions -----
pub fn new_transaction_title(account: &str) -> String {
    format!("New transaction in {account} - Money Grove")
}

pub fn edit_transaction_title(account: &str) -> String {
    format!("Change transaction in {account} - Money Grove")
}

pub const KIND_LABEL: &str = "&Kind:";
pub const PAYEE_LABEL: &str = "&Payee:";
pub const OTHER_ACCOUNT_LABEL: &str = "Move &to:";
pub const FROM_ACCOUNT_LABEL: &str = "Move &from:";
pub const AMOUNT_LABEL: &str = "&Amount:";
pub const DATE_LABEL: &str = "&Date:";
pub const CATEGORY_LABEL: &str = "&Category (optional):";
pub const MEMO_LABEL: &str = "&Memo (optional):";
pub const CLEARED_CHECK: &str = "C&leared (the bank already shows it)";

pub fn draft_kind_name(kind: &str, a: &Account) -> &'static str {
    let card = a.is_card();
    if a.is_loan() && kind == txn_editor::KIND_IN {
        return "Payment (money in)";
    }
    if a.is_loan() && kind == txn_editor::KIND_OUT {
        return "Interest, fees or more borrowed (money out)";
    }
    match kind {
        txn_editor::KIND_IN => {
            if card {
                "Payment or credit (money in)"
            } else {
                "Money in"
            }
        }
        txn_editor::KIND_TRANSFER_OUT => "Transfer to another account",
        txn_editor::KIND_TRANSFER_IN => "Transfer from another account",
        txn_editor::KIND_REFUND => "Refund",
        _ => {
            if card {
                "Purchase (money out)"
            } else {
                "Money out"
            }
        }
    }
}

pub const NEED_AMOUNT: &str = "Please type the amount, such as 12.40.";
pub const NEED_OTHER_ACCOUNT: &str = "Please choose the other account for this transfer.";
pub const NO_OTHER_ACCOUNTS: &str = "A transfer needs a second account. You can add one from the Accounts menu.";

pub fn change_both_sides(other: &str) -> String {
    format!("This is a transfer. Change the other side in {other} too?")
}

pub fn delete_both_sides(other: &str) -> String {
    format!("This is a transfer. Delete the other side in {other} too?")
}

pub const INCOME_CATEGORY: &str = "Income";

pub fn attention_over_plan(basket: &str, over: Decimal) -> String {
    format!("{basket} is {} over plan this month.", money::plain(over))
}

pub const STARTER_CATEGORIES: &[&str] = &[
    "Groceries",
    "Housing",
    "Utilities",
    "Phone and internet",
    "Transportation",
    "Dining out",
    "Health",
    "Personal care",
    "Entertainment",
    "Shopping",
    "Gifts",
    "Subscriptions",
    "Income",
    "Other",
];

// ----- overdraw -----
pub const OVERDRAW_TITLE: &str = "Before you save - Money Grove";
pub const OVERDRAW_CHOICES: [&str; 4] = ["Go ahead and save it", "Change the amount", "Move money from another account first", "Wait, don't save it now"];
pub const OVERDRAW_DEFAULT: usize = 1;

pub fn overdraw_message(b: &Budget, i: &OverdrawInfo) -> String {
    let name = b.find_account(Some(&i.account_id)).map(|a| a.name.clone()).unwrap_or_default();
    let mut s = if i.is_credit {
        format!(
            "This would leave {} of available credit on {name}, which is {} below your safety buffer of {}.",
            money::say(i.new_balance),
            money::plain(i.shortfall),
            money::say(i.buffer)
        )
    } else {
        format!(
            "This would bring {name} to {}, which is {} below your safety buffer of {}.",
            money::say(i.new_balance),
            money::plain(i.shortfall),
            money::say(i.buffer)
        )
    };
    let n = if i.uncleared_count == 1 { "1 transaction that hasn't".to_owned() } else { format!("{} transactions that haven't", i.uncleared_count) };
    if i.caused_by_uncleared {
        s += &format!(" This is because of {n} cleared yet, adding up to {}.", money::say(i.uncleared_sum));
    } else if i.uncleared_count > 0 {
        s += &format!(" This counts {n} cleared yet.");
    }
    s + " What would you like to do?"
}

// ----- files -----
pub fn file_missing(path: &str) -> String {
    format!("I couldn't find the budget file {path}. It may have been moved or renamed.")
}

pub fn file_unreadable(name: &str) -> String {
    format!(
        "I couldn't read {name}. It may not be a Money Grove budget, or it may be damaged. If it's damaged, File, Restore a backup can bring back a recent copy."
    )
}

pub const FILE_TOO_NEW: &str =
    "This budget was saved by a newer version of Money Grove. To keep it safe, this version won't open it. Please update Money Grove.";

pub fn save_failed(why: &str) -> String {
    format!("I couldn't save the budget: {why}")
}

pub fn backup_failed(why: &str) -> String {
    format!("The budget is saved, but I couldn't make the backup copy: {why}")
}

pub const OPEN_BUDGET_TITLE: &str = "Open a budget";
pub const FORMAT_UPGRADED: &str =
    "This budget was updated to work with bills and income. A backup copy of it as it was is in the Backups folder.";
pub const NEW_BUDGET_TITLE: &str = "Start a new budget";
pub const NO_BACKUPS: &str = "There are no backup copies yet. One is made each time you press Ctrl+S and when Money Grove closes.";
pub const RESTORE_TITLE: &str = "Restore a backup - Money Grove";
pub const RESTORE_QUESTION: &str = "Which backup would you like to go back to? Newest first.";

pub fn backup_item(when: NaiveDateTime) -> String {
    format!("{}, {}", money::say_date(when.date()), short_time(when))
}

pub fn restore_confirm(which: &str) -> String {
    format!("Go back to the backup from {which}? A backup of your budget as it is now is made first, so you can return to it.")
}

pub fn restored(which: &str) -> String {
    format!("Restored the backup from {which}.")
}

// ----- bills and income -----

/// "today", "tomorrow", "in 3 days, on Monday, November 24", or "on Thursday, November 20".
pub fn when(d: NaiveDate) -> String {
    let days = (d - schedule::today()).num_days();
    match days {
        0 => "today".into(),
        1 => "tomorrow".into(),
        -1 => format!("yesterday, {}", day_name_date(d)),
        2..=7 => format!("in {days} days, on {}", day_name_date(d)),
        _ => format!("on {}", day_name_date(d)),
    }
}

pub fn rec_amount(r: &Recurring) -> String {
    format!("{}{}", if r.amount_varies { "about " } else { "" }, money::plain(r.next_amount()))
}

pub fn attention_recurring(_b: &Budget, r: &Recurring) -> String {
    let due = schedule::due(r);
    let state = schedule::state(r);
    let amt = rec_amount(r);
    if r.is_income() {
        return match state {
            DueState::NotYetPaid => format!("{}, {amt}, was expected {}. Not marked received yet.", r.name, when(due)),
            DueState::DueToday => format!("{}, {amt}, expected today.", r.name),
            DueState::CanComeNow => format!("{}, {amt}, could arrive early, any day now. It's due {}.{}", r.name, when(due), holiday_note(r)),
            _ => format!("{}, {amt}, expected {}{}.{}", r.name, when(due), early_note(r, false), holiday_note(r)),
        };
    }
    let auto = if r.autopay { ", on autopay" } else { "" };
    match state {
        DueState::NotYetPaid => {
            if r.autopay {
                format!("{} is on autopay and was due {}. Mark it paid when it shows up.", r.name, when(due))
            } else {
                format!("{}, {amt}, was due {}. Not yet paid.", r.name, when(due))
            }
        }
        DueState::CanComeNow => format!("{}, {amt}, could come out early, any day now. It's due {}{auto}.{}", r.name, when(due), holiday_note(r)),
        _ => format!("{}, {amt}, due {}{auto}{}.{}", r.name, when(due), early_note(r, true), holiday_note(r)),
    }
}

/// " It was moved from Thursday, November 26, for Thanksgiving." when a bank holiday moved it.
fn holiday_note(r: &Recurring) -> String {
    if !schedule::bank_holidays() || !r.next_date_override.as_deref().unwrap_or("").is_empty() {
        return String::new();
    }
    let sched = schedule::scheduled(r);
    let due = schedule::due(r);
    if sched == due {
        return String::new();
    }
    let step = if due > sched { 1 } else { -1 };
    let mut d = sched;
    while d != due {
        if let Some(name) = crate::holidays::bank_holiday(d) {
            return format!(" It was moved from {}, for {name}.", day_name_date(sched));
        }
        d = crate::dates::add_days(d, step);
    }
    String::new()
}

pub const HOLIDAY_NEW_YEAR: &str = "New Year's Day";
pub const HOLIDAY_MLK: &str = "Martin Luther King Jr. Day";
pub const HOLIDAY_PRESIDENTS: &str = "Presidents Day";
pub const HOLIDAY_MEMORIAL: &str = "Memorial Day";
pub const HOLIDAY_JUNETEENTH: &str = "Juneteenth";
pub const HOLIDAY_INDEPENDENCE: &str = "Independence Day";
pub const HOLIDAY_LABOR: &str = "Labor Day";
pub const HOLIDAY_COLUMBUS: &str = "Columbus Day";
pub const HOLIDAY_VETERANS: &str = "Veterans Day";
pub const HOLIDAY_THANKSGIVING: &str = "Thanksgiving";
pub const HOLIDAY_CHRISTMAS: &str = "Christmas Day";
pub const SET_HOLIDAYS: &str = "Treat US &bank holidays like weekends for bills and income";
pub const SET_HOLIDAYS_HELP: &str = "Banks don't move money on federal bank holidays such as Thanksgiving and Christmas. When this is on, a bill or income that falls on one moves the same way it would for a weekend, by its own weekend choice, and counting days early skips holidays too. Something set to stay where it falls isn't moved.";

/// ", and can come out as early as Wednesday, November 26" when it can come early.
fn early_note(r: &Recurring, bill: bool) -> String {
    if r.early_days <= 0 {
        return String::new();
    }
    format!("{}{}", if bill { ", and can come out as early as " } else { ", and can arrive as early as " }, day_name_date(schedule::earliest(r)))
}

pub const REC_EARLY_LABEL: &str = "Can it &show up early?";
pub const REC_EARLY_HELP: &str = "Some banks pay up to two days early, and some bills come out before their due date. Choose how many weekdays early it can show up, counting back from its date after any weekend move. Money Grove lists it from the earliest day it could come, counts a bill that can come early from that day when looking ahead for an overdraw, and counts income only from its due date, since arriving early isn't promised.";

pub fn early_choice(days: i32) -> String {
    if days <= 0 { "No, it comes on its date".into() } else { format!("Up to {} early", count(days as i64, "weekday", "weekdays")) }
}

pub fn attention_look_ahead(b: &Budget, w: &schedule::LookAheadWarning) -> String {
    let Some(a) = b.find_account(Some(&w.account_id)) else { return String::new() };
    let ending = if w.trigger_id.is_some() { "comes due." } else { "goes out." };
    let mut s = if a.is_credit() {
        format!(
            "{} could have {} of available credit {}, when {}, {}, {ending}",
            a.name,
            money::say(w.balance),
            when(w.date),
            w.trigger_name,
            money::plain(w.trigger_amount)
        )
    } else {
        format!("{} could drop to {} {}, when {}, {}, {ending}", a.name, money::say(w.balance), when(w.date), w.trigger_name, money::plain(w.trigger_amount))
    };
    s += &format!(" That's {} below its safety buffer.", money::plain(w.below));
    if w.income_not_counted {
        s += " Income you're expecting isn't counted until it arrives.";
    }
    s
}

pub const NO_BILLS_YET_NOTE: &str =
    "No bills or income yet. You can add them whenever you're ready: press B for Bills and income. Press Delete on this note to dismiss it.";
pub const BILLS_NOTE_DISMISSED: &str = "Note dismissed. You can add bills any time from the Bills menu.";

pub fn rec_kind_name(kind: &str) -> &'static str {
    match kind {
        crate::model::rec_kinds::INCOME => "Income",
        crate::model::rec_kinds::TRANSFER => "Transfer",
        _ => "Bill",
    }
}

pub fn frequency_name(f: &str) -> &'static str {
    use crate::model::frequencies as fq;
    match f {
        fq::WEEKLY => "Every week",
        fq::EVERY_TWO_WEEKS => "Every two weeks",
        fq::TWICE_A_MONTH => "Twice a month",
        fq::YEARLY => "Every year",
        fq::CUSTOM => "Another schedule",
        _ => "Every month",
    }
}

fn custom_every(r: &Recurring) -> String {
    if r.custom_every == 1 { r.custom_unit.trim_end_matches('s').to_owned() } else { format!("{} {}", r.custom_every, r.custom_unit) }
}

pub fn repeats_text(r: &Recurring) -> String {
    use crate::model::frequencies as fq;
    match r.frequency.as_str() {
        fq::TWICE_A_MONTH => format!(
            "twice a month, on the {} and {}",
            ordinal(r.day_of_month),
            if r.last_day_of_month { "the last day".to_owned() } else { format!("the {}", ordinal(r.second_day)) }
        ),
        fq::MONTHLY => {
            if r.last_day_of_month {
                "every month, on the last day".into()
            } else {
                format!("every month, on the {}", ordinal(r.day_of_month))
            }
        }
        fq::CUSTOM => format!("every {}", custom_every(r)),
        f => frequency_name(f).to_lowercase(),
    }
}

/// How often, for a transaction's row: "repeats monthly", "repeats every two weeks".
pub fn repeats_short(r: &Recurring) -> String {
    use crate::model::frequencies as fq;
    let how = match r.frequency.as_str() {
        fq::WEEKLY => "weekly".to_owned(),
        fq::EVERY_TWO_WEEKS => "every two weeks".into(),
        fq::TWICE_A_MONTH => "twice a month".into(),
        fq::YEARLY => "yearly".into(),
        fq::CUSTOM => format!("every {}", custom_every(r)),
        _ => "monthly".into(),
    };
    format!("repeats {how}{}", if r.paused { ", paused" } else { "" })
}

pub fn ordinal(n: i32) -> String {
    let t = n % 100;
    let suffix = if (11..=13).contains(&t) {
        "th"
    } else {
        match n % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    };
    format!("{n}{suffix}")
}

pub fn weekend_name(w: &str) -> &'static str {
    use crate::model::weekend_rules as wr;
    match w {
        wr::BEFORE => "Move it to the business day before (for a weekend, the Friday)",
        wr::AFTER => "Move it to the business day after (for a weekend, the Monday)",
        wr::NEAREST => "Move it to the nearest business day (Saturday to Friday, Sunday to Monday)",
        _ => "Leave it where it falls",
    }
}

pub fn due_state_name(r: &Recurring) -> &'static str {
    let inc = r.is_income();
    match schedule::state(r) {
        DueState::Paused => "Paused",
        DueState::NotYetPaid => {
            if inc {
                "Not marked received yet"
            } else {
                "Not yet paid"
            }
        }
        DueState::DueToday => {
            if inc {
                "Expected today"
            } else {
                "Due today"
            }
        }
        DueState::DueSoon => {
            if inc {
                "Expected soon"
            } else {
                "Due soon"
            }
        }
        DueState::CanComeNow => {
            if inc {
                "Could arrive any day now"
            } else {
                "Could come out any day now"
            }
        }
        DueState::Upcoming => "Upcoming",
    }
}

// Bills screen
pub const SCREEN_BILLS: &str = "Bills and income";
pub const BILLS_LIST_NAME: &str = "Bills and income";
pub const BILLS_COLUMNS: [&str; 7] = ["Name", "Amount", "Next date", "Status", "Account", "Repeats", "Last payment"];
pub const NO_BILLS_YET: &str = "No bills or income yet. Press N to add one.";

pub fn last_payment_text(t: Option<&Txn>) -> String {
    let Some(t) = t else { return String::new() };
    format!("{} on {}, {}", money::plain(t.amount), money::show_date(t.when()), if t.cleared { "cleared" } else { "waiting to clear" })
}

pub fn rec_details(b: &Budget, r: &Recurring) -> String {
    let acc = b.find_account(r.account_id.as_deref());
    let to = b.find_account(r.to_account_id.as_deref());
    let name_of = |a: Option<&Account>| a.map_or("?".to_owned(), |a| a.name.clone());
    let mut parts = vec![format!("{}, {}, {}", r.name, rec_kind_name(&r.kind).to_lowercase(), rec_amount(r))];
    if r.paused {
        parts.push("paused".into());
    } else {
        parts.push(format!("{}{}", if r.is_income() { "next expected " } else { "next due " }, when(schedule::due(r))));
    }
    parts.push(repeats_text(r));
    if r.is_transfer() {
        parts.push(format!("from {} to {}", name_of(acc), name_of(to)));
    } else {
        parts.push(format!("{}{}", if r.is_income() { "into " } else { "from " }, name_of(acc)));
    }
    if r.autopay {
        parts.push("autopay".into());
    }
    if !r.category.is_empty() {
        parts.push(format!("category {}", r.category));
    }
    if r.early_days > 0 {
        parts.push(format!("can show up to {} early", count(r.early_days as i64, "weekday", "weekdays")));
    }
    parts.push(format!("reminder {}", if r.remind_days == 0 { "on the day".to_owned() } else { format!("{} ahead", count(r.remind_days as i64, "day", "days")) }));
    if let Some(last) = schedule::last_payment(b, r) {
        parts.push(format!("last {}{}", if r.is_income() { "received " } else { "paid " }, last_payment_text(Some(last))));
    }
    format!("{}.", parts.join(", "))
}

// ----- sharing a budget -----
pub const SET_NOTE_ENTERED_BY: &str = "&Note who enters each transaction";
pub const SET_NOTE_ENTERED_BY_HELP: &str = "For a budget more than one person uses: each new transaction notes who entered it, using the name in Settings, Files, Your name on that computer. Show it with View, Columns, Entered by.";
pub const SET_YOUR_NAME: &str = "Your &name:";
pub const SET_YOUR_NAME_HELP: &str = "Your name on this computer: shown to anyone else who tries to open a shared budget while you have it open, and as who entered transactions. Empty uses your Windows account name.";

fn at(t: NaiveDateTime) -> String {
    if t.date() == chrono::Local::now().date_naive() { short_time(t) } else { format!("{} at {}", month_day(t.date()), short_time(t)) }
}

pub fn in_use_wait(budget: &str, name: &str, computer: &str, opened: NaiveDateTime) -> String {
    format!(
        "{name} has {budget} open on {computer}, since {}. Only one person can use a budget at a time, so Money Grove will open it for you as soon as it's closed.",
        at(opened)
    )
}

pub fn in_use_free(budget: &str) -> String {
    format!("{budget} is free now. Opening it.")
}

pub fn in_use_stale(name: &str, computer: &str, seen: NaiveDateTime) -> String {
    format!(
        "{name}'s computer, {computer}, opened this budget but hasn't been heard from since {}. It may have been turned off or gone to sleep with the budget open. If {name} isn't using it now, it's safe to open. Open it anyway?",
        at(seen)
    )
}

pub fn conflict_found(who: Option<&str>, when: NaiveDateTime) -> String {
    format!(
        "{} kept a separate copy of this budget on {}, because it was changed in two places at once. Combine it into this budget now? You'll choose what to take from it.",
        match who {
            None => "Dropbox".to_owned(),
            Some(w) => format!("Dropbox, for {w},"),
        },
        at(when)
    )
}

pub const COMBINE_TITLE: &str = "Combine a copy - Money Grove";

pub fn merge_intro(who: Option<&str>, added: i32, changed: i32) -> String {
    let mut parts = Vec::new();
    if added > 0 {
        parts.push(format!("{} this budget doesn't", count(added as i64, "thing", "things")));
    }
    if changed > 0 {
        parts.push(format!("{} changed differently in each", count(changed as i64, "thing", "things")));
    }
    format!(
        "The copy{} has {}. Checked ones are taken from the copy: new ones are added, and for ones changed in both, the copy's version is used (checked when the copy's was changed more recently). Space checks or unchecks.",
        who.map_or(String::new(), |w| format!(" from {w}")),
        parts.join(", and ")
    )
}

pub const MERGE_LIST_NAME: &str = "From the copy";
pub const MERGE_LIST_HELP: &str = "Space checks or unchecks. Checked: take it from the copy.";
pub const MERGE_COLUMN: &str = "What";
pub const COMBINE_BUTTON: &str = "&Combine";
pub const NOT_NOW_BUTTON: &str = "Not &now";
pub const UNDO_COMBINE: &str = "combining a copy";

pub fn combined(n: i32, who: Option<&str>) -> String {
    if n == 0 {
        "Nothing was taken from the copy. It's been put with the backups.".into()
    } else {
        format!(
            "Combined {} from the copy{}. The copy has been put with the backups.",
            count(n as i64, "thing", "things"),
            who.map_or(String::new(), |w| format!(" from {w}"))
        )
    }
}

pub const CONFLICT_NOTHING_NEW: &str = "The copy has nothing this budget doesn't already have. It's been put with the backups.";

fn payee_or_none(t: &Txn) -> &str {
    if t.payee.is_empty() { "(no payee)" } else { &t.payee }
}

pub fn merge_new_txn(b: &Budget, t: &Txn) -> String {
    let a = b.find_account(t.account_id.as_deref());
    format!(
        "New transaction: {}, {}{}, {}{}{}",
        payee_or_none(t),
        money::plain(t.amount),
        if t.amount < Decimal::ZERO { " out" } else { " in" },
        month_day(t.when()),
        a.map_or(String::new(), |a| format!(", in {}", a.name)),
        t.entered_by.as_deref().filter(|e| !e.is_empty()).map_or(String::new(), |e| format!(", entered by {e}"))
    )
}

pub fn merge_changed_txn(t: &Txn, mine: &Txn) -> String {
    format!(
        "Changed in both: {}, {}: the copy has {}{}; this budget has {}{}",
        payee_or_none(t),
        month_day(t.when()),
        money::plain(t.amount),
        if t.cleared { ", cleared" } else { "" },
        money::plain(mine.amount),
        if mine.cleared { ", cleared" } else { "" }
    )
}

pub fn merge_new_account(a: &Account) -> String {
    format!("New account: {}", a.name)
}

pub fn merge_changed_account(a: &Account) -> String {
    format!("Changed in both: the {} account's details", a.name)
}

pub fn merge_new_rec(r: &Recurring) -> String {
    format!("New bill or income: {}, {}", r.name, money::plain(r.amount))
}

pub fn merge_changed_rec(r: &Recurring) -> String {
    format!("Changed in both: {} (its amount, dates or details)", r.name)
}

pub fn merge_new_goal(g: &crate::model::Goal) -> String {
    format!("New goal: {}", g.name)
}

pub fn merge_changed_goal(g: &crate::model::Goal) -> String {
    format!("Changed in both: the {} goal", g.name)
}

// ----- a password for the budget -----
pub const MENU_PASSWORD: &str = "Pass&word...";
pub const HELP_PASSWORD: &str =
    "Sets a password for this budget, or changes or removes it. With a password, the budget and its backups can't be opened without it.";
pub const WRONG_PASSWORD: &str = "That password didn't open it. Check Caps Lock, and try again.";

pub fn file_locked(name: &str) -> String {
    format!("{name} is protected with a password.")
}

pub const PASSWORD_OPEN_TITLE: &str = "Password - Money Grove";
pub const PASSWORD_TITLE: &str = "Password - Money Grove";

pub fn password_open_text(name: &str, wrong: bool, hint: Option<&str>) -> String {
    let mut s = if wrong { format!("That password didn't open {name}. Check Caps Lock, and try again.") } else { format!("{name} is protected with a password.") };
    if wrong && let Some(h) = hint.filter(|h| !h.trim().is_empty()) {
        s += &format!(" Your hint: {h}");
    }
    s
}

pub const PASSWORD_LABEL: &str = "&Password:";
pub const OPEN_BUTTON: &str = "&Open";
pub const REMEMBER_PASSWORD_CHECK: &str = "&Remember the password on this computer";
pub const REMEMBER_PASSWORD_HELP: &str = "Windows keeps it safely for your Windows account, so this budget opens without asking on this computer. Anyone signed in to your Windows account could then open it. It's never kept in the budget file.";
pub const NEED_PASSWORD: &str = "Type the password.";
pub const PASSWORD_SET_TITLE: &str = "Set a password - Money Grove";
pub const PASSWORD_CHANGE_TITLE: &str = "Change the password - Money Grove";
pub const PASSWORD_SET_INTRO: &str = "A password keeps anyone else from opening this budget and its backups. Please write it down and keep it somewhere safe, such as with your important papers. If it's forgotten, Money Grove can't open the budget, and no one can get it back.";
pub const CURRENT_PASSWORD_LABEL: &str = "&Current password:";
pub const NEW_PASSWORD_LABEL: &str = "&New password:";
pub const PASSWORD_AGAIN_LABEL: &str = "Type it &again:";
pub const HINT_LABEL: &str = "&Hint (optional):";
pub const HINT_HELP: &str = "Something to jog your memory, shown when a wrong password is typed. It's kept only on this computer, never in the budget file. Choose something only you would understand, and never the password itself.";
pub const SET_PASSWORD_BUTTON: &str = "Set pass&word";
pub const CHANGE_PASSWORD_BUTTON: &str = "Change pass&word";
pub const PASSWORD_TOO_SHORT: &str = "Please use at least 4 characters. A longer password, such as a few words together, is safer.";
pub const PASSWORDS_DIFFER: &str = "The two passwords aren't the same. Type the new password twice, exactly the same.";
pub const HINT_HAS_PASSWORD: &str = "The hint has the password in it. Please choose a hint that only jogs your memory.";
pub const PASSWORD_CHANGE_CHOICE: &str = "Change the password";
pub const PASSWORD_REMOVE_CHOICE: &str = "Remove the password";
pub const PASSWORD_REMEMBER_CHOICE: &str = "Remember the password on this computer";
pub const PASSWORD_FORGET_CHOICE: &str = "Forget the password remembered on this computer";

pub fn password_manage_question(remembered: bool) -> String {
    format!("This budget has a password{}. What would you like to do?", if remembered { ", remembered on this computer" } else { "" })
}

pub const PASSWORD_REMOVE_TITLE: &str = "Remove the password - Money Grove";
pub const PASSWORD_REMEMBER_TITLE: &str = "Remember the password - Money Grove";
pub const PASSWORD_REMOVE_TEXT: &str = "Without a password, anyone with the budget file can open it. Type the current password to remove it.";
pub const PASSWORD_SET: &str =
    "Password set. This budget and its backups now need it to open. Please write it down and keep it somewhere safe.";
pub const PASSWORD_CHANGED: &str = "Password changed. The budget and its backups now open with the new password.";
pub const PASSWORD_REMOVED: &str = "Password removed. The budget and its backups open without one.";
pub const PASSWORD_REMEMBERED: &str = "The password is remembered on this computer.";
pub const PASSWORD_FORGOTTEN: &str = "This computer no longer remembers the password. Money Grove will ask for it next time.";

pub fn backups_not_changed(n: i32) -> String {
    format!(
        "{} couldn't be changed, because an earlier password locks {}",
        if n == 1 { "1 older backup".to_owned() } else { format!("{n} older backups") },
        if n == 1 { "it." } else { "them." }
    )
}

// ----- Money Grove's own voice -----
pub const YES_BUTTON: &str = "&Yes";
pub const NO_BUTTON: &str = "&No";
pub const MENU_OWN_VOICE: &str = "Speak with Money Grove's own &voice";
pub const HELP_OWN_VOICE: &str = "Turns Money Grove's own voice (a Windows voice) on or off, from anywhere, even in the middle of a form. Use it when the screen reader stops working. It doesn't silence your screen reader: if that's still talking, you'll hear both until you mute or unload it.";
pub const MENU_SAY_FOCUS: &str = "Say &where I am (own voice)";
pub const HELP_SAY_FOCUS: &str = "With Money Grove's own voice on: says the window and the field or row you're on.";
pub const OWN_VOICE_ON: &str = "Money Grove's own voice is on. Ctrl stops it. Ctrl+Alt+F says where you are, and Ctrl+Alt+V turns it off again.";
pub const OWN_VOICE_OFF: &str = "Back to your screen reader.";
pub const SCREEN_READER_GONE: &str = "No screen reader is running, so Money Grove is speaking for itself.";
pub const SCREEN_READER_BACK: &str = "Your screen reader is back, so Money Grove is using it again.";
pub const SET_VOICE_MODE: &str = "Speak &with:";
pub const SET_VOICE_MODE_HELP: &str = "Your screen reader, Money Grove's own voice, or its own voice whenever no screen reader is running. Ctrl+Alt+V turns the own voice on or off at any time. Money Grove never mutes your screen reader.";
pub const VOICE_MODE_CHOICES: [&str; 3] = ["My screen reader", "Money Grove's own voice", "Money Grove's own voice when no screen reader is running"];
pub const SET_VOICE_NAME: &str = "&Voice:";
pub const SET_VOICE_NAME_HELP: &str = "Which Windows voice Money Grove speaks with, when it speaks for itself.";
pub const NO_VOICES_HELP: &str = "No Windows voices were found on this computer.";
pub const WINDOWS_DEFAULT_VOICE: &str = "Windows' default voice";
pub const SET_BACKUP_VOICE: &str = "&Backup voice:";
pub const SET_BACKUP_VOICE_HELP: &str = "The voice Money Grove switches to when your voice can't speak: an online voice when the internet is down, or a voice that stopped working or was removed. It switches back by itself. An offline voice is the safest choice here.";

pub fn using_backup_voice(voice: &str, no_internet: bool) -> String {
    format!(
        "{} Using the backup voice.",
        if no_internet { format!("The internet isn't reachable, so {voice} can't speak.") } else { format!("{voice} isn't working right now.") }
    )
}

pub fn voice_is_back(voice: &str) -> String {
    format!("{voice} is back.")
}

pub const SET_VOICE_RATE: &str = "Voice spee&d:";
pub const SET_VOICE_RATE_HELP: &str = "How fast Money Grove's own voice speaks. Normal is the middle.";

pub fn rate_choice(r: i32) -> String {
    match r {
        0 => "Normal".into(),
        r if r < 0 => format!("{} slower", -r),
        r => format!("{r} faster"),
    }
}

pub const SET_VOICE_VOLUME: &str = "Voice v&olume:";
pub const SET_VOICE_VOLUME_HELP: &str = "How loud Money Grove's own voice is.";
pub const TRY_VOICE_BUTTON: &str = "&Try the voice";
pub const TRY_VOICE_HELP: &str = "Says a sentence with the voice, speed and volume chosen above.";
pub const TRY_VOICE_SAMPLE: &str = "This is Money Grove's own voice. Grow your own way.";
pub const ROLE_CHECK: &str = "check box";
pub const ROLE_RADIO: &str = "radio button";
pub const ROLE_BUTTON: &str = "button";
pub const ROLE_COMBO: &str = "combo box";
pub const ROLE_LIST: &str = "list";
pub const ROLE_TAB: &str = "tab";
pub const ROLE_EDIT: &str = "edit";
pub const ROLE_READ_ONLY: &str = "read-only text";
pub const STATE_CHECKED: &str = "checked";
pub const STATE_NOT_CHECKED: &str = "not checked";
pub const STATE_UNAVAILABLE: &str = "unavailable";
pub const BLANK: &str = "blank";
pub const NOTHING_SELECTED: &str = "nothing selected";
pub const LIST_EMPTY: &str = "empty";
pub const PASSWORD_FIELD: &str = "password";

pub fn of(i: i32, n: i32) -> String {
    format!("{i} of {n}")
}

pub fn items_count(n: i32) -> String {
    if n == 1 { "1 item".into() } else { format!("{n} items") }
}

pub fn char_said(ch: char) -> String {
    match ch {
        ' ' => "space".into(),
        '.' => "dot".into(),
        ',' => "comma".into(),
        '-' => "dash".into(),
        '$' => "dollar".into(),
        '/' => "slash".into(),
        '\'' => "apostrophe".into(),
        c if c.is_uppercase() => format!("cap {c}"),
        c => c.to_string(),
    }
}

pub const STAR_SAID: &str = "star";

pub fn deleted_said(text: &str) -> String {
    let mut cs = text.chars();
    match (cs.next(), cs.next()) {
        (Some(c), None) => format!("{} deleted", char_said(c)),
        _ => format!("{text} deleted"),
    }
}

// ----- the practice budget, and a volume for each sound -----
pub fn sound_volume_name(sound: &str) -> String {
    format!("{sound} volume")
}

pub const SOUND_VOLUME_HELP: &str = "How loud this sound plays. 100 percent is as it was made. Changing it plays the sound at the new volume.";

pub fn volume_choice(percent: i32) -> String {
    format!("{percent} percent{}", if percent == 100 { " (as made)" } else { "" })
}

pub const PRACTICE_FILE_NAME: &str = "Practice budget.moneygrove";
pub const PRACTICE_NAME: &str = "Practice budget";
pub const MENU_PRACTICE: &str = "&Practice budget...";
pub const HELP_PRACTICE: &str = "Opens a made-up budget to try everything in. Nothing in it is real money, and your own budget isn't touched.";
pub const MENU_LEAVE_PRACTICE: &str = "Lea&ve the practice budget";
pub const HELP_LEAVE_PRACTICE: &str = "Goes back to your own budget.";
pub const MENU_RESTART_PRACTICE: &str = "Start the practice bud&get over";
pub const HELP_RESTART_PRACTICE: &str = "Throws away the changes made in the practice budget and starts a fresh one.";
pub const PRACTICE_ITEM: &str = "Try the practice budget: a made-up budget to learn and try things in";
pub const PRACTICE_HOME_ITEM: &str = "Practice budget: nothing here is real money. Press Enter to leave it and go back to your own budget.";
pub const PRACTICE_OPENED: &str = "Practice budget. Nothing here is real money, so try anything. File, Leave the practice budget goes back to your own.";
pub const PRACTICE_TITLE: &str = "Practice budget - Money Grove";
pub const PRACTICE_AGAIN_QUESTION: &str = "You've used the practice budget before. Pick up where you left off, or start a fresh one?";
pub const PRACTICE_AGAIN_CHOICES: [&str; 2] = ["Pick up where I left off", "Start a fresh practice budget"];
pub const PRACTICE_RESTART_QUESTION: &str = "Start the practice budget over? Everything you changed in it is thrown away, and a fresh one starts. Your own budget isn't touched.";

pub fn practice_left_to(budget: &str) -> String {
    format!("Left the practice budget. Back in {budget}.")
}

pub const PRACTICE_LEFT: &str = "Left the practice budget.";
pub const REPEATS_BUTTON: &str = "&Repeats...";
pub const REPEATS_BUTTON_HELP: &str = "Saves this transaction, then opens how it repeats: how often, the next date and the usual amount. Changes there are for the times still to come.";
pub const MAKE_REPEAT_BUTTON: &str = "Make it &repeat...";
pub const MAKE_REPEAT_BUTTON_HELP: &str = "Saves this transaction, then sets up a bill, income or repeating transfer from it, starting with the next time.";

pub fn repeat_title(name: &str) -> String {
    format!("How {} repeats - Money Grove", if name.trim().is_empty() { "it" } else { name })
}

pub const REPEAT_INTRO: &str = "The transaction is saved. Now set up how it repeats: this is filled in from the transaction, starting with the next time. Check how often and the next date, then Save. Cancel keeps the transaction without making it repeat.";
pub const NEW_REC_TITLE: &str = "New bill or income - Money Grove";

pub fn edit_rec_title(name: &str) -> String {
    format!("Change {name} - Money Grove")
}

pub const REC_KIND_LABEL: &str = "&Kind:";
pub const REC_NAME_LABEL: &str = "&Name:";
pub const REC_AMOUNT_LABEL: &str = "&Amount:";
pub const REC_VARIES_CHECK: &str = "The amount &changes each time (this is an estimate)";
pub const SUGGEST_BUTTON: &str = "Su&ggest from recent payments";
pub const REC_ACCOUNT_BILL_LABEL: &str = "Paid &from:";
pub const REC_ACCOUNT_INCOME_LABEL: &str = "Paid &into:";
pub const REC_ACCOUNT_TRANSFER_LABEL: &str = "Move &from:";
pub const REC_TO_LABEL: &str = "Move t&o:";
pub const REC_CATEGORY_LABEL: &str = "Ca&tegory (optional):";
pub const REC_FREQUENCY_LABEL: &str = "&Repeats:";
pub const REC_FIRST_DATE_LABEL: &str = "Next &date:";
pub const REC_FIRST_DAY_LABEL: &str = "First da&y of the month:";
pub const REC_SECOND_DAY_LABEL: &str = "Second day of the month:";
pub const REC_SECOND_IS_LAST_CHECK: &str = "Second day is the &last day of the month";
pub const REC_LAST_DAY_CHECK: &str = "Use the &last day of the month";
pub const REC_FIRST_OF_MONTH_CHECK: &str = "Use the f&irst day of the month";
pub const REC_EVERY_LABEL: &str = "E&very:";
pub const REC_UNIT_LABEL: &str = "&Unit:";
pub const REC_WEEKEND_LABEL: &str = "If it falls on a &weekend or bank holiday:";
pub const REC_REMIND_LABEL: &str = "Remind me, days a&head:";
pub const REC_AUTOPAY_CHECK: &str = "Auto&pay (the bank or company takes it by itself)";
pub const UNITS: [&str; 3] = ["days", "weeks", "months"];

pub fn unit_name(u: &str) -> &'static str {
    match u {
        "days" => "Days",
        "weeks" => "Weeks",
        _ => "Months",
    }
}

pub const NEED_REC_NAME: &str = "Please give it a name, such as Electric or Paycheck.";
pub const NEED_REC_AMOUNT: &str = "Please type the amount, such as 85.00. For a bill that changes, type your best estimate.";
pub const NEED_REC_ACCOUNT: &str = "Please choose the account.";
pub const NEED_REC_TO_ACCOUNT: &str = "Please choose a different account to move the money to.";

pub fn suggested(amount: &str, n: usize) -> String {
    format!("Suggested {amount}, the average of the last {}.", if n == 1 { "payment".to_owned() } else { format!("{n} payments") })
}

pub const NOTHING_TO_SUGGEST: &str = "There are no earlier payments with this name to suggest from yet. Type your best estimate.";
pub const THIS_TIME_OR_FROM_NOW: &str = "You changed this. Should the change apply to this time only, or from now on?";
pub const THIS_TIME_ONLY: &str = "This time only";
pub const FROM_NOW_ON: &str = "From now on";

// Commands and menus
pub const MENU_BILLS: &str = "&Bills";
pub const MENU_BILLS_SCREEN: &str = "&Bills and income";
pub const HELP_BILLS_SCREEN: &str = "Open the list of bills, income and repeating transfers.";
pub const MENU_NEW_REC: &str = "&New bill or income...";
pub const HELP_NEW_REC: &str = "Add a bill, a paycheck or other income, or a repeating transfer.";
pub const MENU_EDIT_REC: &str = "&Edit...";
pub const HELP_EDIT_REC: &str = "Change the selected bill or income.";
pub const MENU_MARK_PAID: &str = "Mark &paid or received";
pub const HELP_MARK_PAID: &str = "Mark the selected bill paid, or income received, as a transaction waiting to clear. Press it again to take the payment back, while it hasn't cleared and the next one isn't due yet.";
pub const MENU_BILL_CLEAR: &str = "&Clear or unclear the last payment";
pub const HELP_BILL_CLEAR: &str = "Mark the selected bill's last payment cleared, or not cleared.";

pub fn amount_prompt_title(r: &Recurring) -> String {
    format!("{} - Money Grove", if r.is_income() { format!("Mark {} received", r.name) } else { format!("Mark {} paid", r.name) })
}

pub const MARK_PAID_BUTTON: &str = "Mark &paid";
pub const MARK_RECEIVED_BUTTON: &str = "Mark &received";
pub const UNDO_TAKE_BACK: &str = "take back payment";

pub fn taken_back(r: &Recurring, account: &str, total: &str) -> String {
    format!(
        "{} {account} total balance {total}. {}{}{} again.",
        if r.is_income() { format!("{} receipt taken back.", r.name) } else { format!("{} payment taken back.", r.name) },
        r.name,
        if r.is_income() { " is expected " } else { " is due " },
        when(schedule::due(r))
    )
}

pub fn no_payment_to_clear(name: &str) -> String {
    format!("{name} has no payment to clear yet. Press P to mark it paid.")
}

pub fn payment_cleared_echo(name: &str, cleared: bool) -> String {
    format!("{name}{}", if cleared { " payment cleared." } else { " payment marked not cleared." })
}

pub const MENU_SKIP: &str = "S&kip this time";
pub const HELP_SKIP: &str = "Skip the next occurrence of the selected bill or income, without changing the rest.";
pub const MENU_POSTPONE: &str = "Postpone this &time...";
pub const HELP_POSTPONE: &str = "Move the next occurrence to another date, without changing the rest.";
pub const MENU_PAUSE: &str = "Pa&use or resume";
pub const HELP_PAUSE: &str = "Pause the selected bill or income, or start it again.";
pub const MENU_END_REC: &str = "E&nd this...";
pub const HELP_END_REC: &str = "Stop the selected bill or income from repeating. Past payments are kept. Ctrl+Z brings it back.";
pub const MENU_MAKE_REPEAT: &str = "Make it &repeat...";
pub const HELP_MAKE_REPEAT: &str = "Turn the selected transaction into a bill, income or transfer that repeats.";
pub const MENU_DISMISS_NOTE: &str = "Dismiss note";

fn next_word(r: &Recurring, cap: bool) -> &'static str {
    match (r.is_income(), cap) {
        (true, false) => "next expected ",
        (false, false) => "next due ",
        (true, true) => "Next expected ",
        (false, true) => "Next due ",
    }
}

/// A bill or income said to be already paid when it was added: its payment went into the account.
pub fn past_payment_added(r: &Recurring, day: NaiveDate, account: &str, balance: &str) -> String {
    let amount = money::plain(r.amount);
    let day = month_day(day);
    if r.is_income() {
        format!("The {amount} that came in on {day} has been added to {account}. {balance}")
    } else if r.is_transfer() {
        format!("The {amount} moved on {day} has been taken from {account}. {balance}")
    } else {
        format!("The {amount} paid on {day} has been taken from {account}. {balance}")
    }
}

pub fn rec_added(r: &Recurring) -> String {
    format!("{} added, {}, {}{}.", r.name, rec_amount(r), next_word(r, false), when(schedule::due(r)))
}

pub const PAST_DATE_TITLE: &str = "Date already passed - Money Grove";

pub fn past_date_question(r: &Recurring, d: NaiveDate) -> String {
    format!("The date for {}, {}, has already passed. {}", r.name, day_name_date(d), if r.is_income() { "Did that one come in?" } else { "Has that one been paid?" })
}

pub fn past_date_done(r: &Recurring, next: NaiveDate) -> String {
    format!("{}{}", if r.is_income() { "Yes, it came in. Next expected " } else { "Yes, it's paid. Next due " }, day_name_date(next))
}

pub fn past_date_owed(r: &Recurring) -> &'static str {
    if r.is_income() { "No, it hasn't come in yet" } else { "No, it still needs paying" }
}

pub fn rec_saved(name: &str) -> String {
    format!("{name} saved.")
}

pub fn marked_paid_echo(r: &Recurring, amount: Decimal) -> String {
    format!("{}{}{}, waiting to clear.", r.name, if r.is_income() { " received, " } else { " marked paid, " }, money::plain(amount))
}

pub fn marked_paid_info(r: &Recurring, account: &str, total: &str) -> String {
    format!(
        "{account} total balance {total}. {}",
        if r.paused { String::new() } else { format!("{}{}.", next_word(r, true), when(schedule::due(r))) }
    )
}

pub fn skipped(r: &Recurring, was: NaiveDate) -> String {
    format!("Skipped {}. {} is next {}{}.", day_name_date(was), r.name, if r.is_income() { "expected " } else { "due " }, when(schedule::due(r)))
}

pub fn postpone_question(r: &Recurring) -> String {
    format!("Move this time's {} to which date? The rest of the schedule stays the same.", r.name)
}

pub const POSTPONE_DATE_LABEL: &str = "New &date:";

pub fn postponed(r: &Recurring) -> String {
    format!("{} moved to {}, this time only.", r.name, day_name_date(schedule::due(r)))
}

pub fn paused_said(n: &str) -> String {
    format!("{n} is paused. It stays in the list and won't come due until you resume it.")
}

pub fn resumed_said(r: &Recurring) -> String {
    format!("{} resumed, {}{}.", r.name, next_word(r, false), when(schedule::due(r)))
}

pub fn end_rec_question(n: &str) -> String {
    format!("End {n}? It won't repeat any more. Payments already made stay in your accounts. Ctrl+Z brings it back.")
}

pub fn rec_ended(n: &str) -> String {
    format!("{n} ended. Ctrl+Z brings it back.")
}

pub fn no_rec_account(n: &str) -> String {
    format!("The account for {n} is closed or missing. Edit it to choose another account.")
}

pub const CHOOSE_BILL_FIRST: &str = "Move to a bill or income first.";
pub const HAPPENS_LABEL: &str = "&Happens:";
pub const HAPPENS_ONCE: &str = "Just once";
pub const HAPPENS_REPEATS: &str = "Repeats (set it up next)";
pub const UNDO_ADD_REC: &str = "add bill or income";
pub const UNDO_EDIT_REC: &str = "change bill or income";
pub const UNDO_MARK_PAID: &str = "mark paid";
pub const UNDO_SKIP: &str = "skip";
pub const UNDO_POSTPONE: &str = "postpone";
pub const UNDO_PAUSE: &str = "pause or resume";
pub const UNDO_END_REC: &str = "end bill or income";
pub const UNDO_DISMISS_NOTE: &str = "dismiss note";
pub const UNDO_REC_ACCOUNT: &str = "change bill account";

pub fn quick_next_bill(r: &Recurring) -> String {
    format!("Next bill: {}, {}, due {}.", r.name, rec_amount(r), when(schedule::due(r)))
}

pub fn close_rec_question(r: &Recurring, account: &str) -> String {
    let how = if r.is_income() {
        "arrives in"
    } else if r.is_transfer() {
        "moves money with"
    } else {
        "is paid from"
    };
    format!("{} {how} {account}. What should happen to it?", r.name)
}

pub const CLOSE_REC_PAUSE: &str = "Pause it";
pub const CLOSE_REC_OTHER: &str = "Use another account";
pub const CLOSE_REC_END: &str = "End it";

pub fn which_account_for(n: &str) -> String {
    format!("Which account should {n} use now?")
}

// ----- baskets -----
pub fn month_name(key: &str) -> String {
    month_year(crate::baskets::month_start(key))
}

pub fn screen_baskets(month: &str) -> String {
    format!("Baskets, {}", month_name(month))
}

pub const SCREEN_GOALS: &str = "Goals";
pub const BASKETS_LIST_NAME: &str = "Baskets";
pub const GOALS_LIST_NAME: &str = "Goals";

pub fn pad(a: Vec<String>, n: usize) -> Vec<String> {
    let mut r = a;
    while r.len() < n {
        r.push(String::new());
    }
    r
}

pub fn basket_columns(style: &str) -> Vec<&'static str> {
    use crate::model::budget_styles as bs;
    match style {
        bs::BASKETS => vec!["Basket", "Usual amount", "Carried in", "Put in", "Came in", "Moved", "Spent", "Left", "Note"],
        bs::LIMITS => vec!["Basket", "Limit", "Came in", "Spent", "Left", "Note"],
        _ => vec!["Category", "Came in", "Spent"],
    }
}

pub fn basket_row_texts(b: &Budget, basket: &str, month: &str, style: &str) -> Vec<String> {
    use crate::{baskets as bk, model::budget_styles as bs};
    let spent = bk::spent(b, basket, month);
    let came = bk::came_in(b, basket, month);
    let expected = if bk::uses_plans(b) { bk::expected_counted(b, basket, month) } else { bk::expected(b, basket, month) };
    let came_text = format!("{}{}", money::show(came), if expected != Decimal::ZERO { format!(", {} expected", money::plain(expected)) } else { String::new() });
    if style != bs::BASKETS && style != bs::LIMITS {
        return vec![basket.to_owned(), came_text, money::show(spent)];
    }
    let left = bk::left(b, basket, month);
    let over_by = bk::shortfall(b, basket, month);
    let mut note = if over_by > Decimal::ZERO && bk::has_plan(b, basket, month) { format!("Over plan by {}", money::plain(over_by)) } else { String::new() };
    if style == bs::LIMITS {
        return vec![
            basket.to_owned(),
            money::show(bk::set_aside(b, basket, month) + bk::moved_in(b, basket, month)),
            came_text,
            money::show(spent),
            money::show(left),
            note,
        ];
    }
    let moved = bk::moved_in(b, basket, month);
    let needs = if bk::fills_by_hand(b, month) { bk::needs(b, basket, month) } else { Decimal::ZERO };
    let ripening = bk::ripening(b, basket, month);
    if ripening > Decimal::ZERO {
        note = if note.is_empty() { format!("{} ripening", money::plain(ripening)) } else { format!("{note}, {} ripening", money::plain(ripening)) };
    } else if note.is_empty() && needs > Decimal::ZERO && !bk::is_ripening(b, month) {
        note = format!("Needs {} to be full", money::plain(needs));
    }
    if crate::pictures::spoken() {
        note = add_picture_words(&note, &crate::pictures::basket_picture_words(b, basket, month));
    }
    vec![
        basket.to_owned(),
        money::show(bk::usual(b, basket, month)),
        money::show(bk::carried(b, basket, month)),
        money::show(bk::put_in(b, basket, month)),
        came_text,
        format!("{}{}", if moved > Decimal::ZERO { "+" } else { "" }, money::show(moved)),
        money::show(spent),
        money::show(left),
        note,
    ]
}

/// Adds a picture's words to a row's note.
pub fn add_picture_words(note: &str, words: &str) -> String {
    if note.is_empty() { words.to_owned() } else { format!("{note}; {words}") }
}

pub fn not_in_basket_row(amount: Decimal, columns: usize, ripening: Decimal) -> Vec<String> {
    let mut text = if amount >= Decimal::ZERO {
        format!("Not in a basket yet: {}", money::show(amount))
    } else {
        format!("Put in baskets more than you have, by {}", money::plain(amount))
    };
    if ripening > Decimal::ZERO {
        text += &format!(". Ripening: {}", money::show(ripening));
    }
    pad(vec![text], columns)
}

// ----- ripening -----
pub fn ripe_covered(basket: &str, put: Decimal) -> String {
    format!("Moved {} that wasn't in a basket into {basket} to cover it.", money::plain(put))
}

pub fn from_ripening(basket: &str, took: Decimal, still: Decimal) -> String {
    format!(
        "{basket} went {} past what's in it. That comes out of its ripening money, so {} is still ripening.",
        money::plain(took),
        money::plain(still)
    )
}

pub fn ripening_in_all(total: Decimal) -> String {
    format!("Ripening in your baskets: {}.", money::plain(total))
}

pub const UNDO_RIPE_COVER: &str = "covering a basket with money not in a basket";

pub fn fill_ready(not_in_basket: Decimal, ready: Decimal) -> String {
    if not_in_basket < Decimal::ZERO {
        return format!("Baskets already hold {} more than you have.", money::plain(-not_in_basket));
    }
    if ready < not_in_basket {
        return format!(
            "Not in a basket now: {}. Ready to put in baskets, keeping your safety buffer: {}.",
            money::plain(not_in_basket),
            money::plain(ready)
        );
    }
    format!("Not in a basket now: {}.", money::plain(not_in_basket))
}

pub fn ripe_choice(total: Decimal, baskets: i32) -> String {
    if total <= Decimal::ZERO {
        return "&Pick ripe fruit into baskets (nothing is ripening, or there's no money ready yet)".into();
    }
    format!("&Pick ripe fruit into baskets: {} into {}", money::plain(total), count(baskets as i64, "basket", "baskets"))
}

pub const NO_BASKETS_YET: &str = "No baskets yet. Add categories from the Baskets menu, under Categories.";
pub const UNDECIDED_NOTE: &str =
    "You haven't chosen a budgeting style yet, so this shows what was spent. Choose one from the Baskets menu, under Budgeting style.";

pub fn basket_details(b: &Budget, basket: &str, month: &str) -> String {
    use crate::{baskets as bk, model::budget_styles as bs};
    let style = bk::style(b);
    let spent = bk::spent(b, basket, month);
    let came = bk::came_in(b, basket, month);
    let expected = if bk::uses_plans(b) { bk::expected_counted(b, basket, month) } else { bk::expected(b, basket, month) };
    let expected_text = if expected != Decimal::ZERO { format!("{} still expected", money::plain(expected)) } else { String::new() };
    let spent_text =
        if spent >= Decimal::ZERO { format!("spent {}", money::plain(spent)) } else { format!("refunds of {} more than spending", money::plain(spent)) };
    if !bk::uses_plans(b) {
        return format!(
            "{basket}, {}: {}{}{spent_text}.",
            month_name(month),
            if came != Decimal::ZERO { format!("{} came in, ", money::plain(came)) } else { String::new() },
            if expected != Decimal::ZERO { format!("{expected_text}, ") } else { String::new() }
        );
    }
    let set = bk::set_aside(b, basket, month);
    let moved = bk::moved_in(b, basket, month);
    let carried = bk::carried(b, basket, month);
    let left = bk::left(b, basket, month);
    let mut parts = Vec::new();
    let by_hand = bk::fills_by_hand(b, month);
    if by_hand {
        parts.push(format!("{basket}, {}: usual amount {}", month_name(month), money::plain(set)));
        let put_in = bk::put_in(b, basket, month);
        if put_in != Decimal::ZERO {
            parts.push(format!("put in {}", money::plain(put_in)));
        }
    } else {
        parts.push(format!("{basket}, {}: {}{}", month_name(month), if style == bs::LIMITS { "limit " } else { "set aside " }, money::plain(set)));
    }
    if moved != Decimal::ZERO {
        parts.push(format!("{}{}", if moved > Decimal::ZERO { "moved in " } else { "moved out " }, money::plain(moved)));
    }
    if carried != Decimal::ZERO {
        parts.push(format!("carried in {}", money::plain(carried)));
    }
    if came != Decimal::ZERO {
        parts.push(format!("{} came in", money::plain(came)));
    }
    if expected != Decimal::ZERO {
        parts.push(expected_text);
    }
    parts.push(spent_text);
    parts.push(if left >= Decimal::ZERO { format!("{} left", money::plain(left)) } else { format!("{} over plan", money::plain(-left)) });
    let need = if by_hand { bk::needs(b, basket, month) } else { Decimal::ZERO };
    let ripening = bk::ripening(b, basket, month);
    if ripening > Decimal::ZERO {
        parts.push(format!("{} ripening, picked in when the money is there", money::plain(ripening)));
    } else if need > Decimal::ZERO && !bk::is_ripening(b, month) {
        parts.push(format!("needs {} to be back to its usual amount", money::plain(need)));
    }
    let resets = bk::find(b, basket).is_some_and(|c| c.resets_each_month);
    if by_hand {
        parts.push(if resets { "what's left goes back to money not in a basket at the end of the month" } else { "what's left stays in the basket" }.into());
    } else {
        parts.push(if resets { "starts fresh each month" } else { "unspent money rolls over" }.into());
    }
    format!("{}.", parts.join(", "))
}

pub fn basket_said(b: &Budget, basket: &str, month: &str) -> String {
    let left = crate::baskets::left(b, basket, month);
    format!(
        "{basket}: {} in {}.",
        if left >= Decimal::ZERO { format!("{} left", money::plain(left)) } else { format!("{} over plan", money::plain(-left)) },
        month_name(month)
    )
}

pub fn basket_moved_plain(amount: Decimal, from: &str, to: &str) -> String {
    format!("Moved {} from {from} to {to}.", money::plain(amount))
}

pub fn undecided_or_tracking(style: &str) -> String {
    if style.is_empty() {
        UNDECIDED_NOTE.into()
    } else {
        "Tracking only: this shows what was spent in each category. You can choose baskets or spending limits from the Baskets menu, under Budgeting style.".into()
    }
}

pub fn now_over_plan(basket: &str, over: Decimal) -> String {
    format!("{basket} is now {} over plan this month.", money::plain(over))
}

pub fn basket_dialog_title(basket: &str, month: &str) -> String {
    format!("{basket}, {} - Money Grove", month_name(month))
}

pub fn basket_dialog_intro(b: &Budget, basket: &str, month: &str) -> String {
    if crate::baskets::fills_by_hand(b, month) {
        return format!(
            "The usual amount is what this basket is filled back up to when money comes in. Setting it doesn't put money in the basket: you're asked when income comes in, or choose Fill baskets from the Baskets menu. {}",
            basket_details(b, basket, month)
        );
    }
    format!("This amount continues each month from {} until you change it. {}", month_name(month), basket_details(b, basket, month))
}

pub const USUAL_LABEL: &str = "&Usual amount:";
pub const STAYS_CHECK: &str = "What's left &stays in the basket at the end of the month (unchecked: it goes back to money not in a basket)";
pub const SET_ASIDE_LABEL: &str = "&Set aside each month:";
pub const LIMIT_LABEL: &str = "&Limit each month:";
pub const ROLLS_OVER_CHECK: &str = "Unspent money &rolls over to next month";

pub fn basket_amount_said(basket: &str, amount: Decimal, month: &str, limits: bool) -> String {
    format!("{basket}{}{} a month from {}.", if limits { " limit " } else { " set aside " }, money::plain(amount), month_name(month))
}

pub fn basket_usual_said(basket: &str, amount: Decimal) -> String {
    format!("{basket} usual amount {}. Money goes in when you fill baskets.", money::plain(amount))
}

pub fn undo_set_amount(basket: &str) -> String {
    format!("set amount for {basket}")
}

pub const MOVE_BASKET_TITLE: &str = "Move money between baskets - Money Grove";
pub const MOVE_FROM_LABEL: &str = "&From:";
pub const MOVE_TO_LABEL: &str = "&To:";
pub const MOVE_BUTTON: &str = "&Move";
pub const MOVE_SAME_PLACE: &str = "Please choose two different places.";

pub fn basket_moved(amount: Decimal, from: &str, to: &str, month: &str) -> String {
    format!("Moved {} from {from} to {to} for {}.", money::plain(amount), month_name(month))
}

pub const UNDO_MOVE_BASKET: &str = "move money between baskets";

pub fn month_said(month: &str, _baskets: i32) -> String {
    format!("{}.", month_name(month))
}

pub const CHOOSE_BASKET_FIRST: &str = "Move to a basket first.";
pub const NEED_TWO_BASKETS: &str = "Moving money needs at least two baskets. Add categories from the Baskets menu, under Categories.";
pub const OVER_PLAN_TITLE: &str = "Over plan - Money Grove";

pub fn over_plan_question(basket: &str, over: Decimal) -> String {
    format!("{basket} is {} over plan this month. What would you like to do?", money::plain(over))
}

pub const OVER_PLAN_CHOICES: [&str; 3] = ["Move money from another basket", "Raise the amount", "Leave it"];

// ----- budgeting style -----
pub const STYLE_TITLE: &str = "Budgeting style - Money Grove";
pub const STYLE_QUESTION: &str = "How would you like to budget? Baskets: when money comes in, put it in baskets for what it's for, and spending takes it out; spent money is gone until more comes in. Baskets are the same idea as envelopes. Spending limits: give each category a limit for the month. Tracking only: just see what you spent. Switching later never deletes anything; it only changes how the same information is shown.";
pub const STYLE_CHOICES: [&str; 4] = ["Baskets", "Spending limits", "Tracking only", "Decide later"];
pub const STYLE_VALUES: [&str; 4] = ["baskets", "limits", "tracking", ""];

pub fn style_said(style: &str) -> String {
    let i = STYLE_VALUES.iter().position(|s| *s == style).unwrap_or(0);
    format!("Budgeting style: {}.", STYLE_CHOICES[i].to_lowercase())
}

pub const STEP_STYLE: &str = "Budgeting style";
pub const UNDO_STYLE: &str = "change budgeting style";

// ----- categories -----
pub const CATEGORIES_TITLE: &str = "Categories - Money Grove";
pub const CATEGORIES_INTRO: &str = "Each top-level category is a basket. A subcategory, such as Groceries: Milk, is part of its parent's basket. Hidden categories stay on past transactions but aren't offered for new ones. Enter changes the selected category, Delete hides or shows it, and Shift+Delete deletes it for good.";
pub const CATEGORIES_LIST_LABEL: &str = "&Categories:";
pub const ADD_CATEGORY_BUTTON: &str = "&Add...";
pub const CHANGE_CATEGORY_BUTTON: &str = "C&hange...";
pub const MERGE_CATEGORY_BUTTON: &str = "&Merge into...";
pub const HIDE_CATEGORY_BUTTON: &str = "Hi&de or show";

pub fn category_list_text(c: &crate::model::Category) -> String {
    let mut notes = Vec::new();
    // "Income (income)" reads twice, so the note is left off when the name already says it.
    if c.income && !c.name.to_lowercase().contains("income") {
        notes.push("income");
    }
    if c.hidden {
        notes.push("hidden");
    }
    if !c.is_sub() && !c.income && c.resets_each_month {
        notes.push("starts fresh each month");
    }
    format!("{}{}{}", if c.is_sub() { "    " } else { "" }, c.name, if notes.is_empty() { String::new() } else { format!(" ({})", notes.join(", ")) })
}

pub const NEW_CATEGORY_TITLE: &str = "New category - Money Grove";

pub fn change_category_title(n: &str) -> String {
    format!("Change {n} - Money Grove")
}

pub const CATEGORY_NAME_LABEL: &str = "&Name:";
pub const CATEGORY_PARENT_LABEL: &str = "&Part of:";
pub const NO_PARENT: &str = "Nothing (it's a basket of its own)";
pub const INCOME_CHECK: &str = "This is for &income (not a basket)";
pub const CATEGORY_HELP: &str = "Choosing \"Part of\" makes this a subcategory that shares that basket. Renaming a category changes it on every transaction and bill that uses it.";
pub const NEED_CATEGORY_NAME: &str = "Please give the category a name, without a colon.";

pub fn undo_add_category(n: &str) -> String {
    format!("add category {n}")
}

pub fn undo_change_category(n: &str) -> String {
    format!("change category {n}")
}

pub fn undo_merge_category(a: &str, b: &str) -> String {
    format!("merge {a} into {b}")
}

pub fn undo_hide_category(n: &str) -> String {
    format!("hide category {n}")
}

pub fn undo_show_category(n: &str) -> String {
    format!("show category {n}")
}

pub fn category_added(n: &str) -> String {
    format!("{n} added.")
}

pub fn category_saved(n: &str) -> String {
    format!("{n} saved.")
}

pub fn merge_title(n: &str) -> String {
    format!("Merge {n} - Money Grove")
}

pub fn merge_question(n: &str) -> String {
    format!("Merge {n} into which category? Every transaction, bill and basket amount in {n} moves to the one you choose.")
}

pub fn category_merged(a: &str, b: &str) -> String {
    format!("{a} merged into {b}. Ctrl+Z undoes it.")
}

pub fn category_hidden(n: &str) -> String {
    format!("{n} hidden.")
}

pub fn category_shown(n: &str) -> String {
    format!("{n} shown again.")
}

// ----- goals -----
pub fn goal_kind_name(k: &str) -> &'static str {
    use crate::model::goal_kinds as gk;
    match k {
        gk::DEBT => "Paying down a debt",
        gk::EMERGENCY => "Emergency fund",
        gk::BILL => "Upcoming bill",
        _ => "Saving up for something",
    }
}

pub const GOAL_COLUMNS: [&str; 7] = ["Goal", "Kind", "Saved", "Target", "Progress", "Account", "By"];

pub fn goal_row_texts(b: &Budget, g: &crate::model::Goal) -> Vec<String> {
    use crate::goals;
    let a = b.find_account(g.account_id.as_deref());
    vec![
        g.name.clone(),
        goal_kind_name(&g.kind).to_owned(),
        money::show(goals::saved(b, g)),
        money::show(g.target),
        format!(
            "{} percent{}",
            goals::percent(b, g),
            if crate::pictures::spoken() { format!(", {}", goal_stage_words(crate::pictures::goal_stage(b, g))) } else { String::new() }
        ),
        a.map_or(String::new(), |a| format!("{}{}", a.name, if g.whole_account { " (whole account)" } else { "" })),
        g.target_date.as_deref().filter(|d| !d.is_empty()).map_or(String::new(), |d| money::show_date(crate::model::parse_date(d))),
    ]
}

/// The goal's tree stage, as its picture shows it: "a sprout".
pub fn goal_stage_words(stage: i32) -> &'static str {
    match stage {
        3 => "a full tree",
        2 => "a small tree",
        1 => "a sprout",
        _ => "a seed",
    }
}

pub fn not_in_goal_row(a: &Account, amount: Decimal, columns: usize) -> Vec<String> {
    pad(vec![format!("{}: not in a goal", a.name), String::new(), money::show(amount)], columns)
}

pub const NO_GOALS_YET: &str = "No goals yet. Press N to add one.";

pub fn goal_progress(b: &Budget, g: &crate::model::Goal) -> String {
    use crate::goals;
    let done = if g.kind == crate::model::goal_kinds::DEBT { " paid down" } else { "" };
    format!("{}: {}{done} of {}, {} percent.", g.name, money::plain(goals::saved(b, g)), money::plain(g.target), goals::percent(b, g))
}

pub fn goal_details(b: &Budget, g: &crate::model::Goal) -> String {
    let a = b.find_account(g.account_id.as_deref());
    let mut s = format!(
        "{} {}{}.",
        goal_progress(b, g),
        goal_kind_name(&g.kind),
        a.map_or(String::new(), |a| format!(", in {}{}", a.name, if g.whole_account { ", using the whole account" } else { "" }))
    );
    if let Some(d) = g.target_date.as_deref().filter(|d| !d.is_empty()) {
        s += &format!(" Target date {}.", money::say_date(crate::model::parse_date(d)));
    }
    if let Some((per, months)) = crate::goals::monthly_to_date(b, g) {
        s += &format!(
            " About {} a month for the {} reaches it.",
            money::plain(per),
            if months == 1 { "next month".to_owned() } else { format!("next {months} months") }
        );
    }
    if let Some(r) = b.find_recurring(g.recurring_id.as_deref()) {
        s += &format!(" For the bill {}.", r.name);
    }
    s
}

pub fn not_in_goal_details(a: &Account, amount: Decimal) -> String {
    format!("{}: {} isn't in a goal. That's fine; press M to move some into a goal.", a.name, money::plain(amount))
}

pub fn goal_reached_said(g: &crate::model::Goal) -> String {
    format!("{} reached its goal of {}.", g.name, money::plain(g.target))
}

pub const NEW_GOAL_TITLE: &str = "New goal - Money Grove";

pub fn change_goal_title(n: &str) -> String {
    format!("Change {n} - Money Grove")
}

pub const GOAL_KIND_LABEL: &str = "&Kind:";
pub const GOAL_NAME_LABEL: &str = "&Name:";
pub const GOAL_TARGET_LABEL: &str = "&Target amount:";
pub const GOAL_DEBT_TARGET_LABEL: &str = "&Amount to pay down:";
pub const GOAL_BILL_LABEL: &str = "&Bill:";
pub const GOAL_ACCOUNT_LABEL: &str = "In a&ccount:";
pub const GOAL_WHOLE_CHECK: &str = "This goal uses the &whole account";
pub const GOAL_HAS_DATE_CHECK: &str = "It has a target &date";
pub const GOAL_DATE_LABEL: &str = "&Reach it by:";
pub const NEED_GOAL_NAME: &str = "Please give the goal a name, such as Vacation.";
pub const NEED_GOAL_TARGET: &str = "Please type the target amount, such as 1000.";

pub fn goal_added(b: &Budget, g: &crate::model::Goal) -> String {
    format!("{} added. {}", g.name, goal_progress(b, g))
}

pub fn goal_saved(n: &str) -> String {
    format!("{n} saved.")
}

pub fn undo_add_goal(n: &str) -> String {
    format!("add goal {n}")
}

pub fn undo_change_goal(n: &str) -> String {
    format!("change goal {n}")
}

pub fn undo_end_goal(n: &str) -> String {
    format!("end goal {n}")
}

pub const UNDO_MOVE_GOAL: &str = "move money between goals";

pub fn end_goal_question(n: &str) -> String {
    format!("End the goal {n}? The money stays in its account and simply isn't in a goal any more. Ctrl+Z brings the goal back.")
}

pub fn goal_ended(n: &str) -> String {
    format!("{n} ended. Its money is still in the account. Ctrl+Z brings it back.")
}

pub const MOVE_GOAL_TITLE: &str = "Move money between goals - Money Grove";
pub const NOT_IN_A_GOAL_PLACE: &str = "Not in a goal";

pub fn move_too_much(place: &str, have: Decimal) -> String {
    if have <= Decimal::ZERO { format!("{place} has no money to move.") } else { format!("{place} has only {} to move.", money::plain(have)) }
}

pub fn goal_moved(amount: Decimal, from: &str, to: &str) -> String {
    format!("Moved {} from {from} to {to}. No money left the account.", money::plain(amount))
}

pub const NO_SHARED_GOALS: &str =
    "Moving money between goals works for goals that share an account. Add a goal that doesn't use the whole account first.";

pub fn which_goal_in(account: &str) -> String {
    format!("This money goes into {account}. Which goal is it for?")
}

pub fn which_goal_out(account: &str) -> String {
    format!("This money comes out of {account}. Which goal did it come from?")
}

pub const WHICH_GOAL_TITLE: &str = "Which goal - Money Grove";

pub fn offer_goal_question(bill: &str) -> String {
    format!("{bill} comes less often than once a month. Would you like to save for it as a goal, a little each month, so no single month takes the whole amount?")
}

pub const OFFER_GOAL_CHOICES: [&str; 2] = ["Yes, set up a goal", "Not now"];

pub fn pay_from_goal_question(g: &crate::model::Goal, saved: Decimal, from: &str, to: &str) -> String {
    format!("The goal {} has {} saved in {from}. Would you like to move it to {to} to pay this bill?", g.name, money::plain(saved))
}

pub fn pay_from_goal_yes(amount: Decimal, from: &str) -> String {
    format!("Yes, move {} from {from} first", money::plain(amount))
}

pub fn pay_from_goal_no(to: &str) -> String {
    format!("No, just pay it from {to}")
}

pub const FROM_GOAL_MEMO: &str = "From the goal";
pub const CHOOSE_GOAL_FIRST: &str = "Move to a goal first.";

// ----- calculator -----
pub const CALCULATOR_TITLE: &str = "Goal calculator - Money Grove";
pub const CALC_MODE_LABEL: &str = "&Find:";
pub const CALC_HOW_LONG: &str = "How long it will take";
pub const CALC_HOW_MUCH: &str = "How much to save each month";
pub const CALC_TARGET_LABEL: &str = "&Target amount:";
pub const CALC_SAVED_LABEL: &str = "Already sa&ved:";
pub const CALC_MONTHLY_LABEL: &str = "&Saving each month:";
pub const CALC_MONTHS_LABEL: &str = "&Number of months:";
pub const CALC_RATE_LABEL: &str = "Yearly &interest, percent (optional):";
pub const CALC_RESULT_LABEL: &str = "&Result:";
pub const CALC_WORK_BUTTON: &str = "&Work it out";
pub const CALC_RATE_PROBLEM: &str = "I couldn't read the interest. Type a number such as 4.5, or leave it empty.";

fn months_text(n: i32) -> String {
    count(n as i64, "month", "months")
}

fn years_months(n: i32) -> String {
    if n < 12 {
        return months_text(n);
    }
    let (y, m) = (n / 12, n % 12);
    format!("{}{}", count(y as i64, "year", "years"), if m == 0 { String::new() } else { format!(" and {}", months_text(m)) })
}

pub fn calc_how_long_answer(target: Decimal, saved: Decimal, monthly: Decimal, months: i32, interest: bool) -> String {
    if months == 0 {
        return format!("That's already reached: {} of {}.", money::plain(saved), money::plain(target));
    }
    if months < 0 {
        return format!("Saving {} a month doesn't reach {}. A larger monthly amount would.", money::plain(monthly), money::plain(target));
    }
    let s = format!(
        "Saving {} a month, you'd reach {} in {}, around {}.",
        money::plain(monthly),
        money::plain(target),
        years_months(months),
        month_year(crate::dates::add_months(schedule::today(), months))
    );
    if interest { s + " With interest this is an estimate." } else { s }
}

pub fn calc_how_much_answer(target: Decimal, saved: Decimal, months: i32, monthly: Decimal, interest: bool) -> String {
    if monthly <= Decimal::ZERO {
        return format!("That's already reached: {} of {}.", money::plain(saved), money::plain(target));
    }
    let s = format!(
        "Saving {} a month for {} reaches {}, around {}.",
        money::plain(monthly),
        months_text(months),
        money::plain(target),
        month_year(crate::dates::add_months(schedule::today(), months))
    );
    if interest { s + " With interest this is an estimate." } else { s }
}

// ----- menus and help for baskets and goals -----
pub const MENU_BASKETS: &str = "Bas&kets";
pub const MENU_BASKETS_SCREEN: &str = "&Baskets";
pub const HELP_BASKETS_SCREEN: &str = "Open the Baskets screen for this month.";
pub const MENU_SET_AMOUNT: &str = "&Set amount...";
pub const HELP_SET_AMOUNT: &str = "Set how much goes into the selected basket each month (or its limit), and whether leftovers roll over.";
pub const MENU_MOVE_BASKET: &str = "&Move money between baskets...";
pub const HELP_MOVE_BASKET: &str = "Move money from one basket to another, for the month shown.";
pub const MENU_PREV_MONTH: &str = "&Previous month";
pub const HELP_PREV_MONTH: &str = "Show the month before.";
pub const MENU_NEXT_MONTH: &str = "&Next month";
pub const HELP_NEXT_MONTH: &str = "Show the month after.";
pub const MENU_STYLE: &str = "Budgeting st&yle...";
pub const HELP_STYLE: &str = "Choose baskets, spending limits or tracking only. It's your choice on this computer: someone else using the same budget keeps their own. Nothing is deleted when you switch.";

// ----- pictures -----
pub const GARDEN_NAME: &str = "Picture of your accounts";

pub fn garden_tree(account: &str, description: &str) -> String {
    format!("{account}: a tree, {description}.")
}

pub fn garden_pond(account: &str, description: &str) -> String {
    format!("{account}: {description}.")
}

pub fn garden_card(account: &str, owed: Decimal, loan: bool, paid_off: bool) -> String {
    let what = if loan { "a loan paper" } else { "a credit card" };
    if owed > Decimal::ZERO {
        return format!("{account}: {what}, with stairs going down beside it for paying off the {} owed, a step at a time.", money::plain(owed));
    }
    if paid_off {
        return format!("{account}: {what}, paid off. A sprout is growing where the stairs were.");
    }
    format!("{account}: {what}, nothing owed.")
}

pub fn card_owed_short(owed: Decimal) -> String {
    format!("owe {}", money::plain(owed))
}

pub const CARD_NOTHING_OWED_SHORT: &str = "nothing owed";
pub const PAID_OFF_SHORT: &str = "paid off";

pub fn card_row_words(owed: Decimal, loan: bool, paid_off: bool) -> String {
    let what = if loan { "a loan paper" } else { "a credit card" };
    if owed > Decimal::ZERO {
        return format!("{what}, with stairs going down for paying it off");
    }
    if paid_off { format!("{what}, paid off, with a sprout beside it") } else { what.to_owned() }
}

pub fn paid_off_said(account: &str, bird_name: Option<&str>, say_picture: bool) -> String {
    format!("{account} is paid off.{}", if say_picture { format!(" {} planted a sprout where the stairs were.", bird_called(bird_name)) } else { String::new() })
}

pub fn pond_description(fullness: f64) -> String {
    let level = if fullness >= 0.9 {
        "full"
    } else if fullness >= 0.6 {
        "mostly full"
    } else if fullness >= 0.35 {
        "about half full"
    } else {
        "low"
    };
    format!("a pond, {level}")
}

pub fn bird_called(name: Option<&str>) -> String {
    match name.map(str::trim).filter(|n| !n.is_empty()) {
        Some(n) => n.to_owned(),
        None => "The bird".into(),
    }
}

pub fn garden_bird(name: Option<&str>, pond: Option<&str>) -> String {
    let named = name.is_some_and(|n| !n.trim().is_empty());
    format!(
        "{}{} is in its nest{}",
        bird_called(name),
        if named { ", the bird," } else { "" },
        pond.map_or(".".to_owned(), |p| format!(" on the bank of the {p} pond."))
    )
}

pub const GARDEN_NO_BASKETS: &str = "No baskets yet this month.";

pub fn garden_basket(name: &str, spent: Decimal, fruit: i32) -> String {
    format!("{name}, {}, {}", money::show(spent), count(fruit as i64, "fruit", "fruits"))
}

pub fn garden_baskets(baskets: &[String]) -> String {
    format!("This month's baskets: {}.", baskets.join("; "))
}

pub fn bird_fruit_to(name: Option<&str>, basket: &str) -> String {
    if basket == NO_CATEGORY {
        format!("{} carried fruit to the basket for no category.", bird_called(name))
    } else {
        format!("{} carried fruit to the {basket} basket.", bird_called(name))
    }
}

pub fn bird_drop(name: Option<&str>, from: &str, to: &str) -> String {
    format!("{} carried a drop of water from {from} to {to}.", bird_called(name))
}

pub fn bird_fruit_home(name: Option<&str>, account: &str) -> String {
    format!("{} brought fruit home to {account}.", bird_called(name))
}

pub const GARDEN_SAVED_LABEL: &str = "Saved";
pub const GARDEN_NOT_SAVED_LABEL: &str = "Not saved";

pub fn bird_settled(name: Option<&str>) -> String {
    format!("{} settled into its nest.", bird_called(name))
}

pub const GARDEN_NOT_SAVED_SAID: &str = "A twig has come loose from the nest, and the bird is waiting beside it: the last save didn't work.";
pub const SAVE_WORKS_AGAIN: &str = "Saving works again. The nest is mended.";

// When a sound plays: how much is said with it.
pub const SOUND_WORDS_ALL: &str = "";
pub const SOUND_WORDS_BRIEF: &str = "brief";
pub const SOUND_WORDS_NONE: &str = "none";
pub const SOUND_WORDS_VALUES: [&str; 3] = [SOUND_WORDS_ALL, SOUND_WORDS_BRIEF, SOUND_WORDS_NONE];
pub const SOUND_WORDS_CHOICES: [&str; 3] = [
    "Say everything",
    "Leave out words the sound already says (balances, dates and amounts are still said)",
    "Sound only, no words",
];
pub const SET_SOUND_WORDS: &str = "When a sound &plays:";
pub const SET_SOUND_WORDS_HELP: &str = "For things that have a sound, such as adding a transaction, clearing one, marking a bill paid, or saving with Ctrl+S. Warnings, questions, and a save that didn't work are always said. With sound only, T, C and A still say your balances whenever you like. If sounds are off, or that sound is turned off, everything is said.";
pub const MENU_DESCRIBE_PICTURE: &str = "&Describe the picture";
pub const HELP_DESCRIBE_PICTURE: &str = "Say everything in the picture: each pond and tree, the bird, and this month's baskets.";
pub const PICTURES_OFF_SAID: &str = "Pictures are off. Turn them on in the Pictures menu or in Settings.";

pub fn tree_stage_name(stage: i32) -> &'static str {
    match stage {
        1 => "sprout",
        2 => "small tree",
        3 => "full tree",
        _ => "seed",
    }
}

pub fn tree_description(stage: &str, saved: Option<Decimal>, of: Decimal) -> String {
    match saved {
        Some(s) => format!("{stage}, {} of {}", money::plain(s), money::plain(of)),
        None => stage.to_owned(),
    }
}

pub fn tree_grew(a: &Account, stage: i32) -> String {
    format!("{}'s tree has grown into a {}.", a.name, tree_stage_name(stage))
}

pub fn icon_name(icon: &str) -> String {
    let d = crate::pictures::describe_icon(icon);
    let d = d.strip_prefix("a ").or_else(|| d.strip_prefix("an ")).unwrap_or(&d).to_owned();
    let mut c = d.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => d,
    }
}

pub const BILL_ICON_LABEL: &str = "Pictur&e:";
pub const BILL_ICON_AUTO: &str = "Chosen from the name";
pub const PICTURE_FIND_LABEL: &str = "Pict&ure, type what it's for:";
pub const PICTURE_FIND_HELP: &str = "Type what it's for, like dog food, Netflix, SSI or dentist, then press Enter or Tab. Money Grove picks the closest picture and says which.";
pub const PICTURE_LIST_LABEL: &str = "Pictur&e:";
pub const PICTURE_LIST_HELP: &str = "The picture beside it in lists. The first choice picks one from the name and category.";

pub fn picture_auto(id: &str) -> String {
    format!("Chosen from the name (now {})", crate::pictures::describe_icon(id))
}

pub fn picture_picked(description: &str) -> String {
    format!("Picked: {description}.")
}

pub fn picture_not_found(typed: &str) -> String {
    format!("No picture for {typed}. Try another word, or choose from the list.")
}

pub const MENU_PICTURES: &str = "&Pictures";
pub const MENU_SHOW_PICTURES: &str = "&Show pictures";
pub const HELP_SHOW_PICTURES: &str = "For sighted users: a pond for each everyday account, a tree for savings and goals, baskets, the bird, and a small picture beside each transaction and bill. Off gives a plain view with words only.";
pub const MENU_LARGER_PICTURES: &str = "Lar&ger pictures";
pub const HELP_LARGER_PICTURES: &str = "Draw the pictures twice as big, with larger words in them. They also grow with your Windows text size.";
pub const MENU_SPEAK_PICTURES: &str = "S&peak pictures";
pub const HELP_SPEAK_PICTURES: &str = "When pictures are showing, say what they show, such as a tree's stage. Off: pictures are silent.";
pub const MENU_MOTION: &str = "&Motion";
pub const HELP_MOTION: &str = "Let the bird fly. Off: it just appears where it's going.";
pub const MENU_BIRD: &str = "The &bird";
pub const HELP_BIRD: &str = "Show the bird helper, who carries fruit to the baskets and drops of water between accounts.";
pub const MENU_BIRD_NAME: &str = "Bird's &name...";
pub const HELP_BIRD_NAME: &str = "Give the bird a name.";
pub const MENU_TREE_NUMBERS: &str = "Trees as n&umbers only";
pub const HELP_TREE_NUMBERS: &str = "Show growing accounts as words and numbers instead of trees.";
pub const MENU_GROWING: &str = "Show account as a &tree";
pub const HELP_GROWING: &str = "Show the selected account as a growing tree instead of a pond.";
pub const MENU_MILESTONES: &str = "Tree mi&lestones...";
pub const HELP_MILESTONES: &str = "For a tree with no goal: how much it grows above its starting balance to become a sprout, a small tree and a full tree.";
pub const MENU_GROWTH_STYLE: &str = "Savings trees grow &from the starting balance";
pub const HELP_GROWTH_STYLE: &str = "Checked: a savings tree with no goal grows by how much it has grown from its starting balance. Unchecked: by fixed milestones.";

pub fn pictures_said(on: bool) -> &'static str {
    if on { "Pictures on." } else { "Pictures off: words only." }
}

pub fn on_off(what: &str, on: bool) -> String {
    format!("{what}{}", if on { " on." } else { " off." })
}

pub const BIRD_NAME_TITLE: &str = "Bird's name - Money Grove";
pub const BIRD_NAME_LABEL: &str = "&Name:";

pub fn bird_named(name: &str) -> String {
    if name.trim().is_empty() { "The bird has no name.".into() } else { format!("The bird is called {name}.") }
}

pub const CHOOSE_ACCOUNT_FOR_PICTURES: &str = "Choose an account on Home first.";

pub fn growing_said(a: &Account, on: bool) -> String {
    if on { format!("{} is shown as a tree.", a.name) } else { format!("{} is shown as a pond again.", a.name) }
}

pub fn milestones_title(account: &str) -> String {
    format!("Tree milestones for {account} - Money Grove")
}

pub fn milestones_intro(a: &Account) -> String {
    format!(
        "How much {} grows above its starting balance of {} to become each stage. A tree never goes back a stage.",
        a.name,
        money::plain(a.starting_balance)
    )
}

pub const SPROUT_LABEL: &str = "S&prout at:";
pub const SMALL_TREE_LABEL: &str = "S&mall tree at:";
pub const FULL_TREE_LABEL: &str = "&Full tree at:";
pub const MILESTONES_ORDER: &str = "Each amount needs to be more than the one before.";

pub fn milestones_have_goal(account: &str) -> String {
    format!("{account} has a goal, so its tree grows with the goal instead.")
}

pub const MILESTONES_SAVED: &str = "Milestones saved.";

// ----- reports (shared words) -----
pub const SCREEN_REPORTS: &str = "Reports";
pub const ALL_TIME: &str = "All time";
pub const NO_CATEGORY: &str = "No category";

/// "a, b and c".
pub fn parts_said(parts: &[String]) -> String {
    match parts.len() {
        0 => String::new(),
        1 => parts[0].clone(),
        n => format!("{} and {}", parts[..n - 1].join(", "), parts[n - 1]),
    }
}

/// "Dec 24".
pub fn short_month_day(d: NaiveDate) -> String {
    format!("{} {}", &money::month_name(d.month())[..3], d.day())
}

pub fn attention_import_question(b: &Budget, q: &crate::model::ImportQuestion) -> String {
    let a = b.find_account(q.account_id.as_deref());
    format!(
        "{} possible matches for this {}{} on {}, {}{}. Press Enter to choose.",
        if q.candidate_ids.len() == 2 { "Two".to_owned() } else { q.candidate_ids.len().to_string() },
        money::plain(q.amount),
        if q.amount < Decimal::ZERO { " charge" } else { " deposit" },
        short_month_day(crate::model::parse_date(q.date.as_deref().unwrap_or(""))),
        q.payee.as_deref().unwrap_or(""),
        a.map_or(String::new(), |a| format!(", in {}", a.name))
    )
}

pub fn import_question_text(q: &crate::model::ImportQuestion) -> String {
    let d = crate::model::parse_date(q.date.as_deref().unwrap_or(""));
    format!(
        "The statement shows {}, {}{}, on {}, {}. Which is it?",
        q.payee.as_deref().unwrap_or(""),
        money::plain(q.amount),
        if q.amount < Decimal::ZERO { " out" } else { " in" },
        money::day_name(d),
        month_day(d)
    )
}

pub fn attention_leftovers(f: &crate::end_of_month::LeftoverFigures) -> String {
    let mut parts = Vec::new();
    if f.free > Decimal::ZERO {
        parts.push(format!("{} free to move", money::plain(f.free)));
    }
    if f.basket_total() > Decimal::ZERO {
        parts.push(format!("{} left in baskets", money::plain(f.basket_total())));
    }
    format!("{}'s leftovers: {}. Press Enter to choose what to do with them, or Delete to skip this month.", month_name(&f.month), parts_said(&parts))
}

pub fn undo_leftovers(month: &str) -> String {
    format!("leftovers from {}", month_name(month))
}

pub fn leftover_memo(month: &str) -> String {
    format!("Left over from {}", month_name(month))
}

pub fn leftovers_skipped(month: &str) -> String {
    format!("Skipped {}'s leftovers. You can still open them from the Goals menu, under Leftovers.", month_name(month))
}

pub fn nothing_left_over(month: &str) -> String {
    format!("Nothing from {} is free to move, and no basket has money left over.", month_name(month))
}

pub const NO_LEFTOVER_TARGETS: &str = "To move leftovers, add a goal (press G, then N) or a savings account.";
pub const MENU_LEFTOVERS: &str = "&Leftovers at the end of the month...";
pub const HELP_LEFTOVERS: &str = "Choose what to do with money left over at the end of the month: put it toward a goal, move it to savings, or keep it where it is.";
pub const INTEREST_PAYEE: &str = "Interest charge";

pub const INTEREST_BOX_PROBLEM: &str = "Type the interest as an amount, such as 50.00, or leave it empty for none.";

pub fn interest_more_than_payment(payment: Decimal) -> String {
    format!("The interest can't be more than the payment of {}.", money::plain(payment))
}

/// After a payment with interest: how it split, and what's owed now.
pub fn interest_split_said(debt: &str, paid: Decimal, interest: Decimal, owed_now: &str) -> String {
    format!(
        "Of your {} payment, {} went to interest and {} to what you owe. {debt} total balance {owed_now}.",
        money::plain(paid),
        money::plain(interest),
        money::plain((paid - interest).max(Decimal::ZERO))
    )
}

pub fn transfer_with_deleted(outgoing: bool, name: &str) -> String {
    format!("{}{name}", if outgoing { "Transfer to " } else { "Transfer from " })
}

// ----- more of Strings.cs: menu names, help lines and plain messages -----
pub const FILE_FILTER: &str = "Money Grove budgets (*.moneygrove)|*.moneygrove|All files (*.*)|*.*";
pub const FILE_START_BALANCE_LABEL: &str = "Balance before the &file's first transaction:";
pub const FILE_START_OWED_LABEL: &str = "Amount owed before the &file's first transaction:";
pub const FILE_START_DATE_LABEL: &str = "&Starting date (the file's first transaction):";
pub const COL_ACCOUNT: &str = "Account";
pub const COL_MONEY_IN: &str = "Money in";
pub const COL_MONEY_OUT: &str = "Money out";
pub const COL_DIFFERENCE: &str = "Difference";
pub const COL_MONTH: &str = "Month";
pub const COL_CATEGORY: &str = "Category";
pub const COL_SPENT: &str = "Spent";
pub const COL_SHARE: &str = "Share";
pub const COL_COMPARED: &str = "Compared";
pub const COL_DATE: &str = "Date";
pub const COL_NAME: &str = "Name";
pub const COL_AMOUNT: &str = "Amount";
pub const COL_STATUS: &str = "Status";
pub const COL_GOAL: &str = "Goal";
pub const COL_SAVED: &str = "Saved";
pub const COL_TARGET: &str = "Target";
pub const COL_PROGRESS: &str = "Progress";
pub const COL_REACH_BY: &str = "Reach by";
pub const COL_EACH_MONTH: &str = "Each month to reach it";
pub const COL_PAYEE: &str = "Payee";
pub const COL_MEMO: &str = "Memo";
pub const COL_CLEARED: &str = "Cleared";
pub const TOTAL: &str = "Total";
pub const ALL_ACCOUNTS_COL: &str = "All accounts";
pub const ABOUT: &str = "about ";
pub const TODAY: &str = "Today";
pub const YES: &str = "Yes";
pub const NO: &str = "No";
pub const STATUS_PAID: &str = "Paid";
pub const STATUS_RECEIVED: &str = "Received";
pub const STATUS_COMING: &str = "Coming up";
pub const GOAL_REACHED_WORD: &str = "Reached";
pub const REPORT_NO_ACCOUNTS: &str = "No accounts had started by then.";
pub const REPORT_NO_BILLS: &str = "No bills or income were paid in this period, and none are coming up in the next 30 days.";
pub const FIND_TYPE_SOMETHING: &str = "Type a payee, memo, category, account or amount to look for.";
pub const REPORT_LABEL: &str = "&Report:";
pub const PERIOD_LABEL: &str = "&Period:";
pub const FIND_LABEL: &str = "&Look for:";
pub const REPORT_TABLE_NAME: &str = "Report";
pub const CHOOSE_DATES_TITLE: &str = "Choose dates - Money Grove";
pub const FROM_LABEL: &str = "&From:";
pub const TO_LABEL: &str = "&To:";
pub const MENU_REPORTS: &str = "&Reports";
pub const MENU_REPORTS_SCREEN: &str = "&Reports";
pub const HELP_REPORTS_SCREEN: &str = "Look back: money in and out, spending by category, balances over time, bills, goal progress, and finding transactions.";
pub const MENU_REPORT_SUMMARY: &str = "Speak report &summary";
pub const HELP_REPORT_SUMMARY: &str = "Say the main point of the report in one or two sentences.";
pub const MENU_SAVE_REPORT: &str = "Sa&ve report...";
pub const HELP_SAVE_REPORT: &str = "Save the report as a web page (a real table, good with screen readers and for printing) or as a CSV file.";
pub const MENU_PRINT_REPORT: &str = "&Print report...";
pub const HELP_PRINT_REPORT: &str = "Print the report.";
pub const MENU_AUTO_SUMMARY: &str = "Speak summary &automatically";
pub const HELP_AUTO_SUMMARY: &str = "When on, a report's summary is spoken as soon as it opens. Off: press S for it.";
pub const SAVE_REPORT_FILTER: &str = "Web page (*.html)|*.html|CSV file (*.csv)|*.csv";
pub const AUTO_SUMMARY_ON: &str = "Report summaries will be spoken automatically.";
pub const AUTO_SUMMARY_OFF: &str = "Report summaries wait for S.";
pub const PDF_NOT_PDF: &str = "This file isn't a PDF, or it's damaged.";
pub const PDF_UNSUPPORTED: &str = "This PDF uses a kind of compression Money Grove can't read yet.";
pub const PDF_NO_TEXT: &str = "This PDF has no text in it. It may be a scanned picture of a statement, which Money Grove can't read yet.";
pub const PDF_NO_TRANSACTIONS: &str = "I couldn't find any transactions in this PDF: no rows that start with a date and have an amount.";
pub fn pdf_bad_date(text: &str, page: i32) -> String {
    format!("I couldn't read the date \"{text}\" on page {page}.")
}
pub fn fee_for(description: &str) -> String {
    format!("Fee: {description}")
}
pub fn file_bad_row(what: &str, n: usize) -> String {
    format!("I couldn't read {what} {n} in this file.")
}
pub fn check_number(n: &str) -> String {
    format!("Check {n}.")
}
pub fn file_bad_date(text: &str, row: usize) -> String {
    format!("I couldn't read the date \"{text}\" in row {row}.")
}
pub fn file_bad_amount(text: &str, row: usize) -> String {
    format!("I couldn't read the amount \"{text}\" in row {row}.")
}
pub const FILE_NO_TRANSACTIONS: &str = "I couldn't find any transactions in this file.";
pub const CHANGE_COLUMNS_BUTTON: &str = "Change &columns...";
pub const CSV_COLUMNS_TITLE: &str = "Columns in this file - Money Grove";
pub const CSV_COLUMNS_INTRO: &str = "A CSV file is a table, and banks put things in different columns. Each question below asks which column of this file holds one thing, such as the date, and each choice is a column, with its heading and an example from the file. Money Grove's best guesses are already chosen, so usually you only check them and press OK. A question that doesn't apply to this file can be Not in this file. Your answers are saved for this account, so you won't be asked again.";
pub const CSV_START_LABEL: &str = "&First row of transactions:";
pub const CSV_DATE_LABEL: &str = "Column with the &date:";
pub const CSV_DESC_LABEL: &str = "Column with the d&escription:";
pub const CSV_AMOUNT_LABEL: &str = "Column with the &amount (money in and out together):";
pub const CSV_OUT_LABEL: &str = "Column with money &out:";
pub const CSV_IN_LABEL: &str = "Column with money &in:";
pub const CSV_TYPE_LABEL: &str = "Column saying de&bit or credit (optional):";
pub const CSV_MEMO_LABEL: &str = "Column with a &memo or notes (optional):";
pub const CSV_CATEGORY_LABEL: &str = "Column with the ca&tegory (optional):";
pub const CSV_COMMA_CHECK: &str = "Amounts use a com&ma for cents, like 12,50";
pub const CSV_NONE: &str = "Not in this file";
pub const CSV_NEED_COLUMNS: &str = "Choose which column has the date, and which has the amount (or the money out and money in).";
pub const UNSIGNED_LABEL: &str = "Amounts with &no plus or minus sign are:";
pub const UNSIGNED_OUT: &str = "Money out";
pub const UNSIGNED_IN: &str = "Money in";
pub const DATE_ORDER_LABEL: &str = "&Dates like 03/04 are:";
pub const MONTH_FIRST: &str = "Month first: March 4";
pub const DAY_FIRST_CHOICE: &str = "Day first: 3 April";
pub const IMPORT_LIST_LABEL: &str = "&Transactions to import:";
pub const CSV_CHECK_TITLE: &str = "Check the file - Money Grove";
pub const CSV_CHECK_YES: &str = "Yes, that's right";
pub const CSV_CHECK_NO: &str = "No, let me say which column is which";
pub const SOMETHING_WRONG_BUTTON: &str = "Something's &wrong...";
pub const SOMETHING_WRONG_TITLE: &str = "Fix how the file was read - Money Grove";
pub const SOMETHING_WRONG_QUESTION: &str = "Money Grove worked out how to read this file by itself. What came out wrong?";
pub const WRONG_IN_OUT: &str = "Money in and money out are the wrong way round";
pub const WRONG_DATES: &str = "The dates are wrong: the day and month are swapped";
pub const WRONG_COLUMNS: &str = "Things are mixed up, such as an amount where the description should be";
pub const WRONG_NOTHING_TO_FIX: &str = "This file says plainly which way each amount goes and what each date is, so there's nothing to change. Uncheck any transaction you don't want, or choose Cancel.";
pub const IMPORT_BUTTON: &str = "&Import";
pub const IMPORT_NOTHING_CHECKED: &str = "No transactions are checked, so there's nothing to import.";
pub const IMPORT_ALL_DONE: &str = "Every transaction in this statement was imported before.";
pub const IMPORT_FILE_TITLE: &str = "Choose a statement to import";
pub const MTF_TITLE: &str = "Money Talks file - Money Grove";
pub const MTF_FILE_TITLE: &str = "Choose a Money Talks file";
pub const MTF_FILE_FILTER: &str = "Money Talks files (*.mtf)|*.mtf|All files (*.*)|*.*";
pub const ANOTHER_FROM_FILE: &str = "Bring in another account from a statement or file, with its transactions";
pub const FIRST_ACCOUNT_HOW: &str = "How would you like to add your first account?";
pub const FIRST_ACCOUNT_TYPED: &str = "Type in its name and balance";
pub const FIRST_ACCOUNT_FROM_FILE: &str = "Bring it in from a statement or file (PDF, CSV, OFX, QFX, QIF or Money Talks), with its transactions";
pub const ADD_ACCOUNT_HOW: &str = "How would you like to add the account?";
pub const NEW_ACCOUNT_FILE_TITLE: &str = "Choose a statement or file for the new account";
pub const STATEMENT_ACCOUNT_TITLE: &str = "New account from a statement - Money Grove";
pub const MENU_DELETE_ACCOUNT: &str = "&Delete account...";
pub const HELP_DELETE_ACCOUNT: &str = "Remove an account for good, with its transactions, bills and goals. To keep its history, close it instead.";
pub const DELETE_ACCOUNT_TITLE: &str = "Delete account - Money Grove";
pub const DELETE_WHICH_ACCOUNT: &str = "Which account do you want to delete?";
pub const MTF_QUESTION: &str = "This is a Money Talks file. It holds one whole account: its starting balance and every transaction. Add it as a new account, or bring its transactions into an account you already have?";
pub const MTF_EXISTING: &str = "Bring them into an account I already have";
pub const MTF_ACCOUNT_TITLE: &str = "New account from Money Talks - Money Grove";
pub const IMPORT_FILE_FILTER: &str = "Statements (*.pdf, *.csv, *.ofx, *.qfx, *.qif, *.mtf)|*.pdf;*.csv;*.ofx;*.qfx;*.qif;*.mtf;*.txt|PDF statements (*.pdf)|*.pdf|CSV files (*.csv)|*.csv|OFX and QFX files (*.ofx, *.qfx)|*.ofx;*.qfx|QIF files (*.qif)|*.qif|Money Talks files (*.mtf)|*.mtf|All files (*.*)|*.*";
pub const IMPORT_WHICH_ACCOUNT: &str = "Which account is this statement for?";
pub const IMPORT_WHICH_ACCOUNT_TITLE: &str = "Import a statement - Money Grove";
pub const IMPORT_NEED_ACCOUNT: &str = "Add an account first.";
pub const MENU_IMPORT: &str = "&Import statement...";
pub const HELP_IMPORT: &str = "Read a statement from your bank (a PDF, CSV, OFX, QFX or QIF file), match it with what you've entered, and clear or add transactions. You review everything before it's applied.";
pub const IMPORT_ADD_AS_NEW: &str = "None of these: add it as a new transaction";
pub const IMPORT_LEAVE_OUT: &str = "Leave it out";
pub const IMPORT_QUESTION_TITLE: &str = "Which entry is it - Money Grove";
pub const IMPORT_ANSWERED: &str = "Done.";
pub const EOM_WHAT_LABEL: &str = "&What to do with it:";
pub const EOM_GOAL_LABEL: &str = "&Goal:";
pub const EOM_SAVINGS_LABEL: &str = "&Savings account:";
pub const EOM_AMOUNT_LABEL: &str = "&Amount:";
pub const EOM_BASKETS_WHAT_LABEL: &str = "What to do with &basket leftovers:";
pub const EOM_WHICH_BASKETS_LABEL: &str = "Baskets to move fro&m:";
pub const EOM_GOAL_LABEL2: &str = "G&oal for basket leftovers:";
pub const EOM_SAVINGS_LABEL2: &str = "Sa&vings account for basket leftovers:";
pub const EOM_DONE_BUTTON: &str = "&Done";
pub const EOM_LATER_BUTTON: &str = "Ask me &later";
pub const EOM_NO_BASKETS_CHECKED: &str = "Check at least one basket, or choose Keep it in the baskets.";
pub const EOM_KEPT_ALL: &str = "Everything stays where it is.";
pub const MENU_SKIP_LEFTOVERS: &str = "Skip this month's leftovers";
pub const MENU_CATEGORIES: &str = "&Categories...";
pub const HELP_CATEGORIES: &str = "Add, change, merge, hide or show categories.";
pub const MENU_COVER_FROM: &str = "Cover shortfalls &from...";
pub const HELP_COVER_FROM: &str = "Choose the basket that covers any basket a payment leaves short, or turn automatic covering off.";
pub const MENU_COVER_NOW: &str = "Cover short baskets no&w";
pub const HELP_COVER_NOW: &str = "Move money from your covering basket into every basket that's below zero this month.";
pub const COVER_TITLE: &str = "Cover shortfalls - Money Grove";
pub const COVER_QUESTION_MENU: &str = "When a payment leaves a basket short, which basket should cover the rest?";
pub const DONT_COVER_CHOICE: &str = "Don't cover shortfalls automatically";
pub const COVER_OFF_SAID: &str = "Shortfalls won't be covered automatically. You can still move money with M.";
pub const COVER_ONLY_BASKETS: &str = "Covering shortfalls works with the baskets budgeting style. Choose it from the Baskets menu, under Budgeting style.";
pub const MENU_GOALS: &str = "&Goals";
pub const MENU_GOALS_SCREEN: &str = "&Goals";
pub const HELP_GOALS_SCREEN: &str = "Open the list of goals.";
pub const MENU_NEW_GOAL: &str = "&New goal...";
pub const HELP_NEW_GOAL: &str = "Add a goal: saving up for something, paying down a debt, an emergency fund, or an upcoming bill.";
pub const MENU_EDIT_GOAL: &str = "&Edit goal...";
pub const HELP_EDIT_GOAL: &str = "Change the selected goal.";
pub const MENU_MOVE_GOAL: &str = "&Move money between goals...";
pub const HELP_MOVE_GOAL: &str = "Move money from one goal to another in the same account. No money leaves the account.";
pub const MENU_END_GOAL: &str = "E&nd goal...";
pub const HELP_END_GOAL: &str = "End the selected goal. The money stays in the account. Ctrl+Z brings it back.";
pub const MENU_CALCULATOR: &str = "Goal &calculator...";
pub const HELP_CALCULATOR: &str = "Work out how long a goal takes, or how much to save each month.";
pub const MENU_SOUNDS: &str = "S&ounds";
pub const MENU_SOUNDS_ON: &str = "&Sounds on";
pub const HELP_SOUNDS_ON: &str = "Turn all sounds on or off. Everything a sound tells you is also spoken and shown.";
pub const MENU_ALT_SOUNDS: &str = "&Alternate sounds for hearing difficulties";
pub const HELP_ALT_SOUNDS: &str = "Use the second set of sounds, told apart by rhythm and length instead of pitch.";
pub const MENU_CHOOSE_SOUNDS: &str = "&Choose sounds...";
pub const HELP_CHOOSE_SOUNDS: &str = "Turn each sound on or off, and try each one.";
pub const SOUNDS_ON_SAID: &str = "Sounds on.";
pub const SOUNDS_OFF_SAID: &str = "Sounds off. Everything is still spoken and shown.";
pub const ALT_SOUNDS_ON_SAID: &str = "Using the alternate sounds, told apart by rhythm. That was money in: three short taps.";
pub const ALT_SOUNDS_OFF_SAID: &str = "Using the standard sounds. That was money in: a rising chime.";
pub const SOUNDS_SAVED: &str = "Sounds saved.";
pub const SOUNDS_TITLE: &str = "Choose sounds - Money Grove";
pub const SOUNDS_INTRO: &str = "Check a sound to keep it on. Each Play button lets you hear it. Sounds play before Money Grove speaks, never over it, and everything a sound tells you is also spoken. Some sounds are for parts of Money Grove that come in later stages.";
pub const ALT_SOUNDS_CHECK: &str = "Use the &alternate sounds for hearing difficulties (told apart by rhythm, not pitch)";
pub const PLAY_BUTTON: &str = "Play";
pub const INTEREST_RATE_LABEL: &str = "Yearly &interest rate, percent (optional):";
pub const INTEREST_RATE_HELP: &str = "The rate on your statement, such as 24.99. Money Grove uses it to estimate each month's interest: what you owe times the rate, divided by 12, filled in for you when you make the month's first payment. Leave it empty if you don't know it.";
pub const INTEREST_MONTHLY_LABEL: &str = "Or interest each mont&h, in dollars (optional):";
pub const INTEREST_MONTHLY_HELP: &str = "If the interest is about the same every month, type it here, such as 50. This is used instead of the rate.";
pub const INTEREST_RATE_PROBLEM: &str = "The interest rate isn't a number Money Grove can read. Type it like 24.99, or leave it empty.";
pub const INTEREST_BOX_LABEL: &str = "Of that, &interest (optional):";
pub const MENU_SOUND_CHECK: &str = "Sound &check";
pub const HELP_SOUND_CHECK: &str = "Shows whether sounds are on, and what happened the last few times Money Grove tried to play one.";
pub const SOUND_BOX_HELP: &str = "Checked: this sound plays when it happens. Not checked: it's switched off. The Play button after it tries the sound either way.";
pub const SOUND_CHECK_TITLE: &str = "Sound check - Money Grove";
pub const SOUND_CHECK_INTRO: &str = "This is also copied, so you can paste it into a message.";
pub const RATE_REMINDER_TITLE: &str = "Interest rate - Money Grove";
pub const INTEREST_LINE_MATCHED: &str = "matched to the interest you typed";
pub const SOON_FIRST_TITLE: &str = "Starting on the 1st - Money Grove";
pub const MENU_FILL_BASKETS: &str = "F&ill baskets...";
pub const HELP_FILL_BASKETS: &str = "Put money that isn't in a basket into baskets: fill them back up to their usual amounts, or choose how much goes in each.";
pub const MENU_BASKET_UP: &str = "Move basket &up in fill order";
pub const HELP_BASKET_UP: &str = "Fill the basket you're on sooner when money comes in. Baskets are filled in this order until the money runs out.";
pub const MENU_BASKET_DOWN: &str = "Move basket d&own in fill order";
pub const HELP_BASKET_DOWN: &str = "Fill the basket you're on later when money comes in.";
pub const FILL_TITLE: &str = "Fill baskets - Money Grove";
pub const FILL_HEADING: &str = "Fill baskets.";
pub const FILL_CHOOSE_CHOICE: &str = "&Choose how much goes in each basket";
pub const FILL_LEAVE_CHOICE: &str = "&Leave it out of baskets for now";
pub const FILL_LATER_BUTTON: &str = "Not &now";
pub const FILL_PLAN_LABEL: &str = "&What goes where:";
pub const FILL_PLAN_NAME: &str = "What goes where";
pub const UNDO_FILL: &str = "filling baskets";
pub const NOTHING_NOT_IN_A_BASKET: &str = "There's no money that isn't in a basket right now. You can move money from another basket instead.";
pub const MENU_VIEW: &str = "&View";
pub const HELP_TXN_SORT: &str = "Choose the order of transactions on an account screen. The balance after each one is still worked out by date.";
pub const MENU_REVERSE_TXNS: &str = "&Reverse transaction order";
pub const HELP_REVERSE_TXNS: &str = "Turn the order of transactions around: for example oldest first instead of newest first.";
pub const HELP_ACCOUNT_SORT: &str = "Choose the order of accounts on the Home screen. My order is the order you arrange them in with Move account up and Move account down.";
pub const MENU_REVERSE_ACCOUNTS: &str = "R&everse account order";
pub const HELP_REVERSE_ACCOUNTS: &str = "Turn the order of accounts on the Home screen around.";
pub const MENU_ACCOUNT_UP: &str = "Move account &up";
pub const HELP_ACCOUNT_UP: &str = "On the Home screen, move the account you're on up one place in your own order.";
pub const MENU_ACCOUNT_DOWN: &str = "Move account d&own";
pub const HELP_ACCOUNT_DOWN: &str = "On the Home screen, move the account you're on down one place in your own order.";
pub const MENU_COLUMNS: &str = "Co&lumns...";
pub const HELP_COLUMNS: &str = "Choose which columns an account screen shows, and their order.";
pub const MOVE_NEEDS_MY_ORDER: &str = "Accounts can only be moved when they're sorted in your own order. Switch to My order now?";
pub const COLUMNS_TITLE: &str = "Columns - Money Grove";
pub const COLUMNS_INTRO: &str = "Check the columns an account screen should show. The first column is the one read first, so put the one you want to hear first at the top.";
pub const COLUMNS_LIST_LABEL: &str = "&Columns:";
pub const COLUMNS_LIST_HELP: &str = "Space shows or hides a column. Alt+Up and Alt+Down move it.";
pub const COLUMNS_UP: &str = "Move &up";
pub const COLUMNS_DOWN: &str = "Move &down";
pub const COLUMNS_DEFAULT: &str = "Back to the &default";
pub const COLUMNS_DEFAULT_HELP: &str = "Payee, amount, type, date, status, category and balance, in that order.";
pub const COLUMNS_BACK_TO_DEFAULT: &str = "Back to the default columns.";
pub const COLUMNS_ALREADY_FIRST: &str = "Already first.";
pub const COLUMNS_ALREADY_LAST: &str = "Already last.";
pub const COLUMNS_NEED_ONE: &str = "Check at least one column to show.";
pub const MENU_READ_ME: &str = "&Read me";
pub const HELP_READ_ME: &str = "Open the read me: installing, getting started, and how everything in Money Grove works.";
pub const READ_ME_TITLE: &str = "Read me - Money Grove";
pub const WHATS_NEW_TITLE: &str = "What's new - Money Grove";
pub const MENU_QUICK_SOUNDS: &str = "&Quick speech and sounds settings...";
pub const HELP_QUICK_SOUNDS: &str = "Change speech and sounds without opening all of Settings. Each change works straight away.";
pub const MENU_QUICK_PICTURES: &str = "&Quick picture settings...";
pub const HELP_QUICK_PICTURES: &str = "Change the pictures without opening all of Settings. Each change works straight away.";
pub const QUICK_SOUNDS_TITLE: &str = "Speech and sounds - Money Grove";
pub const QUICK_PICTURES_TITLE: &str = "Pictures - Money Grove";
pub const QUICK_SETTINGS_INTRO: &str = "Each change works as soon as you make it. Close keeps your changes. Cancel or Escape puts everything back.";
pub const QUICK_SETTINGS_KEPT: &str = "Changes kept.";
pub const QUICK_SETTINGS_PUT_BACK: &str = "Put back the way it was.";
pub const MENU_FIND_TXNS: &str = "&Find transactions...";
pub const HELP_FIND_TXNS: &str = "Find transactions by name, date or amount, in one account or all of them. Enter on a result goes to it.";
pub const FIND_TITLE: &str = "Find transactions - Money Grove";
pub const FIND_TEXT_LABEL: &str = "&Name, memo or category contains:";
pub const FIND_TEXT_HELP: &str = "Part of a payee's name, a memo or a category. Leave it empty to find any name.";
pub const FIND_DATE_LABEL: &str = "&Date:";
pub const FIND_DATE_HELP: &str = "A date, like 11/23/2026, Nov 23, or today. On its own it finds that one day. Leave it empty for any date.";
pub const FIND_THROUGH_LABEL: &str = "&Through date (optional):";
pub const FIND_THROUGH_HELP: &str = "Fill this in to find everything from the date above through this one. On its own it finds everything up to this date.";
pub const FIND_AMOUNT_LABEL: &str = "A&mount:";
pub const FIND_AMOUNT_HELP: &str = "An amount, like 12.50, finds exactly that, money in or out. A range like 10 to 20 finds anything in between.";
pub const FIND_ACCOUNT_LABEL: &str = "A&ccount:";
pub const FIND_ALL_ACCOUNTS: &str = "All accounts";
pub const FIND_RESULTS_LABEL: &str = "&Results:";
pub const FIND_RESULTS_NAME: &str = "Results";
pub const FIND_SEARCH_BUTTON: &str = "&Search";
pub const FIND_GO_BUTTON: &str = "&Go to transaction";
pub const FIND_TYPE_SOMETHING_BOX: &str = "Type a name, a date or an amount to look for.";
pub const FIND_NONE_FOUND: &str = "No transactions match.";
pub const ALREADY_OPEN_TITLE: &str = "Money Grove is already open";
pub const ALREADY_OPEN_QUESTION: &str = "Money Grove is already open. Please close it before opening it again, or choose what to do:";
pub const ALREADY_OPEN_GO_THERE: &str = "Go to the Money Grove that's already open";
pub const ALREADY_OPEN_ANOTHER: &str = "Open another copy anyway (don't open the same budget in both, or one copy can save over the other's changes)";
pub const SET_MANY_COPIES: &str = "Allow more than one copy of Money Grove to run at once";
pub const SET_MANY_COPIES_HELP: &str = "Off: opening Money Grove while it's already open asks what to do. On: another copy opens without asking. Don't open the same budget in two copies, or one can save over the other's changes.";
pub const MENU_WHATS_NEW: &str = "&What's new";
pub const HELP_WHATS_NEW: &str = "What changed in each version.";
pub const MENU_CHECK_UPDATES: &str = "Check for &updates...";
pub const HELP_CHECK_UPDATES: &str = "See whether a newer Money Grove is available. Nothing is installed unless you choose to.";
pub const MENU_CHECK_AT_START: &str = "Check for updates when Money Grove &opens";
pub const HELP_CHECK_AT_START: &str = "When this is checked, Money Grove quietly checks for a new version each time it opens, and tells you only if there is one.";
pub const CHECK_AT_START_ON: &str = "Money Grove will check for updates when it opens.";
pub const CHECK_AT_START_OFF: &str = "Money Grove won't check for updates when it opens. You can still check from the Help menu.";
pub const UPDATES_NOT_SET_UP: &str = "Money Grove doesn't have an update address yet, so there's nothing to check. Once Money Grove is published online, this will look for new versions.";
pub const CHECKING_FOR_UPDATES: &str = "Checking for updates.";
pub const UPDATE_TITLE: &str = "Update available - Money Grove";
pub const UPDATE_INSTALL_NOW: &str = "Install now";
pub const UPDATE_LATER: &str = "Not now, ask me next time";
pub const UPDATE_SKIP: &str = "Skip this version";
pub const UPDATE_LATER_SAID: &str = "The update can wait.";
pub const UPDATE_DOWNLOADING: &str = "Downloading the update. You can keep working.";
pub const UPDATE_NEEDS_HTTPS: &str = "The update address isn't a secure https address, so Money Grove won't use it.";
pub const UPDATE_FEED_UNREADABLE: &str = "The update information couldn't be read.";
pub const UPDATE_FINGERPRINT_WRONG: &str = "The downloaded update didn't match its published fingerprint, so it was deleted and not installed. This can happen if the download was damaged. Please try again later.";
pub const MENU_SETTINGS: &str = "Se&ttings...";
pub const HELP_SETTINGS: &str = "Every setting in one place, in tabs: accounts, budget, starting and reports, sounds and speech, pictures, and files. Ctrl+Tab moves between tabs.";
pub const SETTINGS_TITLE: &str = "Settings - Money Grove";
pub const SETTINGS_NO_BUDGET: &str = "Open a budget to see its settings as well: accounts and budget.";
pub const SETTINGS_SAVED: &str = "Settings saved.";
pub const SETTINGS_SAVED_UNDO: &str = "Settings saved. Ctrl+Z undoes the budget changes.";
pub const UNDO_SETTINGS: &str = "change settings";
pub const TAB_ACCOUNTS: &str = "Accounts";
pub const TAB_BUDGET: &str = "Budget";
pub const TAB_STARTING: &str = "Starting and reports";
pub const TAB_SOUNDS: &str = "Sounds and speech";
pub const TAB_PICTURES: &str = "Pictures";
pub const TAB_FILES: &str = "Files";
pub const SET_OPENING: &str = "Balance &spoken when a budget opens:";
pub const SET_OPENING_HELP: &str = "What Money Grove says first when this budget opens.";
pub const SET_MAIN_ACCOUNT: &str = "&Main account:";
pub const SET_MAIN_ACCOUNT_HELP: &str = "The account whose balance is spoken, when one main account is chosen above.";
pub const SET_LOOK_AHEAD: &str = "&Look ahead for overdraws:";
pub const SET_LOOK_AHEAD_HELP: &str = "How many days ahead Money Grove checks bills and transfers for a possible overdraw.";
pub const SET_COUNT_INCOME: &str = "&Count expected income when looking ahead";
pub const SET_COUNT_INCOME_HELP: &str = "Checked: paychecks and other income due in those days count toward the balance. Unchecked: only money already in the account.";
pub const SET_STYLE: &str = "Budgeting &style:";
pub const SET_COVER: &str = "Cover &shortfalls from:";
pub const SET_COVER_HELP: &str = "In the baskets style, the basket that covers any basket a payment leaves short.";
pub const SET_REMIND: &str = "&Remind about new bills, days ahead:";
pub const SET_REMIND_HELP: &str = "How many days before a new bill is due it appears in Needs attention. Each bill can still have its own.";
pub const SET_YEARLY_GOAL: &str = "Offer to save for &yearly bills as a goal";
pub const SET_YEARLY_GOAL_HELP: &str = "When you add a bill that comes less often than monthly, offer to set aside money for it each month.";
pub const SET_GROWTH: &str = "Savings trees with no goal &grow:";
pub const SET_FILL_WAY: &str = "&When money for a basket isn't here yet:";
pub const SET_FILL_WAY_HELP: &str = "In the baskets style. Ripening, the default, promises each basket its usual amount every month as ripening fruit. When money is really there, above your safety buffers, it's picked into the baskets in your fill order. Ripening money never counts as money you have, so it can't cause an overdraw warning.";
pub const SET_PAST_WHATS_IN: &str = "Spending &past what's in a basket:";
pub const SET_PAST_WHATS_IN_HELP: &str = "With ripening. When spending goes past what's in a basket and there's no money outside baskets to cover it: take the rest from the basket's ripening money, so less is left to ripen (the default), or call the basket short and cover it from another basket.";
pub const SET_RIPE_FIRST: &str = "First move in &money that isn't in a basket, when there is some";
pub const SET_RIPE_FIRST_HELP: &str = "When spending goes past what's in a basket, money that isn't in any basket is moved in to cover it first, keeping your safety buffers. On to start with.";
pub const SET_GROWTH_MILESTONES: &str = "By fixed milestones";
pub const SET_GROWTH_FROM_START: &str = "From the starting balance";
pub const SET_UPDATES_HELP: &str = "Check for a new version each time Money Grove opens.";
pub const SET_CHOOSE_SOUNDS: &str = "Choose which sounds &play...";
pub const SET_DARK: &str = "&Dark colors:";
pub const SET_BIRD_NAME: &str = "Bird's &name:";
pub const SET_FOLDER: &str = "&Budget folder:";
pub const SET_FOLDER_HELP: &str = "Where new budgets are saved and Open budget looks first. Budgets already saved elsewhere stay where they are.";
pub const SET_BROWSE_FOLDER: &str = "B&rowse for the budget folder...";
pub const DATE_BOX_HINT: &str = "Type a date, such as 12/1/27. Up and Down Arrow change the day, Page Up and Page Down the month.";
pub const MENU_DARK_MODE: &str = "&Dark colors...";
pub const HELP_DARK_MODE: &str = "Dark backgrounds with light text, for anyone who finds a bright screen hard to look at. Normally follows Windows: dark when Windows is set to dark for apps.";
pub const DARK_MODE_TITLE: &str = "Dark colors";
pub const DARK_MODE_QUESTION: &str = "When should Money Grove use dark colors?";
pub const FOLDER_TITLE: &str = "Welcome to Money Grove";
pub const WELCOME: &str = "Welcome to Money Grove. Grow your own way.\n\nFirst, where should Money Grove keep your budget files? They stay on your computer unless you choose a different place, such as a USB drive or a synced folder.";
pub const FOLDER_LABEL: &str = "&Folder:";
pub const FOLDER_BROWSE_DESCRIPTION: &str = "Choose the folder for your Money Grove budget files.";
pub const FOLDER_EMPTY: &str = "Please type a folder, or choose one with Browse.";
pub const SETUP_TITLE: &str = "Setup - Money Grove";
pub const SETUP_WINDOW_SUFFIX: &str = "Money Grove setup";
pub const SETUP_TITLE_SHORT: &str = "Set up now or later";
pub const SETUP_DONE_TITLE: &str = "Setup is done";
pub const SETUP_DONE_GROUP: &str = "Setup is done. Here's what you chose.";
pub const YOUR_CHOICES_LABEL: &str = "Your &choices:";
pub const SETUP_NOW_OR_LATER: &str = "Would you like to set up your accounts now, or later? You can come back to setup any time from the File menu, under Setup assistant.";
pub const SETUP_NOW: &str = "Set up now";
pub const SETUP_LATER: &str = "Later";
pub const SETUP_POSTPONED: &str = "Setup can wait. There are no accounts yet. You can run setup or add an account from this list whenever you're ready.";
pub const SETUP_STOPPED: &str = "Setup stopped. Anything you finished is kept, and you can pick up again from the File menu, under Setup assistant.";
pub const STEP_FIRST_ACCOUNT: &str = "Your first account";
pub const STEP_MORE_ACCOUNTS: &str = "More accounts";
pub const STEP_ANOTHER_ACCOUNT: &str = "Another account";
pub const STEP_OPENING: &str = "When Money Grove opens";
pub const STEP_LOOK_AHEAD: &str = "Looking ahead";
pub const NO_MORE_ACCOUNTS: &str = "That's all for now";
pub const ADD_ANOTHER_ACCOUNT: &str = "Add another account";
pub const OPENING_QUESTION: &str = "When Money Grove opens, it says your balance first, then anything that needs attention. Which balance would you like to hear?";
pub const OPENING_COMBINATION: &str = "Each account with its balance, then the all accounts total";
pub const OPENING_ALL_TOTAL: &str = "Only the all accounts total";
pub const OPENING_MAIN: &str = "One main account";
pub const WHICH_MAIN_ACCOUNT: &str = "Which account is your main account?";
pub const LOOK_AHEAD_QUESTION: &str = "How far ahead should Money Grove look for a possible overdraw? It checks the bills and transfers coming up in this many days. You can change this later.";

// ----- accounts, passwords and dates (from Strings.cs) -----

pub fn closed_name(name: &str) -> String {
    format!("{name} (closed)")
}

fn counted(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

pub fn delete_account_question(name: &str, txns: usize, recurring: usize, goals: usize, transfers: usize, closed: bool) -> String {
    let mut parts = vec![counted(txns, "transaction", "transactions")];
    if recurring > 0 {
        parts.push(if recurring == 1 { "1 bill, income or repeating transfer".to_owned() } else { format!("{recurring} bills, income and repeating transfers") });
    }
    if goals > 0 {
        parts.push(counted(goals, "goal", "goals"));
    }
    let list = if parts.len() == 1 { parts[0].clone() } else { format!("{} and {}", parts[..parts.len() - 1].join(", "), parts[parts.len() - 1]) };
    let mut s = format!("Delete {name} for good? This removes the account with its {list}.");
    if transfers > 0 {
        s.push_str(&format!(
            " {} with other accounts will stay in those accounts as ordinary transactions, so their balances don't change.",
            counted(transfers, "transfer", "transfers")
        ));
    }
    if !closed {
        s.push_str(" To keep its history instead, choose No and use Close account.");
    }
    s.push_str(" Ctrl+Z undoes the delete until you close the budget.");
    s
}

pub fn undo_delete_account(name: &str) -> String {
    format!("delete account {name}")
}

pub fn account_deleted(name: &str) -> String {
    format!("{name} was deleted. Ctrl+Z brings it back.")
}

pub fn interest_box_help(debt: &Account, estimate: Decimal, filled_in: bool) -> String {
    let from = if debt.interest_monthly > Decimal::ZERO { "the monthly interest you gave" } else { "the yearly rate you gave" };
    let est = if filled_in {
        format!(" Filled in with Money Grove's estimate, from {from}. Change it to match your statement, or clear it if there was no interest.")
    } else if estimate > Decimal::ZERO {
        format!(" Money Grove estimates about {}, from {from}.", money::plain(estimate))
    } else if !debt.has_interest() {
        format!(" Tip: add {}'s interest rate with Alt+Enter on the account, and Money Grove will fill this in for you.", debt.name)
    } else {
        String::new()
    };
    format!(
        "How much of this payment went to interest on {0}. The whole payment still comes out. On {0}, the interest is recorded as an interest charge, so what you owe goes down by the payment less the interest: pay 250 with 50 of interest, and you owe 200 less. Empty means none. An imported statement's interest line replaces this with the real amount.{est}",
        debt.name
    )
}

pub fn date_not_read(text: &str) -> String {
    format!("Couldn't read {text} as a date.")
}


pub fn rate_reminder_question(name: &str, loan: bool) -> String {
    let what = if !name.is_empty() { name } else if loan { "This loan" } else { "This card" };
    let why = if loan {
        "Most loans charge interest, and part of each payment goes to it. The rate is on your loan statement or agreement, often called the APR or interest rate."
    } else {
        "If you don't pay a card off in full each month, the company charges interest, and part of your next payment goes to it. The rate is on your statement, usually called the APR or purchase rate, such as 24.99%."
    };
    format!("{what} doesn't have an interest rate yet. {why} With it, Money Grove fills in its estimate of the interest when you make a payment, so it isn't forgotten. You can add it now, or later with Alt+Enter on the account.")
}

pub const RATE_REMINDER_CHOICES: [&str; 2] = ["Add the rate now", "Not now"];

pub fn from_file_explanation(first: NaiveDate) -> String {
    format!(
        "The account starts on {}, the date of the file's first transaction, and every transaction in the file is added after that. So the balance is what was in the account just before that first transaction, not what's in it now. Money Grove filled it in from the file: change it only if it's wrong.",
        crate::dates::show_long(first)
    )
}

pub fn from_file_balance_help(first: NaiveDate) -> String {
    format!(
        "What was in the account just before {}, before the file's first transaction. Not today's balance: the file's transactions are added to it.",
        money::say_date(first)
    )
}

pub fn updated_to(v: &str) -> String {
    format!("Money Grove was updated to version {v}. What's new is in the Help menu.")
}

pub fn account_already_first(name: &str) -> String {
    format!("{name} is already first.")
}

pub fn account_already_last(name: &str) -> String {
    format!("{name} is already last.")
}

pub fn moved_account_undo(name: &str) -> String {
    format!("moving {name}")
}

pub fn account_moved_said(name: &str, place: usize, of: usize) -> String {
    format!("{name} moved to {place} of {of}.")
}


pub fn soon_first_question(r: &Recurring, first: NaiveDate, days: i64) -> String {
    let name = if r.name.trim().is_empty() { if r.is_income() { "This income" } else { "This bill" } } else { r.name.as_str() };
    let when = match days {
        0 => "today".to_owned(),
        1 => "tomorrow".to_owned(),
        n => format!("in {n} days"),
    };
    let what = if r.is_income() { " would next be expected on " } else { " would next be due on " };
    format!("{name}{what}{}, {when}. Is that the one you want it to start with, or have you already taken care of this month's?", day_name_date(first))
}

pub fn soon_first_keep(d: NaiveDate) -> String {
    format!("Yes, start on {}", day_name_date(d))
}

pub fn soon_first_later(d: NaiveDate) -> String {
    format!("No, start on {} instead", day_name_date(d))
}

// ----- covering a short basket -----
pub fn cover_nothing(basket: &str, from: &str, still: Decimal) -> String {
    format!("{basket} is short {}, and {from} has nothing left to cover it.", money::plain(still))
}
pub fn undo_cover(basket: &str) -> String {
    format!("covering {basket}")
}
pub fn covered(basket: &str, amount: Decimal, from: &str) -> String {
    format!("{basket}: {} moved from {from} to cover it.", money::plain(amount))
}
pub fn covered_part(basket: &str, amount: Decimal, from: &str, still: Decimal) -> String {
    format!("{basket}: {} moved from {from}, all it had. {basket} is still short {}.", money::plain(amount), money::plain(still))
}
pub fn cover_question(basket: &str) -> String {
    format!("{basket} doesn't have enough for this. Which basket should cover the rest, now and whenever a basket runs short?")
}
pub fn cover_from_said(from: &str) -> String {
    format!("Shortfalls will be covered from {from}.")
}
pub fn nothing_short(month: &str) -> String {
    format!("No basket is short in {}.", month_name(month))
}

// ----- filling baskets -----
pub fn fill_came_in(payee: &str, amount: Decimal, account: &str) -> String {
    format!("{payee}, {}, came in to {account}. What would you like to do with it?", money::plain(amount))
}
pub fn fill_came_in_many(n: usize, total: Decimal) -> String {
    format!("{n} deposits came in, {} in all. What would you like to do with them?", money::plain(total))
}
pub fn fill_refill_choice(total: Decimal, baskets: usize) -> String {
    if total <= Decimal::ZERO {
        return "&Fill baskets back up to their usual amounts (they're all full, or have no usual amount)".to_owned();
    }
    format!("&Fill baskets back up to their usual amounts: {} into {baskets} {}", money::plain(total), if baskets == 1 { "basket" } else { "baskets" })
}
pub fn fill_plan_text(b: &Budget, plan: &[(String, Decimal)], available: Decimal, month: &str) -> String {
    if plan.is_empty() {
        return "Every basket is at its usual amount, or has none set. Set a basket's usual amount with Enter on the Baskets screen.".to_owned();
    }
    let mut lines = Vec::new();
    for (name, value) in plan {
        let need = if crate::baskets::is_ripening(b, month) { crate::baskets::promised(b, name, month) } else { crate::baskets::needs(b, name, month) };
        if *value <= Decimal::ZERO {
            lines.push(format!("{name}: nothing, the money runs out first. It needs {}.", money::plain(need)));
        } else if *value >= need {
            lines.push(format!("{name}: {}, which fills it.", money::plain(*value)));
        } else {
            lines.push(format!("{name}: {} of the {} it needs.", money::plain(*value), money::plain(need)));
        }
    }
    let rest = available - plan.iter().map(|p| p.1).sum::<Decimal>();
    lines.push(format!("Still ready for baskets after this: {}.", money::plain(rest)));
    lines.join("\r\n")
}
pub fn fill_box_label(b: &Budget, basket: &str, month: &str) -> String {
    format!("{basket} (has {}, usual {}):", money::plain(crate::baskets::left(b, basket, month)), money::plain(crate::baskets::usual(b, basket, month)))
}
pub fn fill_box_help(b: &Budget, basket: &str, month: &str) -> String {
    let need = crate::baskets::needs(b, basket, month);
    if need > Decimal::ZERO {
        format!("It needs {} to be full. Leave it empty to put nothing in.", money::plain(need))
    } else {
        "Leave it empty to put nothing in.".to_owned()
    }
}
pub fn fill_bad_amount(basket: &str) -> String {
    format!("The amount for {basket} isn't an amount Money Grove can read. Type an amount like 25.00, or leave it empty.")
}
pub fn fill_too_much(total: Decimal, available: Decimal) -> String {
    format!("That's {}, but only {} isn't in a basket. Please lower an amount.", money::plain(total), money::plain(available))
}
pub fn fill_done(amounts: &[(String, Decimal)], not_in_basket: Decimal) -> String {
    let what = if amounts.len() == 1 {
        format!("Put {} in {}.", money::plain(amounts[0].1), amounts[0].0)
    } else {
        let list: Vec<String> = amounts.iter().map(|(k, v)| format!("{k} {}", money::plain(*v))).collect();
        format!("Put {} in {} baskets: {}.", money::plain(amounts.iter().map(|a| a.1).sum()), amounts.len(), list.join(", "))
    };
    format!("{what} {} isn't in a basket.", money::plain(not_in_basket.max(Decimal::ZERO)))
}
pub fn fill_left_out(not_in_basket: Decimal) -> String {
    format!("Nothing put in baskets. {} isn't in a basket; Fill baskets, Ctrl+Shift+F, puts it in later.", money::plain(not_in_basket.max(Decimal::ZERO)))
}
pub fn basket_already_first(basket: &str) -> String {
    format!("{basket} is already filled first.")
}
pub fn basket_already_last(basket: &str) -> String {
    format!("{basket} is already filled last.")
}
pub fn undo_move_basket_order(basket: &str) -> String {
    format!("moving {basket} in the fill order")
}
pub fn basket_order_said(basket: &str, place: i32, of: usize) -> String {
    format!("{basket} is now filled {} of {of}.", ordinal(place))
}
pub fn over_plan_choices_by_hand(not_in_basket: Decimal) -> [String; 4] {
    [
        "Move money from another basket".to_owned(),
        format!("Put in money that isn't in a basket ({})", money::plain(not_in_basket)),
        "Change the usual amount".to_owned(),
        "Leave it".to_owned(),
    ]
}

pub const DELETE_CATEGORY_TITLE: &str = "Delete a category - Money Grove";
pub fn delete_category_question(name: &str, subs: usize) -> String {
    let under = match subs {
        0 => String::new(),
        1 => " and the category under it".to_owned(),
        _ => format!(" and the {subs} categories under it"),
    };
    format!("Delete {name}{under} for good? Nothing uses it. Control Z in the main window brings it back.")
}
pub fn delete_category_used(name: &str, txns: usize, bills: usize) -> String {
    let mut parts = Vec::new();
    if txns > 0 {
        parts.push(format!("{txns} {}", if txns == 1 { "transaction" } else { "transactions" }));
    }
    if bills > 0 {
        parts.push(format!("{bills} {}", if bills == 1 { "bill or income" } else { "bills and income" }));
    }
    let they = if txns + bills == 1 { "it" } else { "they" };
    format!("{name} is used by {}. Where should {they} go? Its basket money goes back to not being in a basket. Control Z in the main window brings it all back.", parts.join(" and "))
}
pub const DELETE_LEAVE_EMPTY: &str = "Leave them with no category";
pub const DELETE_BUTTON: &str = "Delete";
pub fn undo_delete_category(name: &str) -> String {
    format!("deleting {name}")
}
pub fn category_deleted(name: &str) -> String {
    format!("{name} deleted.")
}
pub fn category_deleted_into(name: &str, into: &str) -> String {
    format!("{name} deleted. What used it is in {into} now.")
}

// ----- sorting, columns and finding -----
pub fn menu_txn_sort(key: &str) -> &'static str {
    use crate::storage::txn_sorts::*;
    match key {
        PAYEE => "Sort transactions by &payee",
        AMOUNT => "Sort transactions by &amount",
        CATEGORY => "Sort transactions by &category",
        STATUS => "Sort transactions by &status",
        _ => "Sort transactions by &date",
    }
}
pub fn menu_account_sort(key: &str) -> &'static str {
    use crate::storage::account_sorts::*;
    match key {
        NAME => "Sort accounts by &name",
        BALANCE => "Sort accounts by &balance",
        TYPE => "Sort accounts by &type",
        _ => "Sort accounts in &my order",
    }
}
fn txn_order_words(key: &str, reversed: bool) -> &'static str {
    use crate::storage::txn_sorts::*;
    match (key, reversed) {
        (PAYEE, false) => "by payee, A to Z",
        (PAYEE, true) => "by payee, Z to A",
        (AMOUNT, false) => "by amount, largest first",
        (AMOUNT, true) => "by amount, smallest first",
        (CATEGORY, false) => "by category, A to Z",
        (CATEGORY, true) => "by category, Z to A",
        (STATUS, false) => "by status, not cleared first",
        (STATUS, true) => "by status, cleared first",
        (_, false) => "by date, newest first",
        (_, true) => "by date, oldest first",
    }
}
pub fn txn_sort_said(key: &str, reversed: bool) -> String {
    format!("Transactions sorted {}.", txn_order_words(key, reversed))
}
pub fn account_sort_said(key: &str, reversed: bool) -> String {
    use crate::storage::account_sorts::*;
    let how = match (key, reversed) {
        (NAME, false) => "by name, A to Z",
        (NAME, true) => "by name, Z to A",
        (BALANCE, false) => "by balance, largest first",
        (BALANCE, true) => "by balance, smallest first",
        (TYPE, false) => "by type: checking, savings, credit cards, then cash",
        (TYPE, true) => "by type, reversed",
        (_, false) => "in your order",
        (_, true) => "in your order, reversed",
    };
    format!("Accounts sorted {how}.")
}
pub fn columns_moved(name: &str, place: usize, of: usize) -> String {
    format!("{name}, {place} of {of}.")
}
pub fn columns_said(names: &[String]) -> String {
    format!("Columns: {}.", names.join(", "))
}
pub fn find_closed_account(name: &str) -> String {
    format!("{name} (closed)")
}
pub fn find_found_count(n: usize) -> String {
    if n == 1 { "1 transaction found.".to_owned() } else { format!("{n} transactions found.") }
}
pub fn find_amount_unreadable(typed: &str) -> String {
    format!("\"{typed}\" can't be read as an amount. Type an amount like 12.50, or a range like 10 to 20.")
}
pub fn find_date_unreadable(typed: &str) -> String {
    format!("\"{typed}\" can't be read as a date. Type a date like 11/23/2026, Nov 23, or today.")
}
pub fn find_in_closed_account(name: &str) -> String {
    format!("That transaction is in {name}, which is closed. To see it there, reopen the account with Accounts, Closed accounts.")
}

// ----- end of the month: leftovers -----
pub fn eom_title(month: &str) -> String {
    format!("End of {} - Money Grove", month_name(month))
}
pub fn eom_intro(month: &str) -> String {
    let today = crate::schedule::today();
    let this_month = month == crate::baskets::this_month();
    let last_day = crate::dates::add_days(today, 1).month() != today.month();
    let start = if !this_month {
        format!("{} has ended. Here's what's left over.", month_name(month))
    } else if last_day {
        format!("{} ends today. Here's what's left over.", month_name(month))
    } else {
        format!("{} isn't over yet, so this is what's left over so far.", month_name(month))
    };
    format!("{start} Keep it where it is is chosen to start with, so nothing moves unless you choose.")
}
pub fn eom_free_text(f: &crate::end_of_month::LeftoverFigures) -> String {
    let main = f.main.as_ref().map(|a| a.name.as_str()).unwrap_or("");
    let mut kept = Vec::new();
    if f.buffer > Decimal::ZERO {
        kept.push(format!("your {} safety buffer", money::plain(f.buffer)));
    }
    if f.bills_ahead > Decimal::ZERO {
        kept.push(format!(
            "{} for bills due {}",
            money::plain(f.bills_ahead),
            f.next_income.map_or_else(|| "in the next 30 days".to_owned(), |d| format!("before your next income, {}", day_name_date(d)))
        ));
    }
    if f.in_baskets > Decimal::ZERO {
        kept.push(format!("{} in your baskets", money::plain(f.in_baskets)));
    }
    if f.in_goals > Decimal::ZERO {
        kept.push(format!("{} in goals kept there", money::plain(f.in_goals)));
    }
    let after = if kept.is_empty() { String::new() } else { format!(" That's after keeping {}.", parts_said(&kept)) };
    let mut s = if f.free <= Decimal::ZERO {
        format!("Nothing in {main} is free to move right now.{after}")
    } else if f.saved_shown > Decimal::ZERO {
        format!(
            "{main} has {} free to move: {} left over, and {} saved because bills came in under their estimates.{after}",
            money::plain(f.free),
            money::plain(f.left_over()),
            money::plain(f.saved_shown)
        )
    } else {
        format!("{main} has {} left over, free to move.{after}", money::plain(f.free))
    };
    if f.saved_on_bills > f.saved_shown {
        s += &if f.saved_shown > Decimal::ZERO {
            format!(" Bills came in {} under their estimates, but only {} of that is still free to move.", money::plain(f.saved_on_bills), money::plain(f.saved_shown))
        } else {
            format!(" Bills came in {} under their estimates, but that money isn't free to move now.", money::plain(f.saved_on_bills))
        };
    }
    s
}
pub fn eom_baskets_text(f: &crate::end_of_month::LeftoverFigures) -> String {
    let list: Vec<String> = f.basket_leftovers.iter().map(|(k, v)| format!("{k} {}", money::plain(*v))).collect();
    format!("Your baskets have {} left over: {}. Kept in the baskets, it rolls over to next month.", money::plain(f.basket_total()), parts_said(&list))
}
pub fn eom_basket_item(basket: &str, amount: Decimal) -> String {
    format!("{basket}, {}", money::plain(amount))
}
pub fn eom_goal_item(b: &Budget, g: &crate::model::Goal) -> String {
    let a = b.find_account(g.account_id.as_deref()).map(|a| a.name.as_str()).unwrap_or("");
    let of = if g.target > Decimal::ZERO { format!(", {} of {}", money::plain(crate::goals::saved(b, g)), money::plain(g.target)) } else { String::new() };
    format!("{}, in {a}{of}", g.name)
}
/// The "what to do" choices: 0 keep, 1 toward a goal, 2 to savings.
pub fn eom_choice_name(option: usize, baskets: bool) -> &'static str {
    match option {
        1 => "Put it toward a goal",
        2 => "Move it to savings",
        _ if baskets => "Keep it in the baskets",
        _ => "Keep it where it is",
    }
}
pub fn eom_too_much(free: Decimal) -> String {
    format!("Only {} is free to move.", money::plain(free))
}
pub fn eom_moved(amount: Decimal, to: &str) -> String {
    format!("Moved {} to {to}.", money::plain(amount))
}
pub fn eom_target_name(b: &Budget, t: &crate::end_of_month::LeftoverTarget) -> String {
    match t {
        crate::end_of_month::LeftoverTarget::Goal(id) => b.find_goal(Some(id)).map(|g| g.name.clone()).unwrap_or_default(),
        crate::end_of_month::LeftoverTarget::Savings(id) => b.find_account(Some(id)).map(|a| a.name.clone()).unwrap_or_default(),
    }
}
pub fn eom_baskets_moved(amount: Decimal, to: &str) -> String {
    format!("Moved {} of basket leftovers to {to}.", money::plain(amount))
}
pub fn eom_could_not_move(amount: Decimal) -> String {
    format!("{} of basket leftovers stayed, because the account didn't have more above its safety buffer.", money::plain(amount))
}
pub fn total_said(account: &str, total: &str) -> String {
    format!("{account} total balance {total}.")
}

pub fn days_choice(n: i32) -> String {
    format!("{n} days")
}
pub const FILL_WAY_CHOICES: [&str; 2] = ["Let it ripen, and pick it into the basket when the money is there", "Put money in baskets right away, only what's there"];
pub const PAST_WHATS_IN_CHOICES: [&str; 2] = ["Take the rest from its ripening money", "Call the basket short"];

// ----- reports -----
pub fn report_name(kind: &str) -> &'static str {
    use crate::reports::*;
    match kind {
        SPENDING => "Spending by category",
        BALANCES => "Balances over time",
        BILLS => "Bills and income, paid and coming up",
        GOAL_PROGRESS => "Goal progress",
        FIND => "Find transactions",
        _ => "Money in and out",
    }
}
pub fn period_choice_name(kind: &str) -> &'static str {
    use crate::reports::periods::*;
    match kind {
        LAST_MONTH => "Last month",
        THIS_YEAR => "This year",
        LAST_YEAR => "Last year",
        ALL => "All time",
        CUSTOM => "Dates I choose",
        _ => "This month",
    }
}
pub fn difference(d: Decimal) -> String {
    if d > Decimal::ZERO {
        format!("{} more in", money::plain(d))
    } else if d < Decimal::ZERO {
        format!("{} more out", money::plain(-d))
    } else {
        "even".to_owned()
    }
}
pub fn compared(d: Decimal) -> String {
    if d > Decimal::ZERO {
        format!("{} more", money::plain(d))
    } else if d < Decimal::ZERO {
        format!("{} less", money::plain(-d))
    } else {
        "the same".to_owned()
    }
}
fn more_less(d: Decimal, than: &str) -> String {
    if d > Decimal::ZERO {
        format!("{} more than {than}", money::plain(d))
    } else if d < Decimal::ZERO {
        format!("{} less than {than}", money::plain(-d))
    } else {
        format!("the same as {than}")
    }
}
fn during(p: &crate::reports::Period) -> String {
    let base = if p.kind == crate::reports::periods::ALL { "Over all time".to_owned() } else { format!("In {}", p.name) };
    if p.so_far() { format!("{base} so far") } else { base }
}
pub fn report_nothing_in(period: &str) -> String {
    format!("Nothing came in or went out in {period}.")
}
pub fn report_nothing_spent(period: &str) -> String {
    format!("Nothing was spent in {period}.")
}
pub fn in_out_summary(p: &crate::reports::Period, money_in: Decimal, money_out: Decimal, prev: Option<&crate::reports::Period>, prev_out: Decimal, prev_has_data: bool) -> String {
    let mut s = format!("{}, {} came in and {} was spent.", during(p), money::plain(money_in), money::plain(money_out));
    if let Some(pr) = prev
        && prev_has_data
    {
        s += &format!(" That's {} spent.", more_less(money_out - prev_out, &pr.name));
    }
    s + " Transfers between your own accounts aren't counted."
}
#[allow(clippy::too_many_arguments)]
pub fn spending_summary(p: &crate::reports::Period, total: Decimal, categories: usize, top: &str, top_amount: Decimal, prev: Option<&crate::reports::Period>, prev_total: Decimal, prev_has_data: bool) -> String {
    if categories == 0 {
        return report_nothing_spent(&p.name);
    }
    let mut s = format!(
        "{}, {} was spent across {categories} {}. The most was {top}, {}.",
        during(p),
        money::plain(total),
        if categories == 1 { "category" } else { "categories" },
        money::plain(top_amount)
    );
    if let Some(pr) = prev
        && prev_has_data
    {
        s += &format!(" In all, that's {}.", more_less(total - prev_total, &pr.name));
    }
    s
}
pub fn balances_summary(several: bool, only: Option<&Account>, from: NaiveDate, start: Decimal, to: NaiveDate, end: Decimal) -> String {
    let who = if several { "All your accounts together".to_owned() } else { only.map(|a| a.name.clone()).unwrap_or_default() };
    let said = |v: Decimal| if only.is_some() { money::balance(only, v, true) } else { money::say(v) };
    let change = if end == start {
        ", no change.".to_owned()
    } else {
        format!(", {}{}", money::plain((end - start).abs()), if end > start { " more." } else { " less." })
    };
    format!("{who} went from {} on {} to {} on {}{change}", said(start), from.format("%B %-d"), said(end), to.format("%B %-d"))
}
pub fn status_not_yet(income: bool) -> &'static str {
    if income { "Not received yet" } else { "Not paid yet" }
}
pub fn bills_summary(p: &crate::reports::Period, paid: usize, paid_total: Decimal, coming: usize, coming_total: Decimal, late: usize) -> String {
    let mut s = if paid == 0 {
        "No bills were paid".to_owned()
    } else {
        format!("{paid}{} paid, {} in all,", if paid == 1 { " bill was" } else { " bills were" }, money::plain(paid_total))
    };
    s += &format!(" in {}{}.", p.name, if p.so_far() { " so far" } else { "" });
    if late > 0 {
        s += &format!(" {late}{} past {} date and not paid yet.", if late == 1 { " is" } else { " are" }, if late == 1 { "its" } else { "their" });
    }
    if coming == 0 {
        s += " No bills are coming up in the next 30 days.";
    } else {
        s += &format!(" {coming}{} coming up in the next 30 days, about {}.", if coming == 1 { " is" } else { " are" }, money::plain(coming_total));
    }
    s
}
pub fn goals_summary(b: &Budget) -> String {
    if b.goals.is_empty() {
        return NO_GOALS_YET.to_owned();
    }
    let reached = b.goals.iter().filter(|g| crate::goals::is_reached(b, g)).count();
    let n = b.goals.len();
    let mut s = format!("{n}{}{}. ", if n == 1 { " goal" } else { " goals" }, if reached > 0 { format!(", {reached} reached") } else { String::new() });
    // The closest to its target; the first of any tie, as C#'s OrderByDescending keeps order.
    let mut closest: Option<&crate::model::Goal> = None;
    for g in b.goals.iter().filter(|g| !crate::goals::is_reached(b, g) && g.target > Decimal::ZERO) {
        if closest.is_none_or(|c| crate::goals::percent(b, g) > crate::goals::percent(b, c)) {
            closest = Some(g);
        }
    }
    if let Some(c) = closest {
        s += &format!("Closest to its target: {}", goal_progress(b, c));
    }
    s.trim().to_owned()
}
pub fn find_nothing(q: &str, period: &str) -> String {
    format!("Nothing matches \"{q}\" in {period}.")
}
pub fn find_summary(n: usize, q: &str, period: &str, net: Decimal) -> String {
    format!(
        "{n}{} \"{q}\" in {period}, {} altogether.",
        if n == 1 { " transaction matches" } else { " transactions match" },
        if net >= Decimal::ZERO { format!("{} out", money::plain(net)) } else { format!("{} in", money::plain(-net)) }
    )
}
pub fn report_made_by(d: NaiveDate) -> String {
    format!("Made by Money Grove on {}.", d.format("%B %-d, %Y"))
}
pub fn report_saved(file: &str) -> String {
    format!("Saved {file}.")
}
pub fn print_failed(why: &str) -> String {
    format!("Printing didn't work: {why} You can save the report as a web page and print it from your browser.")
}

// ----- importing: what's said about a statement -----

fn mmm_d(d: NaiveDate) -> String {
    d.format("%b %-d").to_string()
}

fn full_date(d: NaiveDate) -> String {
    format!("{}, {}", money::day_name(d), month_day_year(d))
}

pub fn import_could_not_read(file: &str, why: &str) -> String {
    format!("I couldn't read {file}. {why}")
}

pub fn csv_check_question(l: &crate::statement::StatementLine) -> String {
    format!(
        "Money Grove read the first transaction in this file as: {}, {}, {}{}. Is that right?",
        full_date(l.date),
        l.description,
        money::show(l.amount.abs()),
        if l.amount < Decimal::ZERO { " money out" } else { " money in" }
    )
}

pub fn import_title(account: &str) -> String {
    format!("Import a statement into {account} - Money Grove")
}

pub fn import_summary(st: &crate::statement::Statement) -> String {
    let kind = st.file_kind.as_str();
    let n = st.lines.len();
    let total: Decimal = st.lines.iter().map(|l| l.amount).sum();
    let mut s = format!(
        "{}: {n} {}, {} in and {} out.",
        match &st.period {
            Some(p) => format!("{p} {kind}"),
            None => {
                let mut c = kind.chars();
                c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
            }
        },
        if n == 1 { "transaction" } else { "transactions" },
        money::plain(st.money_in()),
        money::plain(st.money_out())
    );
    if st.adds_up() {
        s += &format!(" It adds up: from {} to {}.", money::say(st.start_balance.unwrap()), money::say(st.end_balance.unwrap()));
    } else if st.difference().is_some() {
        let (a, e) = (st.start_balance.unwrap(), st.end_balance.unwrap());
        s += &format!(
            " It doesn't add up: starting at {}, these transactions come to {}, but the statement ends at {}. Some lines may have been read wrong; check the list, or the choices below.",
            money::say(a),
            money::say(a + total),
            money::say(e)
        );
    } else if let (Some(a), None, true) = (st.start_balance, st.end_balance, n > 0) {
        s += &format!(" It starts at {}, and its transactions bring it to {}.", money::say(a), money::say(a + total));
    } else if let Some(e) = st.end_balance {
        s += &format!(" It gives an ending balance of {}, and after importing I'll check the account against it.", money::say(e));
    } else if kind == "statement" {
        s += " The statement's starting and ending balances weren't found, so I couldn't check that it adds up.";
    } else {
        s += " It has no balances in it to check against.";
    }
    let not_cleared = st.lines.iter().filter(|l| l.not_cleared && !l.pending).count();
    if not_cleared > 0 {
        s += &format!(
            " {not_cleared} {} cleared yet in the file, so {} in not cleared.",
            if not_cleared == 1 { "isn't" } else { "aren't" },
            if not_cleared == 1 { "it comes" } else { "they come" }
        );
    }
    let pending = st.lines.iter().filter(|l| l.pending).count();
    if pending > 0 {
        s += &format!(
            " {pending} {} still pending at the bank, so {} marked cleared.",
            if pending == 1 { "is" } else { "are" },
            if pending == 1 { "it isn't" } else { "they aren't" }
        );
    }
    s
}

pub fn import_counts(items: &[crate::importer::ImportItem]) -> String {
    use crate::importer::ImportKind as K;
    let count = |k: K| items.iter().filter(|i| i.kind == k).count();
    let mut parts = Vec::new();
    let one = |n: usize, single: &str, many: &str| format!("{n} {}", if n == 1 { single } else { many });
    let (m, bills, tr, nw, amb, before, done) =
        (count(K::Match), count(K::PaysBill), count(K::Transfer), count(K::New), count(K::Ambiguous), count(K::BeforeStart), count(K::AlreadyImported));
    if m > 0 {
        parts.push(one(m, "matches what you entered", "match what you entered"));
    }
    if bills > 0 {
        parts.push(one(bills, "pays a bill or income you set up", "pay bills or income you set up"));
    }
    if tr > 0 {
        parts.push(one(tr, "is a transfer between your accounts", "are transfers between your accounts"));
    }
    if nw > 0 {
        parts.push(format!("{nw} new"));
    }
    if amb > 0 {
        parts.push(one(amb, "could be more than one of your entries; you'll choose from Needs attention", "could each be more than one of your entries; you'll choose from Needs attention"));
    }
    if before > 0 {
        parts.push(one(before, "is from before this account's starting date, left out unless you check it", "are from before this account's starting date, left out unless you check them"));
    }
    if done > 0 {
        parts.push(one(done, "was imported before and is skipped", "were imported before and are skipped"));
    }
    format!("{}. Checked transactions are imported; Space checks or unchecks one.", parts.join(", "))
}

pub fn import_item_text(b: &crate::model::Budget, it: &crate::importer::ImportItem) -> String {
    use crate::importer::ImportKind as K;
    let l = &it.line;
    let head = format!(
        "{}, {}, {}{}. ",
        mmm_d(l.date),
        if l.description.is_empty() { "no description" } else { &l.description },
        money::plain(l.amount),
        if l.amount < Decimal::ZERO { " out" } else { " in" }
    );
    let what = match it.kind {
        K::Match => match b.find_txn(it.match_id.as_deref()) {
            Some(t) => format!(
                "Matches your entry {}, {}{}{}",
                t.payee,
                mmm_d(t.when()),
                if t.interest_of.is_some() && t.amount != l.amount {
                    format!(", and changes it from {} to the statement's {}", money::plain(-t.amount), money::plain(-l.amount))
                } else {
                    String::new()
                },
                if t.cleared { ", already cleared." } else { ", and clears it." }
            ),
            None => "Matches one of your entries.".into(),
        },
        K::PaysBill => match b.find_recurring(it.bill_id.as_deref()) {
            Some(r) if r.is_income() => format!("Marks {} received.", r.name),
            Some(r) => format!("Marks your bill {} paid.", r.name),
            None => "Marks a bill paid.".into(),
        },
        K::Transfer => format!(
            "{}{}.",
            if l.amount < Decimal::ZERO { "Transfer to " } else { "Transfer from " },
            b.find_account(it.other_id.as_deref()).map_or("another account", |a| a.name.as_str())
        ),
        K::Ambiguous => format!("{} of your entries could be this; you'll choose from Needs attention.", it.candidates.len()),
        K::BeforeStart => "Before this account's starting date, so it's already in the starting balance.".into(),
        _ => {
            if it.category.is_empty() {
                "New.".into()
            } else {
                format!("New, category {}.", it.category)
            }
        }
    };
    format!(
        "{head}{what}{}",
        if l.pending {
            " Pending at the bank."
        } else if l.not_cleared {
            " Not cleared yet."
        } else {
            ""
        }
    )
}

pub fn import_done(r: &crate::importer::ImportResult, account: &str, st: &crate::statement::Statement, difference: Option<Decimal>) -> String {
    let mut parts = Vec::new();
    if r.cleared > 0 {
        parts.push(format!("{} cleared", r.cleared));
    }
    if r.bills_paid > 0 {
        parts.push(format!("{} {} paid", r.bills_paid, if r.bills_paid == 1 { "bill or income marked" } else { "bills or income marked" }));
    }
    if r.transfers > 0 {
        parts.push(format!("{} {}", r.transfers, if r.transfers == 1 { "transfer" } else { "transfers" }));
    }
    if r.added > 0 {
        parts.push(format!("{} added as new", r.added));
    }
    if r.questions > 0 {
        parts.push(format!("{} {} you to choose, in Needs attention", r.questions, if r.questions == 1 { "needs" } else { "need" }));
    }
    if r.already_imported > 0 {
        parts.push(format!("{} already imported", r.already_imported));
    }
    if r.left > 0 {
        parts.push(format!("{} left out", r.left));
    }
    let mut s = format!("Imported into {account}: {}.", if parts.is_empty() { "nothing changed".into() } else { parts.join(", ") });
    if let (Some(d), Some(end)) = (difference, st.end_balance) {
        if d.abs() < Decimal::new(5, 3) {
            s += &format!(" {account} matches the statement's ending balance of {}.", money::say(end));
        } else {
            s += &format!(
                " The statement ends at {}, and {account} shows {} {} up to that date. Something you entered may not be on the statement yet, or the other way round.",
                money::say(end),
                money::plain(d.abs()),
                if d > Decimal::ZERO { "more" } else { "less" }
            );
        }
    }
    s + " Ctrl+Z undoes the whole import."
}

pub fn undo_import(account: &str) -> String {
    format!("importing into {account}")
}

pub fn statement_no_balance(first: NaiveDate) -> String {
    format!(
        "This file doesn't say what the balance was, so the next form starts the account at $0.00. Please change the balance to what was in the account just before {}, the date of the file's first transaction.",
        full_date(first)
    )
}

pub fn mtf_new_account(name: &str) -> String {
    format!("Add a new account, {name}")
}

pub fn import_candidate(t: &crate::model::Txn) -> String {
    format!(
        "Your entry {}, {}, {}{}{}",
        t.payee,
        money::day_name(t.when()),
        month_day(t.when()),
        if t.cleared { ", cleared" } else { ", not cleared yet" },
        if t.memo.is_empty() { String::new() } else { format!(", {}", t.memo) }
    )
}

pub fn csv_start_row(n: usize, row: Option<&[String]>) -> String {
    match row {
        None => format!("Row {n}"),
        Some(r) => format!("Row {n}: {}", short(&r.iter().filter(|c| !c.is_empty()).cloned().collect::<Vec<_>>().join(", "), 60)),
    }
}

fn short(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_owned() } else { s.chars().take(max).collect::<String>() + "…" }
}

pub fn csv_column(n: usize, heading: Option<&str>, example: Option<&str>) -> String {
    format!(
        "Column {n}{}{}",
        heading.filter(|h| !h.trim().is_empty()).map(|h| format!(", {h}")).unwrap_or_default(),
        example.filter(|e| !e.trim().is_empty()).map(|e| format!(", for example {}", short(e, 40))).unwrap_or_default()
    )
}

// ----- the setup assistant -----

pub fn step_title(n: usize, total: usize, name: &str) -> String {
    format!("Step {n} of {total}: {name}")
}

pub fn folder_problem(why: &str) -> String {
    format!("I couldn't use that folder: {why}")
}

pub fn more_accounts_question(names: &[String]) -> String {
    let list = match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        Some((last, _)) => last.clone(),
        None => String::new(),
    };
    format!(
        "You have {}: {list}. Would you like to add another account now? You can always add one later from the Accounts menu.",
        if names.len() == 1 { "1 account".to_owned() } else { format!("{} accounts", names.len()) }
    )
}

pub fn setup_wrap_up(b: &crate::model::Budget) -> String {
    use crate::model::opening_speech;
    let names: Vec<String> = b.open_accounts().map(|a| a.name.clone()).collect();
    let mode = b.settings.opening_speech.as_deref().unwrap_or("");
    let opening = if mode == opening_speech::ALL_TOTAL {
        OPENING_ALL_TOTAL.to_owned()
    } else if mode == opening_speech::MAIN_ACCOUNT {
        format!("{} ({})", OPENING_MAIN, b.find_account(b.settings.main_account_id.as_deref()).map_or("", |a| a.name.as_str()))
    } else {
        OPENING_COMBINATION.to_owned()
    };
    format!(
        "Accounts: {}.\nWhen Money Grove opens: {opening}.\nLooking ahead: {} days.\n\nA few keys to start with: Enter opens an account, Escape goes back, N adds a transaction, Space clears one, T says the total balance, C the cleared balance, A the all accounts total, and F1 opens help with every key.",
        if names.is_empty() { "none yet".to_owned() } else { names.join(", ") },
        b.settings.look_ahead_days
    )
}

// ----- updates -----

pub fn update_check_failed(why: &str) -> String {
    format!("I couldn't check for updates right now. Your computer may be offline, or the update page may be unavailable. Details: {why}")
}

pub fn up_to_date(v: &str) -> String {
    format!("You have the newest version, {v}.")
}

pub fn update_available(newer: &str, current: &str, notes: Option<&str>) -> String {
    format!(
        "Money Grove {newer} is available. You have {current}.{}\n\nInstalling closes Money Grove, saves and backs up your budget first, installs the update, and opens Money Grove again. Your budgets and settings aren't changed.",
        notes.map(str::trim).filter(|n| !n.is_empty()).map(|n| format!("\n\nWhat's new: {n}")).unwrap_or_default()
    )
}

pub fn update_skipped(v: &str) -> String {
    format!("Version {v} skipped. Check for updates in the Help menu still offers it.")
}

pub fn update_download_failed(why: &str) -> String {
    format!("The update didn't download, so nothing was changed. Details: {why}")
}

pub fn update_ready(v: &str) -> String {
    format!("Version {v} is downloaded and checked. Your budget is saved and backed up. Money Grove will now close, install the update, and open again in a moment.")
}

pub fn update_install_failed(why: &str) -> String {
    format!("I couldn't start the installer, so nothing was changed. Details: {why}")
}

// ----- choosing sounds -----

pub fn play_sound(name: &str) -> String {
    format!("Play {name}")
}

/// A sound's name, from its file name ("money-in").
pub fn sound_name(file: &str) -> &'static str {
    match file {
        "startup" => "Greeting when Money Grove opens",
        "money-in" => "Money in",
        "money-out" => "Money out",
        "transfer" => "Transfer",
        "bill-due" => "Bill coming due",
        "overdraw" => "Possible overdraw",
        "cleared" => "Transaction cleared",
        "goal-reached" => "Goal reached",
        "fruit-pluck" => "Money goes into a basket",
        "leaf-rustle" => "A tree grows",
        "saved" => "Saved, with Ctrl+S",
        "save-failed" => "Saving didn't work",
        "bill-added" => "A bill or repeating transfer is added",
        "income-added" => "Income is added",
        "voice-backup" => "Money Grove's voice switches to the backup voice (such as when the internet is down)",
        "voice-back" => "Money Grove's voice is back (such as when the internet returns)",
        "bird-drop" => "The bird drops water into a pond, on a transfer",
        "bird-flight" => "The bird flies, when money moves",
        _ => "The bird helper (trying sounds)",
    }
}

pub fn sound_description(file: &str, alternate: bool) -> &'static str {
    let (alt, standard) = match file {
        "startup" => ("a short pattern of low chirps", "a robin's song"),
        "money-in" => ("three short taps", "a coin dropping into a cup"),
        "money-out" => ("one long low tone", "a cash register's cha-ching"),
        "transfer" => ("a short sound, then a long one", "one note up, one note down"),
        "bill-due" => ("two even taps", "a small hand bell"),
        "overdraw" => ("two long low tones", "a low, calm two-tone sound"),
        "cleared" => ("one short soft knock", "a water drop"),
        "goal-reached" => ("short, short, short, long", "a cluster of wind chimes"),
        "fruit-pluck" => ("a low pluck", "a twig snapping"),
        "leaf-rustle" => ("a soft rustle", "a soft rustle of dry leaves"),
        "saved" => ("one long tone, then a short one", "a flutter of wings and a small chirp, as the bird settles into its nest"),
        "save-failed" => ("short, long, short", "a knock and the bird's call, twice"),
        "bill-added" => ("one low tap, a pause, then two more", "a page turning, then two small bells going down"),
        "income-added" => ("two taps, a pause, then one more", "a page turning, then two small bells going up"),
        "voice-backup" => ("long, long, short, low", "a soft glide down, and a smaller one after it"),
        "voice-back" => ("short, long, long", "a soft glide up, then a small bright bell"),
        "bird-drop" => ("a higher water drop", "a clear, low water drop"),
        "bird-flight" => ("a quicker flutter", "a bird's wings as it takes off"),
        _ => ("one low chirp", "a robin's short chirp"),
    };
    if alternate { alt } else { standard }
}

pub const DARK_MODE_CHOICES: [&str; 3] = ["Follow Windows (dark when Windows apps are dark)", "Always", "Never"];
pub const DARK_MODE_VALUES: [&str; 3] = ["", "dark", "light"];

pub fn dark_mode_said(mode: &str, dark_now: bool, high_contrast: bool) -> String {
    let what = match mode {
        "dark" => "Dark colors always.".to_owned(),
        "light" => "Dark colors never.".to_owned(),
        _ => format!("Dark colors follow Windows{}", if dark_now { ", which is dark now." } else { ", which is light now." }),
    };
    let what = format!("{what} The windows change the next time you open Money Grove; the pictures change now.");
    if high_contrast { format!("{what} High contrast is on, so its colors are used instead.") } else { what }
}
