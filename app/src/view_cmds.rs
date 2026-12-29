//! The View menu's sorting and columns, and finding transactions, as in the C# Money Grove.

use std::{cell::RefCell, rc::Rc};

use moneygrove_core::{
    dates, list_order, money,
    model::Txn,
    s, schedule,
    search::{self, BadDate, Query},
    storage::{self, account_sorts, txn_sorts},
};
use wxdragon::prelude::*;

use crate::{
    dialogs::{info, problem, start_at, Rows},
    speech::say,
    App, Area,
};

impl App {
    // ----- sorting -----

    pub fn set_txn_sort(&self, key: &str, reversed: bool) {
        {
            let mut st = self.settings.borrow_mut();
            st.txn_sort = Some(key.to_owned());
            st.txn_sort_reversed = reversed;
            storage::save_app_settings(&st);
        }
        self.update_checks();
        if self.with_budget(|_| ()).is_some() {
            self.refresh();
        }
        say(&s::txn_sort_said(key, reversed));
    }

    pub fn reverse_txn_sort(&self) {
        let (key, rev) = {
            let st = self.settings.borrow();
            (st.txn_sort.clone().unwrap_or_else(|| txn_sorts::DATE.to_owned()), st.txn_sort_reversed)
        };
        self.set_txn_sort(&key, !rev);
    }

    pub fn set_account_sort(&self, key: &str, reversed: bool) {
        {
            let mut st = self.settings.borrow_mut();
            st.account_sort = Some(key.to_owned());
            st.account_sort_reversed = reversed;
            storage::save_app_settings(&st);
        }
        self.update_checks();
        if self.area.get() == Area::Home {
            self.refresh();
        }
        say(&s::account_sort_said(key, reversed));
    }

    pub fn reverse_account_sort(&self) {
        let (key, rev) = {
            let st = self.settings.borrow();
            (st.account_sort.clone().unwrap_or_else(|| account_sorts::MINE.to_owned()), st.account_sort_reversed)
        };
        self.set_account_sort(&key, !rev);
    }

    /// Whether a View menu item is checked: the sort in use, and whether it's reversed.
    pub fn view_checked(&self, id: &str) -> Option<bool> {
        let st = self.settings.borrow();
        if let Some(k) = id.strip_prefix("tsort-") {
            return Some(st.txn_sort.as_deref().unwrap_or(txn_sorts::DATE) == k);
        }
        if let Some(k) = id.strip_prefix("asort-") {
            return Some(st.account_sort.as_deref().unwrap_or(account_sorts::MINE) == k);
        }
        match id {
            "tsortreverse" => Some(st.txn_sort_reversed),
            "asortreverse" => Some(st.account_sort_reversed),
            _ => None,
        }
    }

    // ----- columns -----

    /// Control Shift C: which columns an account screen shows, and their order.
    pub fn choose_columns(&self) {
        let chosen = list_order::chosen_columns(&self.settings.borrow());
        let dialog = Dialog::builder(&self.frame, s::COLUMNS_TITLE).build();
        let mut rows = Rows::new(dialog);
        rows.text(s::COLUMNS_INTRO);
        let list = CheckListBox::builder(&dialog).with_size(Size::new(320, 190)).build();
        list.set_tooltip(s::COLUMNS_LIST_HELP);
        crate::own_voice::watch_checks(&list);
        rows.row(s::COLUMNS_LIST_LABEL, &list);
        let ids: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let fill = {
            let ids = ids.clone();
            move |chosen: &[String]| {
                let mut all: Vec<String> = chosen.to_vec();
                all.extend(list_order::register_columns::ALL.iter().map(|c| (*c).to_owned()).filter(|c| !chosen.contains(c)));
                list.clear();
                for (i, c) in all.iter().enumerate() {
                    list.append(&s::register_column_name(c));
                    list.check(i as u32, chosen.contains(c));
                }
                if !all.is_empty() {
                    list.set_selection(0, true);
                }
                *ids.borrow_mut() = all;
            }
        };
        fill(&chosen);
        // Moves the selected column one place, keeping each column's check.
        let shift = {
            let ids = ids.clone();
            move |direction: i32| {
                let Some(i) = list.get_selection().map(|i| i as usize) else { return };
                let count = ids.borrow().len();
                let j = i as i32 + direction;
                if j < 0 || j as usize >= count {
                    say(if direction < 0 { s::COLUMNS_ALREADY_FIRST } else { s::COLUMNS_ALREADY_LAST });
                    return;
                }
                let j = j as usize;
                let checks: Vec<bool> = (0..count).map(|k| list.is_checked(k as u32)).collect();
                let mut all = ids.borrow().clone();
                all.swap(i, j);
                let mut checked = checks.clone();
                checked.swap(i, j);
                list.clear();
                for (k, c) in all.iter().enumerate() {
                    list.append(&s::register_column_name(c));
                    list.check(k as u32, checked[k]);
                }
                list.set_selection(j as u32, true);
                say(&s::columns_moved(&s::register_column_name(&all[j]), j + 1, count));
                *ids.borrow_mut() = all;
            }
        };
        let up = Button::builder(&dialog).with_label(s::COLUMNS_UP).build();
        let down = Button::builder(&dialog).with_label(s::COLUMNS_DOWN).build();
        let reset = Button::builder(&dialog).with_label(s::COLUMNS_DEFAULT).build();
        reset.set_tooltip(s::COLUMNS_DEFAULT_HELP);
        rows.wide(&up);
        rows.wide(&down);
        rows.wide(&reset);
        let sh = shift.clone();
        up.on_click(move |_| {
            sh(-1);
            list.set_focus();
        });
        let sh = shift.clone();
        down.on_click(move |_| {
            sh(1);
            list.set_focus();
        });
        let f = fill.clone();
        reset.on_click(move |_| {
            let default: Vec<String> = list_order::register_columns::DEFAULT.iter().map(|c| (*c).to_owned()).collect();
            f(&default);
            list.set_focus();
            say(s::COLUMNS_BACK_TO_DEFAULT);
        });
        // Alt+Up and Alt+Down move the column you're on.
        dialog.on_char_hook(move |event| {
            event.skip(true);
            if let WindowEventData::Keyboard(k) = &event
                && list.has_focus()
                && k.alt_down()
                && !k.control_down()
            {
                match k.get_key_code() {
                    Some(WXK_UP) => {
                        event.skip(false);
                        shift(-1);
                    }
                    Some(WXK_DOWN) => {
                        event.skip(false);
                        shift(1);
                    }
                    _ => {}
                }
            }
        });
        let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, s::OK_BUTTON);
        rows.finish(ok, cancel);
        start_at(&list);
        let answer = loop {
            if dialog.show_modal() != ID_OK {
                break None;
            }
            let all = ids.borrow().clone();
            let cols: Vec<String> = all.iter().enumerate().filter(|(i, _)| list.is_checked(*i as u32)).map(|(_, c)| c.clone()).collect();
            if cols.is_empty() {
                problem(&dialog, s::COLUMNS_NEED_ONE);
                list.set_focus();
                continue;
            }
            break Some(cols);
        };
        dialog.destroy();
        let Some(cols) = answer else { return };
        {
            let mut st = self.settings.borrow_mut();
            st.register_columns = cols.clone();
            storage::save_app_settings(&st);
        }
        if self.area.get() == Area::Account {
            self.refresh();
        }
        say(&s::columns_said(&cols.iter().map(|c| s::register_column_name(c)).collect::<Vec<_>>()));
    }

    // ----- finding transactions -----

    /// Control F: find transactions by name, date, amount and account, and go to one.
    pub fn find_transactions(&self) {
        let Some(b) = self.budget_copy() else { return };
        let here = if self.area.get() == Area::Account { self.account_id.borrow().clone() } else { None };
        let dialog = Dialog::builder(&self.frame, s::FIND_TITLE).build();
        let mut rows = Rows::new(dialog);
        let text = TextCtrl::builder(&dialog).build();
        text.set_tooltip(s::FIND_TEXT_HELP);
        rows.row(s::FIND_TEXT_LABEL, &text);
        let date = TextCtrl::builder(&dialog).build();
        date.set_tooltip(s::FIND_DATE_HELP);
        rows.row(s::FIND_DATE_LABEL, &date);
        let through = TextCtrl::builder(&dialog).build();
        through.set_tooltip(s::FIND_THROUGH_HELP);
        rows.row(s::FIND_THROUGH_LABEL, &through);
        let amount = TextCtrl::builder(&dialog).build();
        amount.set_tooltip(s::FIND_AMOUNT_HELP);
        rows.row(s::FIND_AMOUNT_LABEL, &amount);
        // Open accounts first, then closed ones.
        let mut accounts: Vec<(String, String, bool)> = b.accounts.iter().map(|a| (a.id.clone(), a.name.clone(), a.closed)).collect();
        accounts.sort_by_key(|a| a.2);
        let mut names = vec![s::FIND_ALL_ACCOUNTS.to_owned()];
        names.extend(accounts.iter().map(|a| if a.2 { s::find_closed_account(&a.1) } else { a.1.clone() }));
        let account = Choice::builder(&dialog).with_choices(names).build();
        account.set_selection(here.as_ref().and_then(|h| accounts.iter().position(|a| &a.0 == h)).map_or(0, |i| i + 1) as u32);
        rows.row(s::FIND_ACCOUNT_LABEL, &account);
        let results = ListCtrl::builder(&dialog).with_style(ListCtrlStyle::Report | ListCtrlStyle::SingleSel).with_size(Size::new(760, 220)).build();
        for (i, c) in [s::COL_DATE, s::COL_ACCOUNT, s::COL_PAYEE, s::COL_AMOUNT, s::COL_CATEGORY, s::COL_MEMO, s::COL_CLEARED].iter().enumerate() {
            results.insert_column(i as i64, c, ListColumnFormat::Left, if i == 2 { 200 } else { 100 });
        }
        rows.row(s::FIND_RESULTS_LABEL, &results);
        let search_btn = Button::builder(&dialog).with_label(s::FIND_SEARCH_BUTTON).build();
        let go = Button::builder(&dialog).with_label(s::FIND_GO_BUTTON).build();
        let close = Button::builder(&dialog).with_id(ID_CANCEL).with_label(s::CLOSE_BUTTON).build();
        dialog.set_escape_id(ID_CANCEL);
        go.enable(false);
        search_btn.set_default();

        let b = Rc::new(b);
        let found: Rc<RefCell<Vec<Txn>>> = Rc::new(RefCell::new(Vec::new()));
        let chosen: Rc<RefCell<Option<Txn>>> = Rc::new(RefCell::new(None));
        let selected = {
            let found = found.clone();
            move || {
                let i = results.get_first_selected_item();
                (i >= 0).then(|| found.borrow().get(i as usize).cloned()).flatten()
            }
        };
        let do_search = {
            let (b, found, accounts) = (b.clone(), found.clone(), accounts.clone());
            move || {
                let Some((min, max)) = search::try_amounts(&amount.get_value()) else {
                    problem(&dialog, &s::find_amount_unreadable(amount.get_value().trim()));
                    amount.set_focus();
                    return;
                };
                let (from, to) = match search::try_dates(&date.get_value(), &through.get_value(), schedule::today(), dates::day_first()) {
                    Ok(x) => x,
                    Err(which) => {
                        let bx = if which == BadDate::Date { date } else { through };
                        problem(&dialog, &s::find_date_unreadable(bx.get_value().trim()));
                        bx.set_focus();
                        return;
                    }
                };
                let account_id = account.get_selection().map(|i| i as usize).filter(|i| *i > 0).and_then(|i| accounts.get(i - 1)).map(|a| a.0.clone());
                let q = Query { text: text.get_value(), from, to, min, max, account_id };
                if q.is_empty() {
                    info(&dialog, s::FIND_TYPE_SOMETHING_BOX);
                    text.set_focus();
                    return;
                }
                let hits: Vec<Txn> = search::find(&b, &q).into_iter().cloned().collect();
                results.delete_all_items();
                for (i, t) in hits.iter().enumerate() {
                    let acc = b.find_account(t.account_id.as_deref()).map(|a| a.name.clone()).unwrap_or_default();
                    let cells = [money::show_date(t.when()), acc, t.payee.clone(), money::show(t.amount), t.category.clone(), t.memo.clone(), (if t.cleared { s::YES } else { s::NO }).to_owned()];
                    results.insert_item(i as i64, &cells[0], None);
                    for (c, v) in cells.iter().enumerate().skip(1) {
                        results.set_item_text_by_column(i as i64, c as i32, v);
                    }
                }
                if hits.is_empty() {
                    results.insert_item(0, s::FIND_NONE_FOUND, None);
                }
                let n = hits.len();
                *found.borrow_mut() = hits;
                // Say how many were found, then move to the list so the first result is read.
                say(&if n == 0 { s::FIND_NONE_FOUND.to_owned() } else { s::find_found_count(n) });
                if n > 0 {
                    results.set_focus();
                    let both = ListItemState::Selected | ListItemState::Focused;
                    results.set_item_state(0, both, both);
                }
                go.enable(n > 0);
            }
        };
        let do_go = {
            let (selected, chosen) = (selected.clone(), chosen.clone());
            move || {
                if let Some(t) = selected() {
                    *chosen.borrow_mut() = Some(t);
                    dialog.end_modal(ID_OK);
                }
            }
        };
        let s1 = do_search.clone();
        search_btn.on_click(move |_| s1());
        let g1 = do_go.clone();
        go.on_click(move |_| g1());
        let g2 = do_go.clone();
        results.on_item_activated(move |_| g2());
        // Enter in the results goes to the transaction; Enter in a search box searches again.
        let (s2, g3) = (do_search.clone(), do_go.clone());
        dialog.on_char_hook(move |event| {
            event.skip(true);
            if let WindowEventData::Keyboard(k) = &event
                && matches!(k.get_key_code(), Some(WXK_RETURN) | Some(WXK_NUMPAD_ENTER))
                && !k.control_down()
                && !k.alt_down()
                && !k.shift_down()
            {
                if results.has_focus() {
                    event.skip(false);
                    g3();
                } else if text.has_focus() || date.has_focus() || through.has_focus() || amount.has_focus() || account.has_focus() {
                    event.skip(false);
                    s2();
                }
            }
        });
        let sel = selected.clone();
        results.on_item_selected(move |_| go.enable(sel().is_some()));
        rows.finish_buttons(&[search_btn, go, close]);
        start_at(&text);
        dialog.show_modal();
        dialog.destroy();
        let Some(t) = chosen.borrow_mut().take() else { return };
        let Some((aid, name, closed)) = self.with_budget(|b| b.find_account(t.account_id.as_deref()).map(|a| (a.id.clone(), a.name.clone(), a.closed))).flatten() else { return };
        if closed {
            info(&self.frame, &s::find_in_closed_account(&name));
            return;
        }
        self.show_account(&aid, Some(&t.id));
    }
}
