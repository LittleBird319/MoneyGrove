//! The budget, as it is saved: readable JSON, field for field the same as the C# Money Grove's, so
//! both can open the same file. Dates are yyyy-MM-dd text and kinds plain words.

use chrono::{Local, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer, Serialize};

use crate::serde_util::{dec, dec_opt, or_default};

pub mod account_types {
    pub const CHECKING: &str = "checking";
    pub const SAVINGS: &str = "savings";
    pub const CREDIT_CARD: &str = "credit card";
    pub const CASH: &str = "cash";
    pub const LOAN: &str = "loan";
    pub const ALL: [&str; 5] = [CHECKING, SAVINGS, CREDIT_CARD, CASH, LOAN];
}

pub mod txn_kinds {
    pub const MONEY_OUT: &str = "money out";
    pub const MONEY_IN: &str = "money in";
    pub const TRANSFER: &str = "transfer";
    pub const REFUND: &str = "refund";
}

pub mod opening_speech {
    pub const COMBINATION: &str = "combination";
    pub const ALL_TOTAL: &str = "all accounts total";
    pub const MAIN_ACCOUNT: &str = "main account";
}

pub mod rec_kinds {
    pub const BILL: &str = "bill";
    pub const INCOME: &str = "income";
    pub const TRANSFER: &str = "transfer";
}

pub mod frequencies {
    pub const WEEKLY: &str = "weekly";
    pub const EVERY_TWO_WEEKS: &str = "every 2 weeks";
    pub const TWICE_A_MONTH: &str = "twice a month";
    pub const MONTHLY: &str = "monthly";
    pub const YEARLY: &str = "yearly";
    pub const CUSTOM: &str = "custom";
    pub const ALL: [&str; 6] = [WEEKLY, EVERY_TWO_WEEKS, TWICE_A_MONTH, MONTHLY, YEARLY, CUSTOM];
}

pub mod weekend_rules {
    pub const AS_IS: &str = "as is";
    pub const BEFORE: &str = "Friday before";
    pub const AFTER: &str = "Monday after";
    /// Saturday to Friday, Sunday to Monday.
    pub const NEAREST: &str = "nearest weekday";
    pub const ALL: [&str; 4] = [AS_IS, BEFORE, AFTER, NEAREST];
}

pub mod budget_styles {
    pub const BASKETS: &str = "baskets";
    pub const LIMITS: &str = "limits";
    pub const TRACKING: &str = "tracking";
}

pub mod goal_kinds {
    pub const SAVE: &str = "save";
    pub const DEBT: &str = "debt";
    pub const EMERGENCY: &str = "emergency";
    pub const BILL: &str = "bill";
    pub const ALL: [&str; 4] = [SAVE, DEBT, EMERGENCY, BILL];
}

pub const CURRENT_FORMAT_VERSION: i32 = 3;
pub const OPEN_TO_HOME: &str = "home";

/// A new id: 12 hex digits, like the C# Money Grove's.
pub fn new_id() -> String {
    let n: u64 = rand::random();
    format!("{:012x}", n & 0xffff_ffff_ffff)
}

/// A 32-digit id (import questions).
pub fn new_long_id() -> String {
    let a: u128 = rand::random();
    format!("{a:032x}")
}

pub fn date_text(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

/// A yyyy-MM-dd date, or today when it can't be read (as the C# Money Grove does).
pub fn parse_date(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap_or_else(|_| crate::schedule::today())
}

pub fn stamp() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

fn str_or_empty<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(d)?.unwrap_or_default())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Budget {
    pub format_version: i32,
    #[serde(deserialize_with = "str_or_empty")]
    pub app: String,
    #[serde(deserialize_with = "str_or_empty")]
    pub name: String,
    #[serde(deserialize_with = "or_default")]
    pub settings: BudgetSettings,
    #[serde(deserialize_with = "or_default")]
    pub accounts: Vec<Account>,
    #[serde(deserialize_with = "or_default")]
    pub transactions: Vec<Txn>,
    #[serde(deserialize_with = "or_default")]
    pub recurring: Vec<Recurring>,
    #[serde(deserialize_with = "or_default")]
    pub categories: Vec<Category>,
    #[serde(deserialize_with = "or_default")]
    pub basket_amounts: Vec<BasketAmount>,
    #[serde(deserialize_with = "or_default")]
    pub basket_moves: Vec<BasketMove>,
    #[serde(deserialize_with = "or_default")]
    pub goals: Vec<Goal>,
    #[serde(deserialize_with = "or_default")]
    pub goal_moves: Vec<GoalMove>,
    /// Imported lines that could be more than one of your entries, waiting for you to say which.
    #[serde(deserialize_with = "or_default")]
    pub import_questions: Vec<ImportQuestion>,
    /// Baskets style: money put into a basket, from money that isn't in a basket.
    #[serde(deserialize_with = "or_default")]
    pub basket_fills: Vec<BasketFill>,
    /// The practice budget: made up, for trying things out.
    pub is_practice: bool,
    /// Stays the same when the file is moved or renamed: how this computer finds its password hint.
    pub id: Option<String>,
}

impl Default for Budget {
    fn default() -> Self {
        Budget {
            format_version: CURRENT_FORMAT_VERSION,
            app: "Money Grove".into(),
            name: "My budget".into(),
            settings: BudgetSettings::default(),
            accounts: Vec::new(),
            transactions: Vec::new(),
            recurring: Vec::new(),
            categories: Vec::new(),
            basket_amounts: Vec::new(),
            basket_moves: Vec::new(),
            goals: Vec::new(),
            goal_moves: Vec::new(),
            import_questions: Vec::new(),
            basket_fills: Vec::new(),
            is_practice: false,
            id: None,
        }
    }
}

impl Budget {
    /// What the C# Money Grove does after opening a file: fills in what's missing.
    pub fn fix_up(&mut self) {
        if self.id.as_deref().unwrap_or("").is_empty() {
            self.id = Some(new_id());
        }
        if self.settings.fills_from.is_none() {
            crate::baskets::start_fills(self);
        }
        if self.format_version < 3 && self.categories.is_empty() {
            crate::baskets::start_categories(self);
        }
        if self.format_version < 2 || self.settings.default_remind_days < 0 || self.settings.default_remind_days > 60 {
            self.settings.default_remind_days = 3;
        }
        if self.settings.look_ahead_days < 2 || self.settings.look_ahead_days > 7 {
            self.settings.look_ahead_days = 2;
        }
        if self.settings.opening_speech.as_deref().unwrap_or("").is_empty() {
            self.settings.opening_speech = Some(opening_speech::COMBINATION.into());
        }
    }

    pub fn find_account(&self, id: Option<&str>) -> Option<&Account> {
        let id = id?;
        self.accounts.iter().find(|a| a.id == id)
    }

    pub fn find_account_mut(&mut self, id: &str) -> Option<&mut Account> {
        self.accounts.iter_mut().find(|a| a.id == id)
    }

    pub fn find_txn(&self, id: Option<&str>) -> Option<&Txn> {
        let id = id?;
        self.transactions.iter().find(|t| t.id == id)
    }

    pub fn txn_index(&self, id: &str) -> Option<usize> {
        self.transactions.iter().position(|t| t.id == id)
    }

    pub fn find_txn_mut(&mut self, id: &str) -> Option<&mut Txn> {
        self.transactions.iter_mut().find(|t| t.id == id)
    }

    pub fn find_recurring(&self, id: Option<&str>) -> Option<&Recurring> {
        let id = id?;
        self.recurring.iter().find(|r| r.id == id)
    }

    pub fn find_recurring_mut(&mut self, id: &str) -> Option<&mut Recurring> {
        self.recurring.iter_mut().find(|r| r.id == id)
    }

    pub fn find_goal(&self, id: Option<&str>) -> Option<&Goal> {
        let id = id?;
        self.goals.iter().find(|g| g.id == id)
    }

    pub fn open_accounts(&self) -> impl Iterator<Item = &Account> {
        self.accounts.iter().filter(|a| !a.closed)
    }

    pub fn id(&self) -> &str {
        self.id.as_deref().unwrap_or("")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct BudgetSettings {
    pub setup_finished: bool,
    pub look_ahead_days: i32,
    pub opening_speech: Option<String>,
    pub main_account_id: Option<String>,
    /// Does the look-ahead overdraw check count income that hasn't arrived yet?
    pub count_expected_income: bool,
    pub default_remind_days: i32,
    pub bills_note_dismissed: bool,
    /// "baskets", "limits", "tracking", or empty (decide later).
    pub budget_style: Option<String>,
    pub no_yearly_bill_goal_offer: bool,
    /// Baskets style: the basket that covers any basket a payment leaves short.
    pub cover_from: Option<String>,
    pub no_auto_cover: bool,
    /// The last month ("yyyy-MM") whose end-of-month leftovers were answered or skipped.
    pub leftovers_done_month: Option<String>,
    pub tree_growth: Option<String>,
    /// Move bills and income off US bank holidays too. Not yet chosen: on when Windows is set to the United States.
    pub bank_holidays: Option<bool>,
    /// The month ("yyyy-MM") baskets began filling only when money is put in.
    pub fills_from: Option<String>,
    /// Where the budget opens: None for automatic, "home", or an account's id.
    pub open_to: Option<String>,
    /// The last day whose entries dated later were noticed as they arrived.
    pub arrivals_checked_through: Option<String>,
    /// Note who enters each transaction.
    pub note_entered_by: bool,
    /// Baskets style: put money in a basket right away, only when it's there (off: ripening).
    pub fill_right_away: bool,
    /// Ripening: when spending goes past what's in a basket, call the basket short.
    pub short_when_unripe: bool,
    /// Stop money that isn't in a basket from being moved in when spending goes past what a basket holds.
    pub no_ripe_first: bool,
}

impl Default for BudgetSettings {
    fn default() -> Self {
        BudgetSettings {
            setup_finished: false,
            look_ahead_days: 2,
            opening_speech: Some(opening_speech::COMBINATION.into()),
            main_account_id: None,
            count_expected_income: false,
            default_remind_days: 3,
            bills_note_dismissed: false,
            budget_style: None,
            no_yearly_bill_goal_offer: false,
            cover_from: None,
            no_auto_cover: false,
            leftovers_done_month: None,
            tree_growth: None,
            bank_holidays: None,
            fills_from: None,
            open_to: None,
            arrivals_checked_through: None,
            note_entered_by: false,
            fill_right_away: false,
            short_when_unripe: false,
            no_ripe_first: false,
        }
    }
}

impl BudgetSettings {
    pub fn uses_bank_holidays(&self) -> bool {
        self.bank_holidays.unwrap_or_else(crate::holidays::default_on)
    }

    pub fn opening_speech(&self) -> &str {
        self.opening_speech.as_deref().unwrap_or(opening_speech::COMBINATION)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Account {
    pub id: String,
    #[serde(deserialize_with = "str_or_empty")]
    pub name: String,
    #[serde(rename = "Type", deserialize_with = "str_or_empty")]
    pub kind: String,
    /// Balance when the account was added. For a credit card, money owed is negative.
    #[serde(with = "dec")]
    pub starting_balance: Decimal,
    #[serde(deserialize_with = "str_or_empty")]
    pub starting_date: String,
    /// Safety buffer: warn when the balance (or available credit) would drop below this.
    #[serde(with = "dec")]
    pub buffer: Decimal,
    #[serde(with = "dec")]
    pub credit_limit: Decimal,
    #[serde(deserialize_with = "str_or_empty")]
    pub data_source: String,
    pub closed: bool,
    pub import_unsigned: Option<String>,
    pub import_day_first: bool,
    pub import_left_out: Option<Vec<String>>,
    pub import_csv_columns: Option<String>,
    pub growing: bool,
    pub tree_stage: i32,
    pub tree_milestones: Option<String>,
    /// A card or loan's yearly interest rate, in percent (0: not known).
    #[serde(with = "dec")]
    pub interest_rate: Decimal,
    /// Or the interest charged each month, when it's about the same every month.
    #[serde(with = "dec")]
    pub interest_monthly: Decimal,
    pub interest_ask: bool,
}

impl Default for Account {
    fn default() -> Self {
        Account {
            id: new_id(),
            name: String::new(),
            kind: account_types::CHECKING.into(),
            starting_balance: Decimal::ZERO,
            starting_date: date_text(crate::schedule::today()),
            buffer: Decimal::ZERO,
            credit_limit: Decimal::ZERO,
            data_source: "manual".into(),
            closed: false,
            import_unsigned: None,
            import_day_first: false,
            import_left_out: None,
            import_csv_columns: None,
            growing: false,
            tree_stage: 0,
            tree_milestones: None,
            interest_rate: Decimal::ZERO,
            interest_monthly: Decimal::ZERO,
            interest_ask: false,
        }
    }
}

impl Account {
    /// Money owed: a credit card or a loan. Its balance is what's owed, stored as a negative amount.
    pub fn is_credit(&self) -> bool {
        self.kind == account_types::CREDIT_CARD || self.kind == account_types::LOAN
    }
    pub fn is_card(&self) -> bool {
        self.kind == account_types::CREDIT_CARD
    }
    pub fn is_loan(&self) -> bool {
        self.kind == account_types::LOAN
    }
    pub fn has_interest(&self) -> bool {
        self.is_credit() && (self.interest_rate > Decimal::ZERO || self.interest_monthly > Decimal::ZERO)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Txn {
    pub id: String,
    pub account_id: Option<String>,
    #[serde(deserialize_with = "str_or_empty")]
    pub date: String,
    #[serde(deserialize_with = "str_or_empty")]
    pub payee: String,
    /// Signed: positive is money into the account, negative is money out.
    #[serde(with = "dec")]
    pub amount: Decimal,
    #[serde(deserialize_with = "str_or_empty")]
    pub kind: String,
    #[serde(deserialize_with = "str_or_empty")]
    pub category: String,
    #[serde(deserialize_with = "str_or_empty")]
    pub memo: String,
    pub cleared: bool,
    pub cleared_on: Option<String>,
    /// For a transfer, the Id of the other side in the other account.
    pub link_id: Option<String>,
    pub entered_by: Option<String>,
    pub created_at: Option<String>,
    pub changed_at: Option<String>,
    /// The bill, income or repeating transfer this pays, and which occurrence (its scheduled date).
    pub recurring_id: Option<String>,
    pub occurrence_date: Option<String>,
    /// In an account that holds goals: the goal this money went into or came out of.
    pub goal_id: Option<String>,
    /// Set when this came from (or was matched to) a line in an imported statement.
    pub import_key: Option<String>,
    /// The picture you chose for it. Empty: chosen from the payee and category.
    pub icon: Option<String>,
    /// For an interest charge: the payment to a card or loan it was entered with.
    pub interest_of: Option<String>,
}

impl Default for Txn {
    fn default() -> Self {
        Txn {
            id: new_id(),
            account_id: None,
            date: date_text(crate::schedule::today()),
            payee: String::new(),
            amount: Decimal::ZERO,
            kind: txn_kinds::MONEY_OUT.into(),
            category: String::new(),
            memo: String::new(),
            cleared: false,
            cleared_on: None,
            link_id: None,
            entered_by: None,
            created_at: Some(stamp()),
            changed_at: Some(stamp()),
            recurring_id: None,
            occurrence_date: None,
            goal_id: None,
            import_key: None,
            icon: None,
            interest_of: None,
        }
    }
}

impl Txn {
    pub fn when(&self) -> NaiveDate {
        parse_date(&self.date)
    }
    pub fn is_transfer(&self) -> bool {
        self.kind == txn_kinds::TRANSFER
    }
    pub fn account(&self) -> &str {
        self.account_id.as_deref().unwrap_or("")
    }
    pub fn in_account(&self, id: &str) -> bool {
        self.account_id.as_deref() == Some(id)
    }
}

/// A bill, a paycheck or other income, or a repeating transfer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Recurring {
    pub id: String,
    #[serde(deserialize_with = "str_or_empty")]
    pub kind: String,
    #[serde(deserialize_with = "str_or_empty")]
    pub name: String,
    /// Always positive; the kind decides direction. For a changing bill this is the estimate.
    #[serde(with = "dec")]
    pub amount: Decimal,
    pub amount_varies: bool,
    /// Paid from (bill), paid into (income), from (transfer).
    pub account_id: Option<String>,
    /// Transfer only.
    pub to_account_id: Option<String>,
    #[serde(deserialize_with = "str_or_empty")]
    pub category: String,
    #[serde(deserialize_with = "str_or_empty")]
    pub frequency: String,
    /// Monthly, yearly, twice a month (first day).
    pub day_of_month: i32,
    /// Twice a month.
    pub second_day: i32,
    pub last_day_of_month: bool,
    pub custom_every: i32,
    /// days, weeks, months.
    #[serde(deserialize_with = "str_or_empty")]
    pub custom_unit: String,
    #[serde(deserialize_with = "str_or_empty")]
    pub weekend: String,
    pub remind_days: i32,
    pub autopay: bool,
    pub paused: bool,
    /// The scheduled date of the next occurrence that hasn't been paid, received or skipped.
    pub next_scheduled: Option<String>,
    /// This time only: a moved due date, and a different amount.
    pub next_date_override: Option<String>,
    #[serde(with = "dec_opt")]
    pub next_amount_override: Option<Decimal>,
    #[serde(deserialize_with = "str_or_empty")]
    pub memo: String,
    pub created_at: Option<String>,
    /// For a repeating transfer into savings: the goal it usually goes to.
    pub goal_id: Option<String>,
    pub icon: Option<String>,
    /// How many weekdays early it can show up, 0 to 3.
    pub early_days: i32,
}

impl Default for Recurring {
    fn default() -> Self {
        Recurring {
            id: new_id(),
            kind: rec_kinds::BILL.into(),
            name: String::new(),
            amount: Decimal::ZERO,
            amount_varies: false,
            account_id: None,
            to_account_id: None,
            category: String::new(),
            frequency: frequencies::MONTHLY.into(),
            day_of_month: 0,
            second_day: 15,
            last_day_of_month: false,
            custom_every: 1,
            custom_unit: "months".into(),
            weekend: weekend_rules::AS_IS.into(),
            remind_days: 3,
            autopay: false,
            paused: false,
            next_scheduled: None,
            next_date_override: None,
            next_amount_override: None,
            memo: String::new(),
            created_at: Some(stamp()),
            goal_id: None,
            icon: None,
            early_days: 0,
        }
    }
}

impl Recurring {
    pub fn is_bill(&self) -> bool {
        self.kind == rec_kinds::BILL
    }
    pub fn is_income(&self) -> bool {
        self.kind == rec_kinds::INCOME
    }
    pub fn is_transfer(&self) -> bool {
        self.kind == rec_kinds::TRANSFER
    }
    pub fn next_amount(&self) -> Decimal {
        self.next_amount_override.unwrap_or(self.amount)
    }
}

/// A category. A subcategory's name is "Parent: Child", and it shares its parent's basket.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Category {
    #[serde(deserialize_with = "str_or_empty")]
    pub name: String,
    pub hidden: bool,
    pub income: bool,
    /// Unspent money in this basket doesn't carry into next month (top-level categories only).
    pub resets_each_month: bool,
    /// Baskets style: its place when baskets are filled (1 first). 0: after the ones with a place, by name.
    pub fill_rank: i32,
}

impl Category {
    pub fn is_sub(&self) -> bool {
        self.name.contains(':')
    }
    pub fn parent(&self) -> &str {
        match self.name.find(':') {
            Some(i) => self.name[..i].trim(),
            None => &self.name,
        }
    }
}

/// How much is set aside (or the limit) for a basket, from this month on, until changed.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct BasketAmount {
    pub month: Option<String>,
    pub category: Option<String>,
    #[serde(with = "dec")]
    pub amount: Decimal,
}

/// Money put into a basket from money not in a basket, in the month it was put in.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct BasketFill {
    pub month: Option<String>,
    pub basket: Option<String>,
    #[serde(with = "dec")]
    pub amount: Decimal,
    /// The income it came from, when it was put in as that came in.
    pub txn_id: Option<String>,
}

/// Money moved from one basket to another, for one month only.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct BasketMove {
    pub month: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    #[serde(with = "dec")]
    pub amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Goal {
    pub id: String,
    #[serde(deserialize_with = "str_or_empty")]
    pub kind: String,
    #[serde(deserialize_with = "str_or_empty")]
    pub name: String,
    #[serde(with = "dec")]
    pub target: Decimal,
    pub account_id: Option<String>,
    /// The goal is the whole account, rather than sharing it with other goals.
    pub whole_account: bool,
    /// Paying down a debt: how much was owed when the goal started.
    #[serde(with = "dec")]
    pub start_owed: Decimal,
    pub target_date: Option<String>,
    pub recurring_id: Option<String>,
    pub reached: bool,
    pub created_at: Option<String>,
}

impl Default for Goal {
    fn default() -> Self {
        Goal {
            id: new_id(),
            kind: goal_kinds::SAVE.into(),
            name: String::new(),
            target: Decimal::ZERO,
            account_id: None,
            whole_account: false,
            start_owed: Decimal::ZERO,
            target_date: None,
            recurring_id: None,
            reached: false,
            created_at: Some(stamp()),
        }
    }
}

/// Money moved between goals in the same account, without a real transfer. None means "not in a goal".
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct GoalMove {
    #[serde(deserialize_with = "str_or_empty")]
    pub date: String,
    pub account_id: Option<String>,
    pub from_goal_id: Option<String>,
    pub to_goal_id: Option<String>,
    #[serde(with = "dec")]
    pub amount: Decimal,
}

impl Default for GoalMove {
    fn default() -> Self {
        GoalMove { date: date_text(crate::schedule::today()), account_id: None, from_goal_id: None, to_goal_id: None, amount: Decimal::ZERO }
    }
}

/// An imported statement line that matches more than one of your entries.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct ImportQuestion {
    pub id: String,
    pub account_id: Option<String>,
    pub date: Option<String>,
    pub payee: Option<String>,
    pub memo: Option<String>,
    #[serde(with = "dec")]
    pub amount: Decimal,
    pub import_key: Option<String>,
    pub pending: bool,
    #[serde(deserialize_with = "or_default")]
    pub candidate_ids: Vec<String>,
}

impl Default for ImportQuestion {
    fn default() -> Self {
        ImportQuestion {
            id: new_long_id(),
            account_id: None,
            date: None,
            payee: None,
            memo: None,
            amount: Decimal::ZERO,
            import_key: None,
            pending: false,
            candidate_ids: Vec::new(),
        }
    }
}
