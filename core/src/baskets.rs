//! Categories and baskets. A basket is a category's money for the month. In the baskets style money is set
//! aside ahead of time and spending takes it out; with spending limits the amount is a limit; tracking only
//! shows what was spent. A subcategory (Groceries: Milk) is part of its parent's basket.

use std::cell::RefCell;

use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::{
    dates::{add_days, add_months, month_text, parse_month},
    ledger,
    model::{account_types, budget_styles, txn_kinds, BasketAmount, BasketFill, Budget, Category, Txn},
    s, schedule,
    serde_util::{cmp_ci, eq_ci},
};

const ZERO: Decimal = Decimal::ZERO;

pub fn names_equal(x: &str, y: &str) -> bool {
    eq_ci(x, y)
}

fn eq_opt(x: Option<&str>, y: &str) -> bool {
    x.is_some_and(|x| eq_ci(x, y))
}

pub fn month_key(d: NaiveDate) -> String {
    month_text(d)
}

pub fn month_start(key: &str) -> NaiveDate {
    parse_month(key).unwrap_or_else(|| crate::dates::first_of_month(schedule::today()))
}

pub fn this_month() -> String {
    month_key(schedule::today())
}

pub fn shift(key: &str, months: i32) -> String {
    month_key(add_months(month_start(key), months))
}

pub fn top_level(category: &str) -> String {
    if category.trim().is_empty() {
        return String::new();
    }
    match category.find(':') {
        Some(i) => category[..i].trim().to_owned(),
        None => category.trim().to_owned(),
    }
}

fn clean(name: &str) -> String {
    let name = name.trim();
    match name.find(':') {
        None => name.to_owned(),
        Some(i) => {
            let (parent, child) = (name[..i].trim(), name[i + 1..].trim());
            if child.is_empty() { parent.to_owned() } else { format!("{parent}: {child}") }
        }
    }
}

pub fn find<'a>(b: &'a Budget, name: &str) -> Option<&'a Category> {
    let name = clean(name);
    b.categories.iter().find(|c| eq_ci(&c.name, &name))
}

fn find_index(b: &Budget, name: &str) -> Option<usize> {
    let name = clean(name);
    b.categories.iter().position(|c| eq_ci(&c.name, &name))
}

/// Makes sure a category (and its parent) is in the list. Returns its name as stored.
pub fn ensure(b: &mut Budget, name: &str) -> String {
    let mut name = clean(name);
    if name.is_empty() {
        return String::new();
    }
    if let Some(i) = find_index(b, &name) {
        b.categories[i].hidden = false;
        return b.categories[i].name.clone();
    }
    let parent = top_level(&name);
    if name.contains(':') {
        match find_index(b, &parent) {
            None => b.categories.push(Category { name: parent.clone(), ..Category::default() }),
            Some(p) => {
                b.categories[p].hidden = false;
                let rest = name[name.find(':').expect("has one")..].to_owned();
                name = format!("{}{rest}", b.categories[p].name);
            }
        }
    }
    let income = find(b, &parent).is_some_and(|p| p.income);
    b.categories.push(Category { name: name.clone(), income, ..Category::default() });
    name
}

/// The starter set, plus any categories already in use, for a budget that has none yet.
pub fn start_categories(b: &mut Budget) {
    for c in s::STARTER_CATEGORIES {
        if find(b, c).is_none() {
            b.categories.push(Category { name: (*c).to_owned(), income: *c == s::INCOME_CATEGORY, ..Category::default() });
        }
    }
    let used: Vec<String> = b.transactions.iter().map(|t| t.category.clone()).chain(b.recurring.iter().map(|r| r.category.clone())).collect();
    for u in used {
        if !u.trim().is_empty() {
            ensure(b, &u);
        }
    }
}

pub fn visible_names(b: &Budget) -> Vec<String> {
    let mut v: Vec<String> = b.categories.iter().filter(|c| !c.hidden).map(|c| c.name.clone()).collect();
    v.sort_by(|a, b| cmp_ci(a, b));
    v
}

/// The baskets: visible top-level categories that aren't for income.
pub fn all(b: &Budget) -> Vec<&Category> {
    let mut v: Vec<&Category> = b.categories.iter().filter(|c| !c.is_sub() && !c.hidden && !c.income).collect();
    v.sort_by(|a, b| cmp_ci(&a.name, &b.name));
    v
}

fn all_names(b: &Budget) -> Vec<String> {
    all(b).into_iter().map(|c| c.name.clone()).collect()
}

fn in_month(t: &Txn, month: &str) -> bool {
    t.date.starts_with(month)
}

fn is_income_in(t: &Txn) -> bool {
    t.amount > ZERO && t.kind == txn_kinds::MONEY_IN
}

/// Spending in this basket during the month (refunds back into it count against spending; income given
/// this category doesn't).
pub fn spent(b: &Budget, basket: &str, month: &str) -> Decimal {
    b.transactions
        .iter()
        .filter(|t| !t.is_transfer() && !is_income_in(t) && in_month(t, month) && eq_ci(&top_level(&t.category), basket))
        .map(|t| -t.amount)
        .sum()
}

/// Income given this basket's category during the month: it goes into the basket.
pub fn came_in(b: &Budget, basket: &str, month: &str) -> Decimal {
    b.transactions
        .iter()
        .filter(|t| !t.is_transfer() && is_income_in(t) && in_month(t, month) && eq_ci(&top_level(&t.category), basket))
        .map(|t| t.amount)
        .sum()
}

/// Income set up under Bills and income with this basket's category, expected in the month but not
/// received yet. Counts for this month and later only; one that's overdue still counts in this month.
pub fn expected(b: &Budget, basket: &str, month: &str) -> Decimal {
    let this = this_month();
    if month < this.as_str() {
        return ZERO;
    }
    let start = month_start(month);
    let end = add_months(start, 1);
    let this_one = month == this;
    let mut total = ZERO;
    for r in &b.recurring {
        if !r.is_income() || r.paused || !eq_ci(&top_level(&r.category), basket) || r.next_scheduled.as_deref().unwrap_or("").is_empty() {
            continue;
        }
        let mut sched = schedule::scheduled(r);
        let mut due = schedule::due(r);
        let mut amount = r.next_amount();
        let mut guard = 0;
        while guard < 400 && due < end {
            if due >= start || this_one {
                total += amount;
            }
            sched = schedule::next_after(r, sched);
            due = schedule::adjust_weekend(sched, &r.weekend);
            amount = r.amount;
            guard += 1;
        }
    }
    total
}

// ----- baskets that fill when money is put in -----

/// For a budget from before baskets filled only when money is put in: from this month on they do.
pub fn start_fills(b: &mut Budget) {
    let month = this_month();
    if style(b) == budget_styles::BASKETS {
        let names = all_names(b);
        for c in names {
            let set = set_aside(b, &c, &month);
            if set != ZERO {
                b.basket_fills.push(BasketFill { month: Some(month.clone()), basket: Some(c), amount: set, txn_id: None });
            }
        }
    }
    b.settings.fills_from = Some(month);
}

/// Does a basket fill only when money is put in, in this month?
pub fn fills_by_hand(b: &Budget, month: &str) -> bool {
    style(b) == budget_styles::BASKETS && month >= b.settings.fills_from.as_deref().unwrap_or("")
}

/// Money put into this basket during the month.
pub fn filled_in(b: &Budget, basket: &str, month: &str) -> Decimal {
    b.basket_fills.iter().filter(|f| f.month.as_deref() == Some(month) && eq_opt(f.basket.as_deref(), basket)).map(|f| f.amount).sum()
}

/// Everything that went into the basket for the month.
pub fn put_in(b: &Budget, basket: &str, month: &str) -> Decimal {
    filled_in(b, basket, month) + goes_in_by_itself(b, basket, month)
}

fn goes_in_by_itself(b: &Budget, basket: &str, month: &str) -> Decimal {
    if fills_by_hand(b, month) { ZERO } else { set_aside(b, basket, month) }
}

/// Income expected but not here yet, when it counts toward the basket.
pub fn expected_counted(b: &Budget, basket: &str, month: &str) -> Decimal {
    if fills_by_hand(b, month) { ZERO } else { expected(b, basket, month) }
}

/// How far the basket is short: spent more than it holds.
pub fn shortfall(b: &Budget, basket: &str, month: &str) -> Decimal {
    let mut pending = if fills_by_hand(b, month) { expected(b, basket, month) } else { ZERO };
    if is_ripening(b, month) && !b.settings.short_when_unripe {
        pending += promised(b, basket, month);
    }
    (-(left(b, basket, month) + pending)).max(ZERO)
}

/// How far spending has gone past what's in the basket now (expected income for it counts as there).
pub fn past_whats_in(b: &Budget, basket: &str, month: &str) -> Decimal {
    let pending = if fills_by_hand(b, month) { expected(b, basket, month) } else { ZERO };
    (-(left(b, basket, month) + pending)).max(ZERO)
}

// ----- ripening -----

/// Is this month's money ripening?
pub fn is_ripening(b: &Budget, month: &str) -> bool {
    fills_by_hand(b, month) && !b.settings.fill_right_away && month >= this_month().as_str()
}

/// The money promised to the basket for the month that hasn't reached it yet.
pub fn promised(b: &Budget, basket: &str, month: &str) -> Decimal {
    if !is_ripening(b, month) {
        return ZERO;
    }
    if find(b, basket).is_some_and(|c| c.income) {
        return ZERO;
    }
    let reached = carried(b, basket, month)
        + filled_in(b, basket, month)
        + came_in(b, basket, month)
        + moved_in(b, basket, month).max(ZERO)
        + expected(b, basket, month);
    (usual(b, basket, month) - reached).max(ZERO)
}

/// Ripening money as said on the Baskets screen.
pub fn ripening(b: &Budget, basket: &str, month: &str) -> Decimal {
    let p = promised(b, basket, month);
    if p <= ZERO || b.settings.short_when_unripe {
        return p;
    }
    (p - past_whats_in(b, basket, month)).max(ZERO)
}

pub fn ripening_total(b: &Budget, month: &str) -> Decimal {
    all(b).iter().map(|c| ripening(b, &c.name, month)).sum()
}

/// Money that's really there to put in baskets: everyday money not in a basket, less the safety buffers of
/// checking and cash accounts. Never below zero.
pub fn ready_to_fill(b: &Budget, month: &str) -> Decimal {
    let buffers: Decimal = b
        .open_accounts()
        .filter(|a| a.kind == account_types::CHECKING || a.kind == account_types::CASH)
        .map(|a| a.buffer.max(ZERO))
        .sum();
    (not_in_a_basket(b, month) - buffers).max(ZERO)
}

pub fn usual(b: &Budget, basket: &str, month: &str) -> Decimal {
    set_aside(b, basket, month)
}

/// How much it takes to bring the basket back up to its usual amount this month.
pub fn needs(b: &Budget, basket: &str, month: &str) -> Decimal {
    (usual(b, basket, month) - left(b, basket, month)).max(ZERO)
}

/// Baskets in the order they're filled: the ones given a place first, then the rest by name.
pub fn in_fill_order(b: &Budget) -> Vec<&Category> {
    let mut v = all(b);
    v.sort_by(|x, y| {
        (if x.fill_rank > 0 { 0 } else { 1 })
            .cmp(&(if y.fill_rank > 0 { 0 } else { 1 }))
            .then(x.fill_rank.cmp(&y.fill_rank))
            .then_with(|| cmp_ci(&x.name, &y.name))
    });
    v
}

/// Moves a basket one place up (-1) or down (+1) in the fill order.
pub fn move_in_fill_order(b: &mut Budget, basket: &str, direction: i32) -> bool {
    let mut order: Vec<String> = in_fill_order(b).into_iter().map(|c| c.name.clone()).collect();
    let Some(i) = order.iter().position(|c| eq_ci(c, basket)) else { return false };
    let j = i as i32 + direction;
    if j < 0 || j as usize >= order.len() {
        return false;
    }
    order.swap(i, j as usize);
    for (k, name) in order.iter().enumerate() {
        if let Some(c) = b.categories.iter_mut().find(|c| &c.name == name && !c.is_sub() && !c.hidden && !c.income) {
            c.fill_rank = k as i32 + 1;
        }
    }
    true
}

/// How money would fill the baskets back up, in fill order, until it runs out.
pub fn fill_plan(b: &Budget, available: Decimal, month: &str) -> Vec<(String, Decimal)> {
    let mut plan = Vec::new();
    let mut left_over = available.max(ZERO);
    let rip = is_ripening(b, month);
    for c in in_fill_order(b) {
        let need = if rip { promised(b, &c.name, month) } else { needs(b, &c.name, month) };
        if need <= ZERO {
            continue;
        }
        let give = need.min(left_over);
        plan.push((c.name.clone(), give));
        left_over -= give;
    }
    plan
}

/// Puts money into baskets (amounts of zero are skipped).
pub fn fill(b: &mut Budget, amounts: &[(String, Decimal)], month: &str, txn_id: Option<&str>) {
    for (basket, amount) in amounts {
        if *amount > ZERO {
            b.basket_fills.push(BasketFill { month: Some(month.to_owned()), basket: Some(basket.clone()), amount: *amount, txn_id: txn_id.map(str::to_owned) });
        }
    }
}

/// Income that should ask where it goes.
pub fn asks_where_it_goes(b: &Budget, t: &Txn) -> bool {
    if t.amount <= ZERO || t.kind != txn_kinds::MONEY_IN {
        return false;
    }
    if !ledger::has_happened(t) {
        return false;
    }
    let Some(a) = b.find_account(t.account_id.as_deref()) else { return false };
    if a.closed || (a.kind != account_types::CHECKING && a.kind != account_types::CASH) {
        return false;
    }
    let today = schedule::today();
    if (today - t.when()).num_days() > 31 || t.when() > add_days(today, 31) {
        return false;
    }
    if b.basket_fills.iter().any(|f| f.txn_id.as_deref() == Some(t.id.as_str())) {
        return false;
    }
    let top = top_level(&t.category);
    top.is_empty() || !all(b).iter().any(|c| eq_ci(&c.name, &top))
}

/// The amount set aside (or the limit) for this month: the most recent amount set on or before it.
pub fn set_aside(b: &Budget, basket: &str, month: &str) -> Decimal {
    let mut best: Option<&BasketAmount> = None;
    for x in &b.basket_amounts {
        let m = x.month.as_deref().unwrap_or("");
        if eq_opt(x.category.as_deref(), basket) && m <= month && best.is_none_or(|bst| m > bst.month.as_deref().unwrap_or("")) {
            best = Some(x);
        }
    }
    best.map_or(ZERO, |a| a.amount)
}

pub fn moved_in(b: &Budget, basket: &str, month: &str) -> Decimal {
    let to: Decimal = b.basket_moves.iter().filter(|m| m.month.as_deref() == Some(month) && eq_opt(m.to.as_deref(), basket)).map(|m| m.amount).sum();
    let from: Decimal = b.basket_moves.iter().filter(|m| m.month.as_deref() == Some(month) && eq_opt(m.from.as_deref(), basket)).map(|m| m.amount).sum();
    to - from
}

fn first_month(b: &Budget, basket: &str) -> Option<String> {
    let mut months: Vec<String> = Vec::new();
    months.extend(b.basket_amounts.iter().filter(|x| eq_opt(x.category.as_deref(), basket)).filter_map(|x| x.month.clone()));
    months.extend(
        b.basket_moves.iter().filter(|m| eq_opt(m.from.as_deref(), basket) || eq_opt(m.to.as_deref(), basket)).filter_map(|m| m.month.clone()),
    );
    months.extend(b.basket_fills.iter().filter(|f| eq_opt(f.basket.as_deref(), basket)).filter_map(|f| f.month.clone()));
    months.extend(
        b.transactions
            .iter()
            .filter(|t| !t.is_transfer() && t.date.len() >= 7 && eq_ci(&top_level(&t.category), basket))
            .map(|t| t.date[..7].to_owned()),
    );
    months.into_iter().min()
}

/// Unspent money carried in from last month (only positive amounts carry; nothing carries if it resets each month).
pub fn carried(b: &Budget, basket: &str, month: &str) -> Decimal {
    if find(b, basket).is_some_and(|c| c.resets_each_month) {
        return ZERO;
    }
    let Some(first) = first_month(b, basket) else { return ZERO };
    if first.as_str() >= month {
        return ZERO;
    }
    let mut carry = ZERO;
    let mut m = first;
    while m.as_str() < month {
        let l = carry + goes_in_by_itself(b, basket, &m) + filled_in(b, basket, &m) + moved_in(b, basket, &m) + came_in(b, basket, &m)
            + expected_counted(b, basket, &m)
            - spent(b, basket, &m);
        carry = if l > ZERO { l } else { ZERO };
        m = shift(&m, 1);
    }
    carry
}

/// What's left in the basket for the month. Negative means over plan.
pub fn left(b: &Budget, basket: &str, month: &str) -> Decimal {
    carried(b, basket, month) + goes_in_by_itself(b, basket, month) + filled_in(b, basket, month) + moved_in(b, basket, month)
        + came_in(b, basket, month)
        + expected_counted(b, basket, month)
        - spent(b, basket, month)
}

/// Does this basket have a plan this month: an amount you set, money you moved in, or money carried in?
pub fn has_plan(b: &Budget, basket: &str, month: &str) -> bool {
    set_aside(b, basket, month) != ZERO || filled_in(b, basket, month) != ZERO || moved_in(b, basket, month) != ZERO || carried(b, basket, month) != ZERO
}

/// Everyday money: checking, cash and credit cards (savings is for goals; a loan isn't spending money).
pub fn everyday_money(b: &Budget) -> Decimal {
    b.open_accounts().filter(|a| a.kind != account_types::SAVINGS && !a.is_loan()).map(|a| ledger::total(b, a)).sum()
}

/// Baskets style: everyday money that isn't in any basket yet this month.
pub fn not_in_a_basket(b: &Budget, month: &str) -> Decimal {
    everyday_money(b) - all(b).iter().map(|c| left(b, &c.name, month) - expected_counted(b, &c.name, month)).sum::<Decimal>()
}

type StyleHook = Box<dyn Fn(&Budget) -> Option<String>>;

thread_local! {
    static MY_STYLE: RefCell<Option<StyleHook>> = const { RefCell::new(None) };
}

/// The style chosen on this computer for a budget, if any (people sharing a budget can each use their own).
pub fn set_my_style(hook: Option<StyleHook>) {
    MY_STYLE.with(|h| *h.borrow_mut() = hook);
}

/// The style in use here: this computer's choice for the budget, or else the budget's own.
pub fn style(b: &Budget) -> String {
    let mine = MY_STYLE.with(|h| h.borrow().as_ref().and_then(|f| f(b)));
    match mine {
        Some(m) if !m.is_empty() => m,
        _ => b.settings.budget_style.clone().unwrap_or_default(),
    }
}

pub fn uses_plans(b: &Budget) -> bool {
    let s = style(b);
    s == budget_styles::BASKETS || s == budget_styles::LIMITS
}

/// Baskets over plan this month, for the Needs attention list.
pub fn over_plan(b: &Budget, month: &str) -> Vec<(String, Decimal)> {
    let mut out = Vec::new();
    if !uses_plans(b) {
        return out;
    }
    for c in all(b) {
        if !has_plan(b, &c.name, month) {
            continue;
        }
        let over = shortfall(b, &c.name, month);
        if over > ZERO {
            out.push((c.name.clone(), over));
        }
    }
    out
}

// ----- category changes -----

fn renamed(value: &str, from: &str, to: &str) -> String {
    if value.is_empty() {
        return value.to_owned();
    }
    if eq_ci(value.trim(), from) {
        return to.to_owned();
    }
    // A parent rename carries its subcategories with it.
    if !from.contains(':') && eq_ci(&top_level(value), from) {
        return format!("{to}{}", &value[value.find(':').expect("has a parent part")..]);
    }
    value.to_owned()
}

fn renamed_opt(value: &Option<String>, from: &str, to: &str) -> Option<String> {
    value.as_ref().map(|v| renamed(v, from, to))
}

/// Renames a category everywhere it's used. Renaming to an existing category merges them.
pub fn rename(b: &mut Budget, from: &str, to: &str) {
    let (from, to) = (clean(from), clean(to));
    if to.is_empty() || eq_ci(&from, &to) && from == to {
        return;
    }
    for t in &mut b.transactions {
        t.category = renamed(&t.category, &from, &to);
    }
    for r in &mut b.recurring {
        r.category = renamed(&r.category, &from, &to);
    }
    for c in &mut b.categories {
        c.name = renamed(&c.name, &from, &to);
    }
    for a in &mut b.basket_amounts {
        a.category = renamed_opt(&a.category, &from, &to);
    }
    for m in &mut b.basket_moves {
        m.from = renamed_opt(&m.from, &from, &to);
        m.to = renamed_opt(&m.to, &from, &to);
    }
    for f in &mut b.basket_fills {
        f.basket = renamed_opt(&f.basket, &from, &to);
    }
    let mut merged: Vec<Category> = Vec::new();
    for c in b.categories.drain(..) {
        match merged.iter_mut().find(|x| eq_ci(&x.name, &c.name)) {
            None => merged.push(c),
            Some(same) => {
                same.hidden = same.hidden && c.hidden;
                same.income = same.income || c.income;
            }
        }
    }
    b.categories = merged;
    let mut amounts: Vec<BasketAmount> = Vec::new();
    for a in b.basket_amounts.drain(..) {
        let key = |x: &BasketAmount| format!("{}|{}", x.month.as_deref().unwrap_or(""), x.category.as_deref().unwrap_or("").to_lowercase());
        let k = key(&a);
        match amounts.iter_mut().find(|x| key(x) == k) {
            Some(same) => same.amount += a.amount,
            None => amounts.push(a),
        }
    }
    b.basket_amounts = amounts;
}

/// Sets the amount for a basket from this month on (replacing any set for this same month).
pub fn set_amount(b: &mut Budget, basket: &str, month: &str, amount: Decimal) {
    b.basket_amounts.retain(|a| !(a.month.as_deref() == Some(month) && eq_opt(a.category.as_deref(), basket)));
    b.basket_amounts.push(BasketAmount { month: Some(month.to_owned()), category: Some(basket.to_owned()), amount });
}

/// Whether a category name is this category or one under it (a parent takes its subcategories along).
fn is_in(value: &str, name: &str) -> bool {
    let name = clean(name);
    !value.trim().is_empty() && (eq_ci(value.trim(), &name) || (!name.contains(':') && eq_ci(&top_level(value), &name)))
}

/// How many transactions and bills use a category (or one under it).
pub fn uses(b: &Budget, name: &str) -> (usize, usize) {
    (b.transactions.iter().filter(|t| is_in(&t.category, name)).count(), b.recurring.iter().filter(|r| is_in(&r.category, name)).count())
}

/// Deletes a category for good, with the ones under it. Transactions and bills that used it are left with
/// no category, and its basket amounts, moves and fills go, so its money is back to not being in a basket.
/// (To keep them in another category instead, rename into it with `rename`.)
pub fn delete(b: &mut Budget, name: &str) {
    for t in &mut b.transactions {
        if is_in(&t.category, name) {
            t.category = String::new();
        }
    }
    for r in &mut b.recurring {
        if is_in(&r.category, name) {
            r.category = String::new();
        }
    }
    let gone = |v: &Option<String>| v.as_deref().is_some_and(|v| is_in(v, name));
    b.basket_amounts.retain(|a| !gone(&a.category));
    b.basket_moves.retain(|m| !gone(&m.from) && !gone(&m.to));
    b.basket_fills.retain(|f| !gone(&f.basket));
    b.categories.retain(|c| !is_in(&c.name, name));
    if b.settings.cover_from.as_deref().is_some_and(|c| is_in(c, name)) {
        b.settings.cover_from = None;
    }
}
