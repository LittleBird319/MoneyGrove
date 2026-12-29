//! The one list every screen shows in: Home, an account, bills and income, baskets and goals. It's a
//! report list (columns, like Windows Explorer's details view), as in the C# Money Grove, and Home's
//! rows are in groups ("Accounts", "Needs attention") the screen reader names as you arrow into them.
//!
//! When a screen is shown again with the same rows (a change elsewhere, the clock), only the words that
//! changed are written, so the screen reader doesn't read the row again and focus stays where it was.

use std::cell::{Cell, RefCell};

use quiet_list::{QuietList, Select};
use wxdragon::prelude::*;

pub struct List {
    pub ctrl: ListCtrl,
    quiet: QuietList<String>,
    one_line: Cell<bool>,
    /// What's shown now: the column headings, then each row's key, group and cells.
    shown: RefCell<Shown>,
}

#[derive(Default, PartialEq)]
struct Shown {
    headings: Vec<String>,
    groups: Vec<String>,
    rows: Vec<(String, Option<usize>, Vec<String>)>,
}

/// A row to show: its key (which says whether it's the same row as before), its group (on Home), and cells.
pub struct Row {
    pub key: String,
    pub group: Option<usize>,
    pub cells: Vec<String>,
}

impl List {
    /// Both kinds of list, one shown. Add both to the sizer, columns first.
    pub fn new(parent: &Panel, name: &str, one_line: bool) -> Self {
        let ctrl = ListCtrl::builder(parent).with_style(ListCtrlStyle::Report | ListCtrlStyle::SingleSel).build();
        let quiet = QuietList::new(parent, name);
        let me = Self { ctrl, quiet, one_line: Cell::new(one_line), shown: RefCell::new(Shown::default()) };
        me.ctrl.show(!one_line);
        me.quiet.show(one_line);
        me
    }

    /// Hides the list (on the Reports screen, which shows its report as text) or shows it again.
    pub fn set_visible(&self, on: bool) {
        let one = self.one_line.get();
        self.ctrl.show(on && !one);
        self.quiet.show(on && one);
    }

    pub fn quiet(&self) -> &QuietList<String> {
        &self.quiet
    }

    pub fn one_line(&self) -> bool {
        self.one_line.get()
    }

    /// Switches between columns and one line a row. The caller fills the list again.
    pub fn set_one_line(&self, on: bool, parent: &Panel) {
        self.one_line.set(on);
        self.ctrl.show(!on);
        self.quiet.show(on);
        self.forget();
        parent.layout();
    }

    /// The list's spoken name, as the screen changes (the quiet list can't read the label before it).
    pub fn set_name(&self, name: &str) {
        self.quiet.set_name(name);
    }

    pub fn has_focus(&self) -> bool {
        if self.one_line.get() { self.quiet.has_focus() } else { self.ctrl.has_focus() }
    }

    pub fn set_focus(&self) {
        if self.one_line.get() { self.quiet.set_focus() } else { self.ctrl.set_focus() }
    }

    /// A row's columns as one line: the words, with the group's name before the group's first row.
    fn line(group_name: Option<&str>, cells: &[String]) -> String {
        let words = cells.iter().map(|c| c.trim()).filter(|c| !c.is_empty()).collect::<Vec<_>>().join(", ");
        match group_name {
            Some(g) => format!("{g}: {words}"),
            None => words,
        }
    }

    fn fill_quiet(&self, new: Shown, select: Option<&str>, before_key: Option<String>) {
        let mut rows = Vec::with_capacity(new.rows.len());
        let mut last_group = None;
        for (key, group, cells) in &new.rows {
            let first_in_group = group.is_some() && *group != last_group;
            last_group = *group;
            let name = if first_in_group { group.and_then(|g| new.groups.get(g)).map(String::as_str) } else { None };
            rows.push((key.clone(), Self::line(name, cells)));
        }
        let select = match select {
            Some(k) if Some(k) != before_key.as_deref() => Select::Key(k.to_owned()),
            _ if before_key.is_some() => Select::Keep,
            _ => Select::Start,
        };
        self.quiet.update_labelled(rows, select);
        *self.shown.borrow_mut() = new;
    }

    /// Shows these rows, keeping the selection on the row with the same key when there is one, or else on
    /// `select` (a key), or the first row. With `select_nothing`, no row is chosen (just opened: the
    /// opening summary says the balances, and a focused row would be read as well).
    pub fn fill(&self, headings: &[String], groups: &[&str], rows: Vec<Row>, select: Option<&str>, select_nothing: bool) {
        let before_key = self.selected_key();
        let new = Shown {
            headings: headings.to_vec(),
            groups: groups.iter().map(|g| (*g).to_owned()).collect(),
            rows: rows.into_iter().map(|r| (r.key, r.group, r.cells)).collect(),
        };
        if self.one_line.get() {
            let _ = select_nothing;
            self.fill_quiet(new, select, before_key);
            return;
        }
        let same_shape = {
            let old = self.shown.borrow();
            old.headings == new.headings
                && old.groups == new.groups
                && old.rows.len() == new.rows.len()
                && old.rows.iter().zip(&new.rows).all(|(a, b)| a.0 == b.0 && a.1 == b.1)
        };
        if same_shape {
            // Same rows: only the words that changed.
            let old = self.shown.borrow();
            for (i, ((_, _, was), (_, _, now))) in old.rows.iter().zip(&new.rows).enumerate() {
                for (c, text) in now.iter().enumerate() {
                    if was.get(c) != Some(text) {
                        self.ctrl.set_item_text_by_column(i as i64, c as i32, text);
                    }
                }
            }
            drop(old);
            *self.shown.borrow_mut() = new;
            if let Some(key) = select.filter(|k| Some(*k) != before_key.as_deref()) {
                self.select_key(key);
            }
            return;
        }
        let headings_changed = self.shown.borrow().headings != new.headings;
        if headings_changed {
            self.ctrl.clear_all();
            for (i, h) in new.headings.iter().enumerate() {
                let width = if i == 0 { 360 } else { 150 };
                self.ctrl.insert_column(i as i64, h, ListColumnFormat::Left, width);
            }
        } else {
            self.ctrl.delete_all_items();
        }
        let grouped = groups::set(&self.ctrl, &new.groups);
        for (i, (_, group, cells)) in new.rows.iter().enumerate() {
            self.ctrl.insert_item(i as i64, cells.first().map_or("", String::as_str), None);
            for (c, text) in cells.iter().enumerate().skip(1) {
                self.ctrl.set_item_text_by_column(i as i64, c as i32, text);
            }
            if let Some(g) = group.filter(|_| grouped) {
                groups::put(&self.ctrl, i, g);
            }
        }
        *self.shown.borrow_mut() = new;
        if select_nothing {
            return;
        }
        let want = select.map(str::to_owned).or(before_key);
        if !want.as_deref().is_some_and(|k| self.select_key(k)) && !self.shown.borrow().rows.is_empty() {
            self.select_index(0);
        }
    }

    /// Clears what's remembered, so the next fill builds the list fresh (a different screen).
    pub fn forget(&self) {
        *self.shown.borrow_mut() = Shown::default();
    }

    pub fn selected_index(&self) -> Option<usize> {
        if self.one_line.get() {
            return self.quiet.selected_index();
        }
        let i = self.ctrl.get_first_selected_item();
        (i >= 0).then_some(i as usize)
    }

    pub fn selected_key(&self) -> Option<String> {
        let i = self.selected_index()?;
        self.shown.borrow().rows.get(i).map(|r| r.0.clone())
    }

    pub fn key_at(&self, i: usize) -> Option<String> {
        self.shown.borrow().rows.get(i).map(|r| r.0.clone())
    }

    pub fn len(&self) -> usize {
        self.shown.borrow().rows.len()
    }

    /// The selected row's first cell, as shown.
    pub fn selected_text(&self) -> Option<String> {
        let i = self.selected_index()?;
        self.shown.borrow().rows.get(i).and_then(|r| r.2.first().cloned())
    }

    pub fn select_key(&self, key: &str) -> bool {
        let at = self.shown.borrow().rows.iter().position(|r| r.0 == key);
        match at {
            Some(i) => {
                self.select_index(i);
                true
            }
            None => false,
        }
    }

    pub fn select_index(&self, i: usize) {
        if self.one_line.get() {
            let key = self.key_at(i);
            self.quiet.select(key.as_ref());
            return;
        }
        let both = ListItemState::Selected | ListItemState::Focused;
        if let Some(old) = self.selected_index()
            && old != i
        {
            self.ctrl.set_item_state(old as i64, ListItemState::None, both);
        }
        self.ctrl.set_item_state(i as i64, both, both);
        self.ctrl.ensure_visible(i as i64);
    }
}

/// Windows list groups, which wxWidgets doesn't offer: the screen reader says the group's name when the
/// focus moves into it ("Needs attention").
#[cfg(windows)]
mod groups {
    use windows_sys::Win32::{
        Foundation::{HWND, LPARAM},
        UI::{
            Controls::{
                LVGA_HEADER_LEFT, LVGF_GROUPID, LVGF_HEADER, LVGROUP, LVIF_GROUPID, LVITEMW, LVM_ENABLEGROUPVIEW, LVM_INSERTGROUP,
                LVM_REMOVEALLGROUPS, LVM_SETITEMW, LVGF_ALIGN,
            },
            WindowsAndMessaging::SendMessageW,
        },
    };
    use wxdragon::prelude::*;

    fn hwnd(list: &ListCtrl) -> HWND {
        list.get_handle() as HWND
    }

    /// Makes the groups. False if Windows wouldn't, and then the list shows without groups (rows put in
    /// a group that doesn't exist would be hidden).
    pub fn set(list: &ListCtrl, names: &[String]) -> bool {
        let h = hwnd(list);
        // SAFETY: messages to our own list window, with structures that live through each call.
        unsafe {
            SendMessageW(h, LVM_REMOVEALLGROUPS, 0, 0);
            if names.is_empty() {
                SendMessageW(h, LVM_ENABLEGROUPVIEW, 0, 0);
                return false;
            }
            if SendMessageW(h, LVM_ENABLEGROUPVIEW, 1, 0) == -1 {
                tracing::warn!("the list wouldn't show groups");
                return false;
            }
            for (i, name) in names.iter().enumerate() {
                let mut text: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
                let mut g: LVGROUP = std::mem::zeroed();
                g.cbSize = std::mem::size_of::<LVGROUP>() as u32;
                g.mask = LVGF_HEADER | LVGF_GROUPID | LVGF_ALIGN;
                g.pszHeader = text.as_mut_ptr();
                g.iGroupId = i as i32 + 1;
                g.uAlign = LVGA_HEADER_LEFT;
                if SendMessageW(h, LVM_INSERTGROUP, usize::MAX, &g as *const LVGROUP as LPARAM) == -1 {
                    tracing::warn!("the list wouldn't make group {i}");
                    SendMessageW(h, LVM_REMOVEALLGROUPS, 0, 0);
                    SendMessageW(h, LVM_ENABLEGROUPVIEW, 0, 0);
                    return false;
                }
            }
        }
        true
    }

    pub fn put(list: &ListCtrl, row: usize, group: usize) {
        // SAFETY: as above.
        unsafe {
            let mut item: LVITEMW = std::mem::zeroed();
            item.mask = LVIF_GROUPID;
            item.iItem = row as i32;
            item.iGroupId = group as i32 + 1;
            SendMessageW(hwnd(list), LVM_SETITEMW, 0, &item as *const LVITEMW as LPARAM);
        }
    }
}

#[cfg(not(windows))]
mod groups {
    use wxdragon::prelude::*;
    pub fn set(_: &ListCtrl, _: &[String]) -> bool {
        false
    }
    pub fn put(_: &ListCtrl, _: usize, _: usize) {}
}
