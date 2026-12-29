//! The rows of Money Grove's lists: Home, an account's transactions, bills and income, baskets and goals.
//! Each list is worked out here as plain rows; the window only shows them, so it can update the words in
//! place when the rows are the same (focus stays put and the screen reader doesn't read the row again).

use std::{collections::HashMap, path::Path};

use rust_decimal::Decimal;

use crate::{
    baskets, goals, ledger, list_order,
    model::{budget_styles, Account, Budget},
    money, pictures, s, schedule,
    storage::AppSettings,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HomeKind {
    Info,
    Account,
    Attention,
    Bill,
    BillsNote,
    Basket,
    Leftovers,
    ImportQuestion,
    AddAccount,
    RunSetup,
    OpenRecent,
    NewBudget,
    OpenOther,
    Practice,
    LeavePractice,
}

/// What a row is: its kind and the id it's about (an account, a bill, a basket or a file path).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub kind: HomeKind,
    pub id: Option<String>,
}

impl Entry {
    pub fn key(&self) -> String {
        format!("{:?}|{}", self.kind, self.id.as_deref().unwrap_or(""))
    }
}

/// One row: the key that says whether it's the same row as before, its cells, and what it's for.
#[derive(Clone, Debug)]
pub struct Row<T> {
    pub key: String,
    pub cells: Vec<String>,
    pub tag: T,
}

pub struct HomeRows {
    pub groups: Vec<&'static str>,
    /// (group index, row)
    pub rows: Vec<(usize, Row<Entry>)>,
}

/// Home: the accounts and what needs attention, or (with no budget open) the ways to open one.
pub fn home(b: Option<&Budget>, app: &AppSettings) -> HomeRows {
    let mut groups = Vec::new();
    let mut rows = Vec::new();
    let mut add = |g: usize, text: String, kind: HomeKind, id: Option<String>| {
        let e = Entry { kind, id };
        rows.push((g, Row { key: format!("{g}|{}", e.key()), cells: vec![text], tag: e }));
    };
    let Some(b) = b else {
        groups.push(s::GROUP_START);
        for p in app.recent.iter().filter(|p| Path::new(p).exists()) {
            let path = Path::new(p);
            let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let folder = path.parent().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            add(0, s::open_recent_item(&name, &folder), HomeKind::OpenRecent, Some(p.clone()));
        }
        add(0, s::NEW_BUDGET_ITEM.into(), HomeKind::NewBudget, None);
        add(0, s::OPEN_OTHER_ITEM.into(), HomeKind::OpenOther, None);
        add(0, s::PRACTICE_ITEM.into(), HomeKind::Practice, None);
        return HomeRows { groups, rows };
    };
    groups.push(s::GROUP_ACCOUNTS);
    groups.push(s::GROUP_ATTENTION);
    if b.is_practice {
        add(0, s::PRACTICE_HOME_ITEM.into(), HomeKind::LeavePractice, None);
    }
    let open = b.open_accounts().count();
    if open == 0 {
        add(0, s::NO_ACCOUNTS_YET_ITEM.into(), HomeKind::Info, None);
        add(0, s::RUN_SETUP_ITEM.into(), HomeKind::RunSetup, None);
        add(0, s::ADD_ACCOUNT_ITEM.into(), HomeKind::AddAccount, None);
    } else {
        for a in list_order::sort_accounts(b, app.account_sort.as_deref().unwrap_or("mine"), app.account_sort_reversed) {
            add(0, account_row(b, a), HomeKind::Account, Some(a.id.clone()));
        }
        if open > 1 {
            add(0, s::all_accounts_row(&money::show(ledger::all_accounts_total(b)), ledger::has_cards(b), ledger::owed_kinds(b)), HomeKind::Info, None);
        }
        add(0, s::ADD_ACCOUNT_ITEM.into(), HomeKind::AddAccount, None);
    }
    let att = ledger::attention(b);
    if !att.iter().any(|x| !x.is_bills_note) {
        add(1, s::NOTHING_NEEDS_ATTENTION.into(), HomeKind::Info, None);
    }
    for x in att {
        if x.is_bills_note {
            add(1, x.text, HomeKind::BillsNote, None);
        } else if x.is_leftovers {
            add(1, x.text, HomeKind::Leftovers, Some("leftovers".into()));
        } else if let Some(q) = x.import_question_id {
            add(1, x.text, HomeKind::ImportQuestion, Some(q));
        } else if x.urgency == 1 && x.recurring_id.is_some() {
            add(1, x.text, HomeKind::Bill, x.recurring_id);
        } else if let Some(basket) = x.basket {
            add(1, x.text, HomeKind::Basket, Some(basket));
        } else {
            add(1, x.text, HomeKind::Attention, x.account_id);
        }
    }
    HomeRows { groups, rows }
}

/// An account's row on Home, with what its picture shows when pictures are spoken.
pub fn account_row(b: &Budget, a: &Account) -> String {
    let mut row = s::account_row(a, ledger::total(b, a), ledger::cleared(b, a), Some(ledger::projected(b, a)), ledger::last_later(b, a));
    if pictures::spoken() {
        if let Some(t) = pictures::describe_tree(b, a) {
            row += &format!(", {t}");
        } else if let Some(p) = pictures::describe_pond(b, a) {
            row += &format!(", {p}");
        } else if a.is_credit() {
            row += &format!(", {}", s::card_row_words(pictures::owed(b, a), a.is_loan(), ledger::is_paid_off(b, a)));
        }
    }
    row
}

/// The column headings for an account's transactions, in the chosen order.
pub fn register_headings(app: &AppSettings) -> Vec<(String, String)> {
    list_order::chosen_columns(app).into_iter().map(|c| (s::register_column_name(&c), c)).collect()
}

/// An account's transactions, in the chosen order, with the chosen columns. The tag is the transaction's id
/// (none for the "no transactions yet" row).
pub fn register(b: &Budget, a: &Account, app: &AppSettings) -> Vec<Row<Option<String>>> {
    let columns = list_order::chosen_columns(app);
    let ordered = ledger::in_order(b, a);
    let mut running = a.starting_balance;
    let mut after: HashMap<&str, Decimal> = HashMap::new();
    for t in &ordered {
        running += t.amount;
        after.insert(t.id.as_str(), running);
    }
    let mut rows = Vec::new();
    for t in list_order::sort_txns(&ordered, app.txn_sort.as_deref().unwrap_or("date"), app.txn_sort_reversed) {
        let bal = after[t.id.as_str()];
        let cells = columns
            .iter()
            .map(|c| match c.as_str() {
                list_order::register_columns::PAYEE => if t.payee.is_empty() { s::NO_PAYEE.to_owned() } else { t.payee.clone() },
                list_order::register_columns::AMOUNT => money::show(t.amount),
                list_order::register_columns::TYPE => match pictures::spoken().then(|| pictures::repeating(b, t)).flatten() {
                    Some(r) => format!("{}, {}", s::txn_type_name(t), s::repeats_short(r)),
                    None => s::txn_type_name(t).to_owned(),
                },
                list_order::register_columns::DATE => money::show_date(t.when()),
                list_order::register_columns::STATUS => {
                    (if t.cleared { s::STATUS_CLEARED } else if !ledger::has_happened(t) { s::STATUS_LATER } else { s::STATUS_NOT_CLEARED }).to_owned()
                }
                list_order::register_columns::CATEGORY => t.category.clone(),
                list_order::register_columns::MEMO => t.memo.clone(),
                list_order::register_columns::BALANCE => money::balance(Some(a), bal, false),
                list_order::register_columns::ENTERED_BY => t.entered_by.clone().unwrap_or_default(),
                _ => String::new(),
            })
            .collect();
        rows.push(Row { key: t.id.clone(), cells, tag: Some(t.id.clone()) });
    }
    if rows.is_empty() {
        rows.push(Row { key: String::new(), cells: s::pad(vec![s::NO_TRANSACTIONS_YET.into()], columns.len()), tag: None });
    }
    rows
}

/// Bills and income, soonest first. The tag is the bill's id.
pub fn bills(b: &Budget) -> Vec<Row<Option<String>>> {
    let mut rows = Vec::new();
    for r in schedule::in_order(b) {
        let acc = b.find_account(r.account_id.as_deref()).map(|a| a.name.clone()).unwrap_or_default();
        let acc = if r.is_transfer() {
            format!("{acc} to {}", b.find_account(r.to_account_id.as_deref()).map(|a| a.name.as_str()).unwrap_or(""))
        } else {
            acc
        };
        rows.push(Row {
            key: r.id.clone(),
            cells: vec![
                r.name.clone(),
                format!("{}{}", if r.is_income() { "+" } else { "-" }, s::rec_amount(r)),
                if r.paused { String::new() } else { s::when(schedule::due(r)) },
                s::due_state_name(r).to_owned(),
                acc,
                s::repeats_text(r),
                s::last_payment_text(schedule::last_payment(b, r)),
            ],
            tag: Some(r.id.clone()),
        });
    }
    if rows.is_empty() {
        rows.push(Row { key: String::new(), cells: s::pad(vec![s::NO_BILLS_YET.into()], s::BILLS_COLUMNS.len()), tag: None });
    }
    rows
}

pub const NOT_IN_A_BASKET_KEY: &str = "|not in a basket";

/// The baskets for a month: the "not in a basket yet" line first (this month, baskets style), then each
/// basket. The tag is the basket's name (none for the other lines).
pub fn baskets_rows(b: &Budget, month: &str) -> (Vec<&'static str>, Vec<Row<Option<String>>>) {
    let style = baskets::style(b);
    let headings = s::basket_columns(&style);
    let mut rows = Vec::new();
    if style == budget_styles::BASKETS && month == baskets::this_month() {
        rows.push(Row {
            key: NOT_IN_A_BASKET_KEY.into(),
            cells: s::not_in_basket_row(baskets::not_in_a_basket(b, month), headings.len(), baskets::ripening_total(b, month)),
            tag: None,
        });
    }
    let list = if style == budget_styles::BASKETS { baskets::in_fill_order(b) } else { baskets::all(b) };
    for c in list {
        rows.push(Row { key: c.name.clone(), cells: s::basket_row_texts(b, &c.name, month, &style), tag: Some(c.name.clone()) });
    }
    if baskets::all(b).is_empty() {
        rows.push(Row { key: "|none".into(), cells: s::pad(vec![s::NO_BASKETS_YET.into()], headings.len()), tag: None });
    }
    (headings, rows)
}

/// What a row on the Goals screen is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GoalTag {
    Goal(String),
    NotInAGoal(String),
    None,
}

pub fn goals_rows(b: &Budget) -> Vec<Row<GoalTag>> {
    let mut rows = Vec::new();
    let mut list: Vec<_> = b.goals.iter().collect();
    list.sort_by(|x, y| crate::serde_util::cmp_ci(&x.name, &y.name));
    for g in list {
        rows.push(Row { key: g.id.clone(), cells: s::goal_row_texts(b, g), tag: GoalTag::Goal(g.id.clone()) });
    }
    for a in b.open_accounts().filter(|a| !goals::shared_in(b, &a.id).is_empty()) {
        rows.push(Row {
            key: format!("|{}", a.id),
            cells: s::not_in_goal_row(a, goals::not_in_a_goal(b, a), s::GOAL_COLUMNS.len()),
            tag: GoalTag::NotInAGoal(a.id.clone()),
        });
    }
    if rows.is_empty() {
        rows.push(Row { key: "|none".into(), cells: s::pad(vec![s::NO_GOALS_YET.into()], s::GOAL_COLUMNS.len()), tag: GoalTag::None });
    }
    rows
}
