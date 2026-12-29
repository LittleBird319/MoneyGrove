//! Trees for growing accounts, ponds for everyday money, and the words for the pictures sighted users see.
//! (The drawings themselves come in a later stage; the stages and words are here now.)

use std::cell::Cell;

use rust_decimal::{prelude::ToPrimitive, Decimal};

use crate::{
    baskets, goals, ledger,
    icon_art,
    model::{account_types, budget_styles, goal_kinds, txn_kinds, Account, Budget, Goal, Recurring, Txn},
    s, schedule,
};

thread_local! {
    static SPOKEN: Cell<bool> = const { Cell::new(true) };
}

/// Pictures are on and spoken: rows say what their pictures show.
pub fn spoken() -> bool {
    SPOKEN.with(Cell::get)
}

pub fn set_spoken(on: bool) {
    SPOKEN.with(|s| s.set(on));
}

pub const SEED: i32 = 0;
pub const SPROUT: i32 = 1;
pub const SMALL_TREE: i32 = 2;
pub const FULL_TREE: i32 = 3;

pub fn is_everyday(a: &Account) -> bool {
    a.kind == account_types::CHECKING || a.kind == account_types::CASH
}

fn growing_goals<'a>(b: &'a Budget, a: &Account) -> Vec<&'a Goal> {
    b.goals.iter().filter(|g| g.account_id.as_deref() == Some(a.id.as_str()) && g.kind != goal_kinds::BILL && g.target > Decimal::ZERO).collect()
}

/// Savings, a growing account, or one with a goal (paying down a card counts) gets a tree.
pub fn is_tree(b: &Budget, a: &Account) -> bool {
    !a.closed && (a.kind == account_types::SAVINGS || a.growing || !growing_goals(b, a).is_empty())
}

/// Everyday accounts that aren't trees are ponds.
pub fn is_pond(b: &Budget, a: &Account) -> bool {
    !a.closed && is_everyday(a) && !is_tree(b, a)
}

/// How far along, and out of how much: by the account's goals when it has any, otherwise by its milestones.
pub fn progress(b: &Budget, a: &Account) -> (Decimal, Decimal) {
    let gl = growing_goals(b, a);
    if !gl.is_empty() {
        let of = gl.iter().map(|g| g.target).sum();
        return (gl.iter().map(|g| goals::saved(b, g).max(Decimal::ZERO)).sum(), of);
    }
    let m = milestones(b, a);
    (ledger::total(b, a), a.starting_balance + m[2])
}

fn nice(v: Decimal) -> Decimal {
    (v / Decimal::from(10)).round_dp_with_strategy(0, rust_decimal::RoundingStrategy::MidpointNearestEven) * Decimal::from(10)
}

fn nice10(v: Decimal) -> Decimal {
    nice(v).max(Decimal::from(10))
}

/// The amounts above the starting balance at which the tree becomes a sprout, a small tree and a full tree.
pub fn milestones(b: &Budget, a: &Account) -> [Decimal; 3] {
    if let Some(p) = parse_milestones(a.tree_milestones.as_deref()) {
        return p;
    }
    let start = a.starting_balance.max(Decimal::ZERO);
    if b.settings.tree_growth.as_deref() == Some("growth") && start >= Decimal::from(100) {
        return [nice10(start * Decimal::new(10, 2)), nice10(start * Decimal::new(50, 2)), nice10(start)];
    }
    suggested(start)
}

pub fn suggested(start: Decimal) -> [Decimal; 3] {
    if start >= Decimal::from(2000) {
        return [nice10(start * Decimal::new(5, 2)), nice10(start * Decimal::new(20, 2)), nice10(start * Decimal::new(50, 2))];
    }
    [Decimal::from(100), Decimal::from(500), Decimal::from(1500)]
}

pub fn parse_milestones(s: Option<&str>) -> Option<[Decimal; 3]> {
    let s = s?.trim();
    if s.is_empty() {
        return None;
    }
    let parts: Vec<&str> = s.split(';').collect();
    if parts.len() != 3 {
        return None;
    }
    let mut v = [Decimal::ZERO; 3];
    for i in 0..3 {
        v[i] = parts[i].trim().replace(',', "").parse::<Decimal>().ok().filter(|x| *x > Decimal::ZERO)?;
    }
    (v[0] < v[1] && v[1] < v[2]).then_some(v)
}

pub fn format_milestones(m: &[Decimal; 3]) -> String {
    m.iter().map(|x| x.round_dp(2).normalize().to_string()).collect::<Vec<_>>().join(";")
}

/// The stage the money says, before the never-go-back rule.
pub fn stage_now(b: &Budget, a: &Account) -> i32 {
    if !growing_goals(b, a).is_empty() {
        let (saved, of) = progress(b, a);
        let pct = if of <= Decimal::ZERO { Decimal::ZERO } else { saved * Decimal::from(100) / of };
        return if pct >= Decimal::from(100) {
            FULL_TREE
        } else if pct >= Decimal::from(60) {
            SMALL_TREE
        } else if pct >= Decimal::from(25) {
            SPROUT
        } else {
            SEED
        };
    }
    let m = milestones(b, a);
    let grown = ledger::total(b, a) - a.starting_balance;
    if grown >= m[2] {
        FULL_TREE
    } else if grown >= m[1] {
        SMALL_TREE
    } else if grown >= m[0] {
        SPROUT
    } else {
        SEED
    }
}

pub fn stage(b: &Budget, a: &Account) -> i32 {
    a.tree_stage.max(stage_now(b, a))
}

/// Raises each tree to the stage it has reached. Returns the ids of the accounts that grew a stage.
pub fn update_trees(b: &mut Budget) -> Vec<String> {
    let mut grew = Vec::new();
    let raise: Vec<(String, i32)> = b.accounts.iter().filter(|a| is_tree(b, a)).map(|a| (a.id.clone(), stage_now(b, a))).collect();
    for (id, now) in raise {
        let a = b.find_account_mut(&id).expect("there");
        if now > a.tree_stage {
            a.tree_stage = now;
            grew.push(id);
        }
    }
    grew
}

/// Fruit on the tree: money that came in this month, less what went out, one fruit each, up to six.
pub fn fruit(b: &Budget, a: &Account) -> i32 {
    let month = baskets::this_month();
    let ts: Vec<_> = b.transactions.iter().filter(|t| t.in_account(&a.id) && t.date.starts_with(&month)).collect();
    let n = ts.iter().filter(|t| t.amount > Decimal::ZERO).count() as i32 - ts.iter().filter(|t| t.amount < Decimal::ZERO).count() as i32;
    n.clamp(0, 6)
}

/// How full a pond is drawn: the balance against the highest it's been in the last eight weeks (0 to 1).
pub fn pond_fullness(b: &Budget, a: &Account) -> f64 {
    let now = ledger::total(b, a);
    let today = schedule::today();
    let high = (0..9).map(|w| ledger::balance_on(b, a, crate::dates::add_days(today, -7 * w))).max().unwrap_or(Decimal::ZERO);
    let high = Decimal::ONE.max(now.max(high));
    (now / high).to_f64().unwrap_or(0.0).clamp(0.0, 1.0)
}

/// What a pond looks like, in words, such as "a pond, mostly full".
pub fn describe_pond(b: &Budget, a: &Account) -> Option<String> {
    is_pond(b, a).then(|| s::pond_description(pond_fullness(b, a)))
}

/// What the screen reader says about the tree, such as "sprout, $340.00 of $1,000.00".
pub fn describe_tree(b: &Budget, a: &Account) -> Option<String> {
    if !is_tree(b, a) {
        return None;
    }
    let (saved, of) = progress(b, a);
    let has_goals = !growing_goals(b, a).is_empty();
    Some(s::tree_description(s::tree_stage_name(stage(b, a)), has_goals.then_some(saved), of))
}

/// A goal's stage, like a tree's: seed, sprout at 25 percent, small tree at 60, full tree when reached.
pub fn goal_stage(b: &Budget, g: &Goal) -> i32 {
    if goals::is_reached(b, g) {
        return FULL_TREE;
    }
    let pct = goals::percent(b, g);
    if pct >= 60 {
        SMALL_TREE
    } else if pct >= 25 {
        SPROUT
    } else {
        SEED
    }
}

/// How much a card or loan owes, as a positive amount.
pub fn owed(b: &Budget, a: &Account) -> Decimal {
    (-ledger::total(b, a)).max(Decimal::ZERO)
}

/// A bill's picture: the one you chose, or a guess from its name and category.
pub fn for_bill(r: &Recurring) -> String {
    if let Some(i) = r.icon.as_deref().filter(|i| !i.is_empty()) {
        return i.to_owned();
    }
    if r.is_transfer() {
        return icon_art::TRANSFER.into();
    }
    guess(&r.name, &r.category).unwrap_or(if r.is_income() { icon_art::PAYCHECK } else { icon_art::OTHER }).to_owned()
}

/// The picture that fits a name and category, if any: the name's words first, then the category's.
pub fn guess(name: &str, category: &str) -> Option<&'static str> {
    icon_art::find(name).or_else(|| icon_art::find(&category.replace(':', " ")))
}

/// A transaction's picture: the one you chose, a guess from its payee and category, or just in or out.
pub fn for_txn(t: &Txn) -> String {
    if let Some(i) = t.icon.as_deref().filter(|i| !i.is_empty()) {
        return i.to_owned();
    }
    if t.is_transfer() {
        return icon_art::TRANSFER.into();
    }
    if t.kind == txn_kinds::REFUND {
        return icon_art::REFUND.into();
    }
    guess(&t.payee, &t.category).unwrap_or(if t.amount >= Decimal::ZERO { icon_art::IN } else { icon_art::OUT }).to_owned()
}

/// A bill's picture with its sign: a bell when it's due or waiting to be paid, pause bars when paused.
pub fn for_bill_row(r: &Recurring) -> (String, Option<&'static str>) {
    use schedule::DueState::*;
    let sign = match schedule::state(r) {
        Paused => Some(icon_art::PAUSE),
        DueSoon | DueToday | NotYetPaid | CanComeNow => Some(icon_art::BELL),
        Upcoming => None,
    };
    (for_bill(r), sign)
}

/// A basket's picture: one that fits its name (a cart for groceries), or a woven basket.
pub fn for_basket(name: &str) -> &'static str {
    icon_art::find(name).unwrap_or(icon_art::BASKET)
}

/// How full a basket is, 0 to 3, for its picture: what's left against its usual amount (or limit). None: no
/// plan to measure against.
pub fn basket_fullness(b: &Budget, basket: &str, month: &str) -> Option<i32> {
    let style = baskets::style(b);
    if style != budget_styles::BASKETS && style != budget_styles::LIMITS {
        return None;
    }
    let of = baskets::set_aside(b, basket, month);
    let left = baskets::left(b, basket, month);
    if of <= Decimal::ZERO {
        return (left > Decimal::ZERO).then_some(3);
    }
    Some(if left <= Decimal::ZERO {
        0
    } else if left >= of {
        3
    } else if left * Decimal::from(2) >= of {
        2
    } else {
        1
    })
}

/// A basket's picture and its fullness picture.
pub fn for_basket_row(b: &Budget, basket: &str, month: &str) -> (String, Option<String>) {
    (for_basket(basket).to_owned(), basket_fullness(b, basket, month).map(|f| format!("basket{f}")))
}

/// A basket's picture in words: "a grocery cart, basket more than half full".
pub fn basket_picture_words(b: &Budget, basket: &str, month: &str) -> String {
    let pic = icon_art::describe(for_basket(basket));
    match basket_fullness(b, basket, month) {
        None => pic.to_owned(),
        Some(f) => format!(
            "{pic}, {}",
            match f {
                3 => "basket full",
                2 => "basket more than half full",
                1 => "a little fruit left",
                _ => "basket empty",
            }
        ),
    }
}

/// A goal's picture: an umbrella for an emergency fund, the stairs for debt (a sprout once paid off), the bill's
/// own picture for a bill, or one that fits its name.
pub fn for_goal(b: &Budget, g: &Goal) -> String {
    match g.kind.as_str() {
        goal_kinds::EMERGENCY => icon_art::UMBRELLA.into(),
        goal_kinds::DEBT => (if goals::is_reached(b, g) { icon_art::SPROUT } else { icon_art::DEBT }).into(),
        goal_kinds::BILL => match b.find_recurring(g.recurring_id.as_deref().filter(|i| !i.is_empty())) {
            Some(r) => for_bill(r),
            None => icon_art::find(&g.name).unwrap_or(icon_art::OTHER).into(),
        },
        _ => icon_art::find(&g.name).unwrap_or(icon_art::PIGGY).into(),
    }
}

pub fn stage_picture(stage: i32) -> &'static str {
    match stage {
        FULL_TREE => icon_art::FULL_TREE,
        SMALL_TREE => icon_art::TREE,
        SPROUT => icon_art::SPROUT,
        _ => icon_art::SEED,
    }
}

/// A small picture for an account: a pond for everyday money, a tree for what grows, a card for a credit card.
pub fn for_account(b: &Budget, a: &Account) -> &'static str {
    if a.is_loan() {
        icon_art::LOAN
    } else if a.is_credit() {
        icon_art::CREDIT
    } else if is_tree(b, a) {
        icon_art::TREE
    } else if a.kind == account_types::CASH {
        icon_art::COINS
    } else {
        icon_art::POND
    }
}

/// The bill, income or repeating transfer a transaction came from, if it still exists.
pub fn repeating<'a>(b: &'a Budget, t: &Txn) -> Option<&'a Recurring> {
    b.find_recurring(t.recurring_id.as_deref().filter(|i| !i.is_empty()))
}

/// What a picture is called, for the picture chooser and the transaction's details.
pub fn describe_icon(icon: &str) -> String {
    icon_art::describe(icon).to_owned()
}
