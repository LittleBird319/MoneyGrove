//! Baskets: setting amounts, filling, moving money between baskets and changing their fill order, the
//! categories, covering a basket that runs short, and the budgeting style. Also which goal money in a
//! shared savings account belongs to. All as in the C# Money Grove.

use std::{cell::RefCell, rc::Rc};

use moneygrove_core::{
    baskets,
    model::{account_types, budget_styles, BasketMove, Budget},
    money, s,
    storage::{self, AppSettings},
};
use rust_decimal::Decimal;
use wxdragon::prelude::*;

use crate::{
    dialogs::{self, problem, start_at, Rows},
    forms,
    sounds::{self, Sound},
    speech::say,
    App, Area,
};

// ----- forms -----

/// A basket's amount for the month (or its usual amount, or limit), and whether what's left carries over.
fn basket_form(parent: &dyn WxWidget, b: &Budget, basket: &str, month: &str) -> Option<(Decimal, bool)> {
    let limits = baskets::style(b) == budget_styles::LIMITS;
    let by_hand = baskets::fills_by_hand(b, month);
    let dialog = Dialog::builder(parent, &s::basket_dialog_title(basket, month)).build();
    let mut rows = Rows::new(dialog);
    rows.text(&s::basket_dialog_intro(b, basket, month));
    let amount = TextCtrl::builder(&dialog).with_value(&money::for_editing(baskets::set_aside(b, basket, month))).build();
    rows.row(if limits { s::LIMIT_LABEL } else if by_hand { s::USUAL_LABEL } else { s::SET_ASIDE_LABEL }, &amount);
    let rolls = CheckBox::builder(&dialog).with_label(if by_hand { s::STAYS_CHECK } else { s::ROLLS_OVER_CHECK }).build();
    rolls.set_value(baskets::find(b, basket).is_none_or(|c| !c.resets_each_month));
    rows.wide(&rolls);
    let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, s::SAVE_BUTTON);
    rows.finish(ok, cancel);
    start_at(&amount);
    amount.select_all();
    let answer = loop {
        if dialog.show_modal() != ID_OK {
            break None;
        }
        let t = amount.get_value();
        if t.trim().is_empty() {
            break Some((Decimal::ZERO, rolls.is_checked()));
        }
        match money::try_parse(&t) {
            Some(a) => break Some((a, rolls.is_checked())),
            None => {
                problem(&dialog, s::NEED_AMOUNT);
                amount.set_focus();
            }
        }
    };
    dialog.destroy();
    answer
}

/// Fill baskets: back up to their usual amounts, how much in each, or leave it out of baskets for now.
/// None: "Not now". Some(empty): leave it out. The fruit sound plays as the window closes.
fn fill_form(parent: &dyn WxWidget, b: &Budget, heading: &str, available: Decimal, not_in_basket: Decimal, month: &str) -> Option<Vec<(String, Decimal)>> {
    let available = available.max(Decimal::ZERO);
    let plan = baskets::fill_plan(b, available, month);
    let planned: Decimal = plan.iter().map(|p| p.1).sum();
    let filled = plan.iter().filter(|p| p.1 > Decimal::ZERO).count();
    let ripening = baskets::is_ripening(b, month);
    let dialog = Dialog::builder(parent, s::FILL_TITLE).build();
    let mut rows = Rows::new(dialog);
    let mut intro = format!("{heading} {}", s::fill_ready(not_in_basket, available));
    if ripening && baskets::ripening_total(b, month) > Decimal::ZERO {
        intro = format!("{intro} {}", s::ripening_in_all(baskets::ripening_total(b, month)));
    }
    rows.text(&intro);
    let refill_label = if ripening { s::ripe_choice(planned, filled as i32) } else { s::fill_refill_choice(planned, filled) };
    let refill = RadioButton::builder(&dialog).with_label(&refill_label).first_in_group().build();
    rows.wide(&refill);
    let any_to_fill = planned > Decimal::ZERO;
    refill.enable(any_to_fill);
    let plan_text = TextCtrl::builder(&dialog)
        .with_style(TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly)
        .with_size(Size::new(420, 110))
        .with_value(&s::fill_plan_text(b, &plan, available, month))
        .build();
    let plan_label = rows.row(s::FILL_PLAN_LABEL, &plan_text);
    let choose = RadioButton::builder(&dialog).with_label(s::FILL_CHOOSE_CHOICE).build();
    rows.wide(&choose);
    let mut boxes: Vec<(String, StaticText, TextCtrl)> = Vec::new();
    for c in baskets::in_fill_order(b) {
        let p = plan.iter().find(|x| baskets::names_equal(&x.0, &c.name)).map_or(Decimal::ZERO, |x| x.1);
        let field = TextCtrl::builder(&dialog).with_value(&if p > Decimal::ZERO { money::for_editing(p) } else { String::new() }).build();
        field.set_tooltip(&s::fill_box_help(b, &c.name, month));
        let label = rows.row(&s::fill_box_label(b, &c.name, month), &field);
        boxes.push((c.name.clone(), label, field));
    }
    let leave = RadioButton::builder(&dialog).with_label(s::FILL_LEAVE_CHOICE).build();
    rows.wide(&leave);
    let start = if any_to_fill { refill } else if available > Decimal::ZERO { choose } else { leave };
    start.set_value(true);
    let boxes = Rc::new(boxes);
    let show_parts = {
        let boxes = boxes.clone();
        move || {
            plan_label.show(refill.get_value());
            plan_text.show(refill.get_value());
            for (_, l, f) in boxes.iter() {
                l.show(choose.get_value());
                f.show(choose.get_value());
            }
            dialog.layout();
            dialog.fit();
        }
    };
    show_parts();
    for r in [refill, choose, leave] {
        let sp = show_parts.clone();
        r.on_selected(move |_| sp());
    }
    let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, s::OK_BUTTON);
    cancel.set_label(s::FILL_LATER_BUTTON);
    rows.finish(ok, cancel);
    start_at(&start);
    let answer = loop {
        if dialog.show_modal() != ID_OK {
            break None;
        }
        if leave.get_value() {
            break Some(Vec::new());
        }
        let amounts: Vec<(String, Decimal)> = if refill.get_value() {
            plan.iter().filter(|p| p.1 > Decimal::ZERO).cloned().collect()
        } else {
            let mut list = Vec::new();
            let mut bad = None;
            for (name, _, field) in boxes.iter() {
                let t = field.get_value();
                if t.trim().is_empty() {
                    continue;
                }
                match money::try_parse(&t).filter(|a| *a >= Decimal::ZERO) {
                    Some(a) if a > Decimal::ZERO => list.push((name.clone(), a)),
                    Some(_) => {}
                    None => {
                        bad = Some((name.clone(), *field));
                        break;
                    }
                }
            }
            if let Some((name, field)) = bad {
                problem(&dialog, &s::fill_bad_amount(&name));
                field.set_focus();
                continue;
            }
            let total: Decimal = list.iter().map(|p| p.1).sum();
            if total > available {
                problem(&dialog, &s::fill_too_much(total, available));
                continue;
            }
            list
        };
        if !amounts.is_empty() {
            sounds::play(Sound::FruitPluck);
        }
        break Some(amounts);
    };
    dialog.destroy();
    answer
}

/// Adding or changing a category: its name, the category it's under, whether it's for income, and
/// (for a top-level one) whether what's left carries over. Returns (full name, income, rolls over).
fn category_form(parent: &dyn WxWidget, b: &Budget, existing: Option<&moneygrove_core::model::Category>) -> Option<(String, bool, bool)> {
    let title = existing.map_or_else(|| s::NEW_CATEGORY_TITLE.to_owned(), |c| s::change_category_title(&c.name));
    let mut parents: Vec<String> = b
        .categories
        .iter()
        .filter(|c| !c.is_sub() && existing.is_none_or(|e| !e.name.eq_ignore_ascii_case(&c.name)))
        .map(|c| c.name.clone())
        .collect();
    parents.sort_by(|x, y| moneygrove_core::serde_util::cmp_ci(x, y));
    let dialog = Dialog::builder(parent, &title).build();
    let mut rows = Rows::new(dialog);
    let name = TextCtrl::builder(&dialog).build();
    rows.row(s::CATEGORY_NAME_LABEL, &name);
    let mut choices = vec![s::NO_PARENT.to_owned()];
    choices.extend(parents.iter().cloned());
    let parent_c = Choice::builder(&dialog).with_choices(choices).build();
    rows.row(s::CATEGORY_PARENT_LABEL, &parent_c);
    let income = CheckBox::builder(&dialog).with_label(s::INCOME_CHECK).build();
    rows.wide(&income);
    let rolls = CheckBox::builder(&dialog).with_label(s::ROLLS_OVER_CHECK).build();
    rows.wide(&rolls);
    rows.text(s::CATEGORY_HELP);
    let full = existing.map(|c| c.name.clone()).unwrap_or_default();
    let (sub, parent_name) = match existing {
        Some(c) if c.is_sub() => (full[full.find(':').map_or(0, |i| i + 1)..].trim().to_owned(), Some(c.parent().to_owned())),
        _ => (full.clone(), None),
    };
    name.set_value(&sub);
    let pi = parent_name.and_then(|p| parents.iter().position(|x| x.eq_ignore_ascii_case(&p)));
    parent_c.set_selection(pi.map_or(0, |i| i + 1) as u32);
    income.set_value(existing.is_some_and(|c| c.income));
    rolls.set_value(existing.is_none_or(|c| !c.resets_each_month));
    let update = move || {
        rolls.show(parent_c.get_selection() == Some(0));
        dialog.layout();
        dialog.fit();
    };
    update();
    parent_c.on_selection_changed(move |_| update());
    let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, s::SAVE_BUTTON);
    rows.finish(ok, cancel);
    start_at(&name);
    let answer = loop {
        if dialog.show_modal() != ID_OK {
            break None;
        }
        let n = name.get_value().trim().to_owned();
        if n.is_empty() || n.contains(':') {
            problem(&dialog, s::NEED_CATEGORY_NAME);
            name.set_focus();
            continue;
        }
        let full = match parent_c.get_selection().map(|i| i as usize) {
            Some(i) if i > 0 => format!("{}: {n}", parents[i - 1]),
            _ => n,
        };
        break Some((full, income.is_checked(), rolls.is_checked()));
    };
    dialog.destroy();
    answer
}

impl App {
    fn basket_month(&self) -> String {
        if self.area.get() == Area::Baskets { self.month.borrow().clone() } else { baskets::this_month() }
    }

    pub fn selected_basket_name(&self) -> Option<String> {
        self.selected_basket()
    }

    fn selected_basket(&self) -> Option<String> {
        if self.area.get() != Area::Baskets {
            return None;
        }
        let id = self.selected_id()?;
        self.with_budget(|b| baskets::find(b, &id).map(|c| c.name.clone())).flatten()
    }

    // ----- the budgeting style -----

    /// Puts the style chosen on this computer for each budget in reach of the core.
    pub fn install_style_lookup(&self) {
        baskets::set_my_style(Some(Box::new(|b: &Budget| {
            let app = crate::running()?;
            let st = app.settings.try_borrow().ok()?;
            AppSettings::local_get(&st.style_by_budget, b.id.as_deref()?)
        })));
    }

    pub fn choose_style(&self) {
        let Some(current) = self.with_budget(|b| baskets::style(b)) else { return };
        let current = s::STYLE_VALUES.iter().position(|v| *v == current).unwrap_or(0);
        let Some(i) = dialogs::choose(&self.frame, s::STYLE_TITLE, s::STYLE_QUESTION, &s::STYLE_CHOICES, current, None) else { return };
        let style = s::STYLE_VALUES[i];
        self.set_my_style(style);
        say(&s::style_said(style));
    }

    /// The style for this budget on this computer. A budget with no style yet also takes it as its own, as
    /// the starting point for anyone else who opens it.
    pub fn set_my_style(&self, style: &str) {
        let Some(id) = self.with_budget(|b| b.id.clone()).flatten() else { return };
        {
            let mut st = self.settings.borrow_mut();
            AppSettings::local_set(&mut st.style_by_budget, &id, (!style.is_empty()).then_some(style));
            storage::save_app_settings(&st);
        }
        let unset = self.with_budget(|b| b.settings.budget_style.as_deref().is_none_or(str::is_empty)).unwrap_or(false);
        if unset && !style.is_empty() {
            let st = style.to_owned();
            self.change(s::UNDO_STYLE, None, move |b| b.settings.budget_style = Some(st));
        } else {
            self.refresh();
        }
    }

    // ----- a basket's amount -----

    /// Enter on Baskets.
    pub fn set_basket_amount(self: &Rc<Self>) {
        let Some(basket) = self.selected_basket() else {
            say(s::CHOOSE_BASKET_FIRST);
            return;
        };
        let month = self.month.borrow().clone();
        let Some(b) = self.budget_copy() else { return };
        let over = baskets::shortfall(&b, &basket, &month);
        if over > Decimal::ZERO && baskets::has_plan(&b, &basket, &month) {
            if baskets::fills_by_hand(&b, &month) && month == baskets::this_month() {
                let free = baskets::ready_to_fill(&b, &month);
                let choices = s::over_plan_choices_by_hand(free);
                let refs: Vec<&str> = choices.iter().map(String::as_str).collect();
                match dialogs::choose(&self.frame, s::OVER_PLAN_TITLE, &s::over_plan_question(&basket, over), &refs, 0, None) {
                    Some(0) => return self.move_between_baskets(Some(basket), over),
                    Some(1) => {
                        let put = over.min(free);
                        if put <= Decimal::ZERO {
                            dialogs::info(&self.frame, s::NOTHING_NOT_IN_A_BASKET);
                            return;
                        }
                        sounds::play(Sound::FruitPluck);
                        let amounts = vec![(basket.clone(), put)];
                        let (a, m) = (amounts.clone(), month.clone());
                        self.change(s::UNDO_FILL, None, move |b| baskets::fill(b, &a, &m, None));
                        let left = self.with_budget(|b| baskets::not_in_a_basket(b, &month)).unwrap_or_default();
                        self.words_after(Sound::FruitPluck, &s::fill_done(&amounts, left));
                        return;
                    }
                    Some(2) => {}
                    _ => return,
                }
            } else {
                match dialogs::choose(&self.frame, s::OVER_PLAN_TITLE, &s::over_plan_question(&basket, over), &s::OVER_PLAN_CHOICES, 0, None) {
                    Some(0) => return self.move_between_baskets(Some(basket), over),
                    Some(1) => {}
                    _ => return,
                }
            }
        }
        let Some((amount, rolls)) = basket_form(&self.frame, &b, &basket, &month) else { return };
        let (bk, m) = (basket.clone(), month.clone());
        self.change(&s::undo_set_amount(&basket), Some(basket.clone()), move |b| {
            baskets::set_amount(b, &bk, &m, amount);
            if let Some(c) = b.categories.iter_mut().find(|c| baskets::names_equal(&c.name, &bk)) {
                c.resets_each_month = !rolls;
            }
        });
        if let Some(t) = self.with_budget(|b| {
            let said = if baskets::fills_by_hand(b, &month) {
                s::basket_usual_said(&basket, amount)
            } else {
                s::basket_amount_said(&basket, amount, &month, baskets::style(b) == budget_styles::LIMITS)
            };
            format!("{said} {}", s::basket_said(b, &basket, &month))
        }) {
            say(&t);
        }
    }

    // ----- moving money between baskets -----

    /// M on Baskets.
    pub fn move_basket_cmd(self: &Rc<Self>) {
        self.move_between_baskets(None, Decimal::ZERO);
    }

    pub fn move_between_baskets(self: &Rc<Self>, to: Option<String>, amount: Decimal) {
        let Some(b) = self.budget_copy() else { return };
        let names: Vec<String> = baskets::all(&b).iter().map(|c| c.name.clone()).collect();
        if names.len() < 2 {
            dialogs::info(&self.frame, s::NEED_TWO_BASKETS);
            return;
        }
        let month = self.month.borrow().clone();
        let to = to.or_else(|| self.selected_basket()).unwrap_or_else(|| names[0].clone());
        let to_index = names.iter().position(|n| *n == to).unwrap_or(0);
        // Start from the basket with the most left, other than the one receiving.
        let from_index = (0..names.len())
            .filter(|i| *i != to_index)
            .max_by(|x, y| baskets::left(&b, &names[*x], &month).cmp(&baskets::left(&b, &names[*y], &month)).then(y.cmp(x)))
            .unwrap_or(0);
        let have = |i: usize| baskets::left(&b, &names[i], &month).max(Decimal::ZERO);
        let Some((from, into, how)) = forms::move_money(&self.frame, s::MOVE_BASKET_TITLE, &names, from_index, to_index, amount, &have) else { return };
        sounds::play(Sound::FruitPluck);
        let (f, t, m) = (names[from].clone(), names[into].clone(), month.clone());
        self.change(s::UNDO_MOVE_BASKET, Some(t.clone()), move |b| {
            b.basket_moves.push(BasketMove { month: Some(m), from: Some(f), to: Some(t), amount: how });
        });
        if let Some(text) = self.with_budget(|b| format!("{} {}", s::basket_moved(how, &names[from], &names[into], &month), s::basket_said(b, &names[into], &month))) {
            self.words_after(Sound::FruitPluck, &text);
        }
    }

    /// Words after a sound, unless the sound is heard and words after sounds are turned off.
    fn words_after(&self, sound: Sound, text: &str) {
        if sounds::is_on(sound) && self.settings.borrow().sound_words.as_deref() == Some(s::SOUND_WORDS_NONE) {
            return;
        }
        say(text);
    }

    // ----- the fill order -----

    pub fn can_move_basket(&self) -> bool {
        self.area.get() == Area::Baskets && self.with_budget(|b| baskets::style(b) == budget_styles::BASKETS).unwrap_or(false) && self.selected_basket().is_some()
    }

    pub fn move_basket_in_order(&self, direction: i32) {
        let Some(basket) = self.selected_basket() else { return };
        let Some((i, count)) = self.with_budget(|b| {
            let order = baskets::in_fill_order(b);
            (order.iter().position(|c| baskets::names_equal(&c.name, &basket)), order.len())
        }) else {
            return;
        };
        let Some(i) = i else { return };
        let to = i as i32 + direction;
        if to < 0 || to >= count as i32 {
            say(&if direction < 0 { s::basket_already_first(&basket) } else { s::basket_already_last(&basket) });
            return;
        }
        let bk = basket.clone();
        self.change(&s::undo_move_basket_order(&basket), Some(basket.clone()), move |b| {
            baskets::move_in_fill_order(b, &bk, direction);
        });
        say(&s::basket_order_said(&basket, to + 1, count));
    }

    // ----- filling baskets -----

    pub fn can_fill_baskets(&self) -> bool {
        self.with_budget(|b| baskets::style(b) == budget_styles::BASKETS && !baskets::all(b).is_empty()).unwrap_or(false)
    }

    /// Control Shift F.
    pub fn fill_baskets_cmd(&self) {
        self.put_in_baskets(None, None);
    }

    fn put_in_baskets(&self, heading: Option<String>, txn_id: Option<String>) {
        let month = baskets::this_month();
        let Some(b) = self.budget_copy() else { return };
        let available = baskets::ready_to_fill(&b, &month);
        let not_in = baskets::not_in_a_basket(&b, &month);
        let heading = heading.unwrap_or_else(|| s::FILL_HEADING.to_owned());
        let amounts = fill_form(&self.frame, &b, &heading, available, not_in, &month);
        let Some(amounts) = amounts.filter(|a| !a.is_empty()) else {
            say(&s::fill_left_out(not_in));
            return;
        };
        let (a, m) = (amounts.clone(), month.clone());
        self.change(s::UNDO_FILL, None, move |b| baskets::fill(b, &a, &m, txn_id.as_deref()));
        let left = self.with_budget(|b| baskets::not_in_a_basket(b, &month)).unwrap_or_default();
        self.words_after(Sound::FruitPluck, &s::fill_done(&amounts, left));
    }

    /// Notes income a change brought in, to ask where it goes once the command is done.
    pub fn note_new_income(&self, before: &std::collections::HashSet<String>) {
        let came = self.with_budget(|b| b.transactions.iter().filter(|t| !before.contains(&t.id) && baskets::asks_where_it_goes(b, t)).map(|t| t.id.clone()).collect::<Vec<_>>()).unwrap_or_default();
        self.pending_fills.borrow_mut().extend(came);
    }

    /// Income came in: in the baskets style, ask what to do with it.
    pub fn offer_pending_fills(&self) {
        let ids: Vec<String> = std::mem::take(&mut *self.pending_fills.borrow_mut());
        if ids.is_empty() {
            return;
        }
        let Some((heading, single)) = self
            .with_budget(|b| {
                let month = baskets::this_month();
                if !baskets::fills_by_hand(b, &month) || baskets::all(b).is_empty() {
                    return None;
                }
                let came: Vec<_> = ids.iter().filter_map(|id| b.find_txn(Some(id))).filter(|t| baskets::asks_where_it_goes(b, t)).collect();
                match came.len() {
                    0 => None,
                    1 => {
                        let t = came[0];
                        let a = b.find_account(t.account_id.as_deref()).map(|a| a.name.clone()).unwrap_or_default();
                        let payee = if t.payee.trim().is_empty() { s::NO_PAYEE } else { t.payee.as_str() };
                        Some((s::fill_came_in(payee, t.amount, &a), Some(t.id.clone())))
                    }
                    n => Some((s::fill_came_in_many(n, came.iter().map(|t| t.amount).sum()), None)),
                }
            })
            .flatten()
        else {
            return;
        };
        self.put_in_baskets(Some(heading), single);
    }

    // ----- categories -----

    pub fn manage_categories(self: &Rc<Self>) {
        let dialog = Dialog::builder(&self.frame, s::CATEGORIES_TITLE).build();
        let mut rows = Rows::new(dialog);
        rows.text(s::CATEGORIES_INTRO);
        let list = ListBox::builder(&dialog).with_size(Size::new(420, 260)).build();
        rows.row(s::CATEGORIES_LIST_LABEL, &list);
        let add = Button::builder(&dialog).with_label(s::ADD_CATEGORY_BUTTON).build();
        let edit = Button::builder(&dialog).with_label(s::CHANGE_CATEGORY_BUTTON).build();
        let merge = Button::builder(&dialog).with_label(s::MERGE_CATEGORY_BUTTON).build();
        let hide = Button::builder(&dialog).with_label(s::HIDE_CATEGORY_BUTTON).build();
        let delete = Button::builder(&dialog).with_label("Delete for &good...").build();
        delete.set_tooltip("Deletes the selected category, not just hides it (Shift+Delete).");
        let close = Button::builder(&dialog).with_id(ID_CANCEL).with_label(s::CLOSE_BUTTON).build();
        dialog.set_escape_id(ID_CANCEL);
        // The categories in the list, in order, so a row's place gives its name.
        let shown: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let fill = {
            let (app, shown) = (Rc::downgrade(self), shown.clone());
            move |select: Option<String>| {
                let Some(app) = app.upgrade() else { return };
                let keep = select.or_else(|| list.get_selection().and_then(|i| shown.borrow().get(i as usize).cloned()));
                let Some(cats) = app.with_budget(|b| {
                    let mut c = b.categories.clone();
                    c.sort_by(|x, y| {
                        moneygrove_core::serde_util::cmp_ci(x.parent(), y.parent()).then(x.is_sub().cmp(&y.is_sub())).then_with(|| moneygrove_core::serde_util::cmp_ci(&x.name, &y.name))
                    });
                    c
                }) else {
                    return;
                };
                list.clear();
                for c in &cats {
                    list.append(&s::category_list_text(c));
                }
                *shown.borrow_mut() = cats.iter().map(|c| c.name.clone()).collect();
                let i = keep.and_then(|k| cats.iter().position(|c| c.name.eq_ignore_ascii_case(&k))).unwrap_or(0);
                if !cats.is_empty() {
                    list.set_selection(i as u32, true);
                }
            }
        };
        fill(None);
        let selected = {
            let (app, shown) = (Rc::downgrade(self), shown.clone());
            move || {
                let app = app.upgrade()?;
                let name = list.get_selection().and_then(|i| shown.borrow().get(i as usize).cloned())?;
                app.with_budget(|b| b.categories.iter().find(|c| c.name == name).cloned()).flatten()
            }
        };
        let w = Rc::downgrade(self);
        let do_add = {
            let (w, fill) = (w.clone(), fill.clone());
            move || {
                let Some(app) = w.upgrade() else { return };
                let Some(b) = app.budget_copy() else { return };
                let Some((name, income, rolls)) = category_form(&dialog, &b, None) else { return };
                let n = name.clone();
                app.change(&s::undo_add_category(&name), None, move |b| {
                    let stored = baskets::ensure(b, &n);
                    if let Some(c) = b.categories.iter_mut().find(|c| c.name == stored) {
                        c.income = income;
                        c.resets_each_month = !rolls;
                    }
                });
                fill(Some(name.clone()));
                say(&s::category_added(&name));
            }
        };
        let do_change = {
            let (w, fill, selected) = (w.clone(), fill.clone(), selected.clone());
            move || {
                let Some(app) = w.upgrade() else { return };
                let Some(c) = selected() else { return };
                let Some(b) = app.budget_copy() else { return };
                let Some((name, income, rolls)) = category_form(&dialog, &b, Some(&c)) else { return };
                let (old, n) = (c.name.clone(), name.clone());
                app.change(&s::undo_change_category(&c.name), None, move |b| {
                    if old != n {
                        baskets::rename(b, &old, &n);
                    }
                    if let Some(x) = b.categories.iter_mut().find(|x| baskets::names_equal(&x.name, &n)) {
                        x.income = income;
                        x.resets_each_month = !rolls;
                    }
                });
                fill(Some(name.clone()));
                say(&s::category_saved(&name));
            }
        };
        let do_merge = {
            let (w, fill, selected) = (w.clone(), fill.clone(), selected.clone());
            move || {
                let Some(app) = w.upgrade() else { return };
                let Some(c) = selected() else { return };
                let mut others: Vec<String> = app.with_budget(|b| b.categories.iter().filter(|x| !x.name.eq_ignore_ascii_case(&c.name)).map(|x| x.name.clone()).collect()).unwrap_or_default();
                if others.is_empty() {
                    return;
                }
                others.sort_by(|x, y| moneygrove_core::serde_util::cmp_ci(x, y));
                let refs: Vec<&str> = others.iter().map(String::as_str).collect();
                let Some(i) = dialogs::choose(&dialog, &s::merge_title(&c.name), &s::merge_question(&c.name), &refs, 0, Some(&dialogs::bare(s::MERGE_CATEGORY_BUTTON))) else { return };
                let (from, into) = (c.name.clone(), others[i].clone());
                let (f, t) = (from.clone(), into.clone());
                app.change(&s::undo_merge_category(&from, &into), None, move |b| baskets::rename(b, &f, &t));
                fill(Some(into.clone()));
                say(&s::category_merged(&from, &into));
            }
        };
        let do_hide = {
            let (w, fill, selected) = (w.clone(), fill.clone(), selected.clone());
            move || {
                let Some(app) = w.upgrade() else { return };
                let Some(c) = selected() else { return };
                let hiding = !c.hidden;
                let n = c.name.clone();
                app.change(&if hiding { s::undo_hide_category(&c.name) } else { s::undo_show_category(&c.name) }, None, move |b| {
                    if let Some(x) = b.categories.iter_mut().find(|x| x.name == n) {
                        x.hidden = hiding;
                    }
                });
                fill(Some(c.name.clone()));
                say(&if hiding { s::category_hidden(&c.name) } else { s::category_shown(&c.name) });
            }
        };
        let do_delete = {
            let (w, fill, selected) = (w.clone(), fill.clone(), selected.clone());
            move || {
                let Some(app) = w.upgrade() else { return };
                let Some(c) = selected() else { return };
                let name = c.name.clone();
                let Some((txns, bills, subs, others)) = app.with_budget(|b| {
                    let (t, r) = baskets::uses(b, &name);
                    let subs = if c.is_sub() { 0 } else { b.categories.iter().filter(|x| x.is_sub() && x.parent().eq_ignore_ascii_case(&name)).count() };
                    let mut others: Vec<String> = b
                        .categories
                        .iter()
                        .filter(|x| !x.name.eq_ignore_ascii_case(&name) && !(x.is_sub() && x.parent().eq_ignore_ascii_case(&name)))
                        .map(|x| x.name.clone())
                        .collect();
                    others.sort_by(|x, y| moneygrove_core::serde_util::cmp_ci(x, y));
                    (t, r, subs, others)
                }) else {
                    return;
                };
                let into = if txns + bills == 0 {
                    if !dialogs::yes_no(&dialog, &s::delete_category_question(&name, subs), false) {
                        return;
                    }
                    None
                } else {
                    let mut choices: Vec<&str> = others.iter().map(String::as_str).collect();
                    choices.push(s::DELETE_LEAVE_EMPTY);
                    let leave = choices.len() - 1;
                    let Some(i) = dialogs::choose(&dialog, s::DELETE_CATEGORY_TITLE, &s::delete_category_used(&name, txns, bills), &choices, leave, Some(s::DELETE_BUTTON)) else { return };
                    (i < leave).then(|| others[i].clone())
                };
                let (n, to) = (name.clone(), into.clone());
                app.change(&s::undo_delete_category(&name), None, move |b| match to {
                    Some(t) => baskets::rename(b, &n, &t),
                    None => baskets::delete(b, &n),
                });
                fill(into.clone());
                say(&match into {
                    Some(t) => s::category_deleted_into(&name, &t),
                    None => s::category_deleted(&name),
                });
            }
        };
        let f = do_delete.clone();
        delete.on_click(move |_| f());
        let f = do_add.clone();
        add.on_click(move |_| f());
        let f = do_change.clone();
        edit.on_click(move |_| f());
        let f = do_merge.clone();
        merge.on_click(move |_| f());
        let f = do_hide.clone();
        hide.on_click(move |_| f());
        // Enter changes the selected category and Delete hides or shows it, as in the C# Money Grove.
        // Caught by the window first, so Enter can't reach a button or close the window instead.
        dialog.on_char_hook(move |event| {
            event.skip(true);
            if let WindowEventData::Keyboard(k) = &event {
                if !list.has_focus() || k.control_down() || k.alt_down() {
                    return;
                }
                let shift = k.shift_down();
                if shift && matches!(k.get_key_code(), Some(WXK_DELETE) | Some(WXK_NUMPAD_DELETE)) {
                    event.skip(false);
                    do_delete();
                    return;
                }
                if shift {
                    return;
                }
                match k.get_key_code() {
                    Some(WXK_RETURN) | Some(WXK_NUMPAD_ENTER) => {
                        event.skip(false);
                        do_change();
                    }
                    Some(WXK_DELETE) | Some(WXK_NUMPAD_DELETE) => {
                        event.skip(false);
                        do_hide();
                    }
                    _ => {}
                }
            }
        });
        rows.finish_buttons(&[add, edit, merge, hide, delete, close]);
        start_at(&list);
        dialog.show_modal();
        dialog.destroy();
    }

    // ----- covering a basket that runs short -----

    /// Baskets style: when a payment leaves a basket below zero, covers it: first from money that isn't in a
    /// basket, then from its ripening money, then from the covering basket (asking which the first time).
    /// Returns what to say, or "".
    pub fn cover_shortfall(&self, basket: &str, month: &str, ask_if_unset: bool) -> String {
        let Some(b) = self.budget_copy() else { return String::new() };
        if baskets::style(&b) != budget_styles::BASKETS {
            return String::new();
        }
        let Some(cat) = baskets::find(&b, basket).filter(|c| !c.income) else { return String::new() };
        let name = cat.name.clone();
        let mut said = Vec::new();
        // Ripe fruit first: money that isn't in a basket (keeping safety buffers) covers spending past what's in it.
        if baskets::fills_by_hand(&b, month) && month == baskets::this_month() && !b.settings.no_ripe_first {
            let put = baskets::past_whats_in(&b, basket, month).min(baskets::ready_to_fill(&b, month));
            if put > Decimal::ZERO {
                let (bk, m) = (name.clone(), month.to_owned());
                self.change(s::UNDO_RIPE_COVER, None, move |b| baskets::fill(b, &[(bk, put)], &m, None));
                said.push(s::ripe_covered(&name, put));
            }
        }
        // Then unripe fruit: past what's in it, the rest comes out of its ripening money (unless set to call it short).
        if let Some(b) = self.budget_copy()
            && baskets::is_ripening(&b, month)
            && !b.settings.short_when_unripe
        {
            let (past, promised) = (baskets::past_whats_in(&b, basket, month), baskets::promised(&b, basket, month));
            if past > Decimal::ZERO && promised > Decimal::ZERO {
                said.push(s::from_ripening(&name, past.min(promised), baskets::ripening(&b, basket, month)));
            }
        }
        if !b.settings.no_auto_cover {
            let moved = self.cover_from_basket(basket, month, ask_if_unset);
            if !moved.is_empty() {
                said.push(moved);
            }
        }
        said.join(" ")
    }

    fn cover_from_basket(&self, basket: &str, month: &str, ask_if_unset: bool) -> String {
        let Some(b) = self.budget_copy() else { return String::new() };
        let short = baskets::shortfall(&b, basket, month);
        if short <= Decimal::ZERO {
            return String::new();
        }
        let from = match b.settings.cover_from.as_deref().and_then(|f| baskets::find(&b, f)) {
            Some(c) => c.name.clone(),
            None => {
                if !ask_if_unset {
                    return String::new();
                }
                match self.choose_cover_basket(Some(basket), month) {
                    Some(f) => f,
                    None => return String::new(),
                }
            }
        };
        if baskets::names_equal(&from, basket) {
            return String::new();
        }
        let Some(b) = self.budget_copy() else { return String::new() };
        let available = (baskets::left(&b, &from, month) - baskets::expected_counted(&b, &from, month)).max(Decimal::ZERO);
        let mv = short.min(available);
        if mv <= Decimal::ZERO {
            return s::cover_nothing(basket, &from, short);
        }
        let (f, t, m) = (from.clone(), basket.to_owned(), month.to_owned());
        self.change(&s::undo_cover(basket), None, move |b| b.basket_moves.push(BasketMove { month: Some(m), from: Some(f), to: Some(t), amount: mv }));
        if mv == short { s::covered(basket, mv, &from) } else { s::covered_part(basket, mv, &from, short - mv) }
    }

    /// Asks which basket covers shortfalls. Returns its name, or None for none (and remembers that).
    fn choose_cover_basket(&self, short_basket: Option<&str>, month: &str) -> Option<String> {
        let b = self.budget_copy()?;
        let mut cats: Vec<_> = baskets::all(&b).into_iter().filter(|c| short_basket.is_none_or(|s| !baskets::names_equal(&c.name, s))).collect();
        cats.sort_by(|x, y| baskets::left(&b, &y.name, month).cmp(&baskets::left(&b, &x.name, month)));
        let names: Vec<String> = cats.iter().map(|c| c.name.clone()).collect();
        if names.is_empty() {
            return None;
        }
        let mut choices: Vec<&str> = names.iter().map(String::as_str).collect();
        choices.push(s::DONT_COVER_CHOICE);
        let current = if b.settings.no_auto_cover {
            names.len()
        } else {
            names.iter().position(|n| baskets::names_equal(n, b.settings.cover_from.as_deref().unwrap_or(""))).unwrap_or(0)
        };
        let question = short_basket.map_or_else(|| s::COVER_QUESTION_MENU.to_owned(), s::cover_question);
        let i = dialogs::choose(&self.frame, s::COVER_TITLE, &question, &choices, current, None)?;
        if i == names.len() {
            self.change(s::UNDO_SETTING, None, |b| b.settings.no_auto_cover = true);
            return None;
        }
        let pick = names[i].clone();
        let p = pick.clone();
        self.change(s::UNDO_SETTING, None, move |b| {
            b.settings.cover_from = Some(p);
            b.settings.no_auto_cover = false;
        });
        Some(pick)
    }

    pub fn choose_cover_from(&self) {
        let pick = self.choose_cover_basket(None, &self.basket_month());
        let off = self.with_budget(|b| b.settings.no_auto_cover).unwrap_or(false);
        match pick {
            Some(p) => say(&s::cover_from_said(&p)),
            None if off => say(s::COVER_OFF_SAID),
            None => {}
        }
    }

    pub fn cover_all_now(&self) {
        let Some(style) = self.with_budget(|b| baskets::style(b)) else { return };
        if style != budget_styles::BASKETS {
            dialogs::info(&self.frame, s::COVER_ONLY_BASKETS);
            return;
        }
        let month = self.basket_month();
        let unset = self.with_budget(|b| b.settings.no_auto_cover || b.settings.cover_from.as_deref().and_then(|f| baskets::find(b, f)).is_none()).unwrap_or(true);
        if unset && self.choose_cover_basket(None, &month).is_none() {
            return;
        }
        let names: Vec<String> = self.with_budget(|b| baskets::all(b).iter().map(|c| c.name.clone()).collect()).unwrap_or_default();
        let parts: Vec<String> = names.iter().map(|n| self.cover_shortfall(n, &month, false)).filter(|t| !t.is_empty()).collect();
        say(&if parts.is_empty() { s::nothing_short(&month) } else { parts.join(" ") });
    }

    // ----- goals in a shared savings account -----

    /// Which goal money going into (or out of) a savings account belongs to, when the account holds goals.
    /// None: not asked. Some(""): not in a goal. Some(id): that goal.
    pub fn ask_which_goal(&self, account_id: Option<&str>, into: bool, usual: Option<&str>) -> Option<String> {
        let (name, goals) = self.with_budget(|b| {
            let a = b.find_account(account_id)?;
            if a.kind != account_types::SAVINGS {
                return None;
            }
            let goals: Vec<(String, String)> = moneygrove_core::goals::shared_in(b, &a.id).iter().map(|g| (g.id.clone(), g.name.clone())).collect();
            (!goals.is_empty()).then(|| (a.name.clone(), goals))
        })??;
        let mut names: Vec<&str> = goals.iter().map(|g| g.1.as_str()).collect();
        names.push(s::NOT_IN_A_GOAL_PLACE);
        let def = usual.and_then(|u| goals.iter().position(|g| g.0 == u)).unwrap_or(0);
        let question = if into { s::which_goal_in(&name) } else { s::which_goal_out(&name) };
        let i = dialogs::choose(&self.frame, s::WHICH_GOAL_TITLE, &question, &names, def, None)?;
        Some(goals.get(i).map(|g| g.0.clone()).unwrap_or_default())
    }
}
