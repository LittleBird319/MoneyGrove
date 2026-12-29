//! Money Grove's windows over the main one: notices, choices, the password, and the forms for a
//! transaction and an account. Each field has a label the screen reader reads, and fields that don't
//! apply (a payee for a transfer) are hidden rather than left empty.

use std::{cell::Cell, rc::Rc};

use chrono::NaiveDate;
use moneygrove_core::{
    dates, interest, ledger,
    model::{account_types, date_text, parse_date, Account, Budget},
    money, s, schedule,
    serde_util::round2,
    txn_editor::{self, TxnDraft, KINDS, KIND_IN, KIND_REFUND, KIND_TRANSFER_IN, KIND_TRANSFER_OUT},
};
use rust_decimal::Decimal;
use wx_utils::dialog_padding;
use wxdragon::prelude::*;

use crate::{
    sounds::{self, Sound},
    speech,
};

pub const APP: &str = "Money Grove";

/// The kind of message, so Windows plays the matching sound from the user's sound scheme.
#[derive(Clone, Copy)]
enum Kind {
    Question,
    Exclamation,
    Information,
}

fn system_sound(kind: Kind) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::{
            System::Diagnostics::Debug::MessageBeep,
            UI::WindowsAndMessaging::{MB_ICONASTERISK, MB_ICONEXCLAMATION, MB_ICONQUESTION},
        };
        let k = match kind {
            Kind::Question => MB_ICONQUESTION,
            Kind::Exclamation => MB_ICONEXCLAMATION,
            Kind::Information => MB_ICONASTERISK,
        };
        // SAFETY: MessageBeep only plays a sound.
        unsafe {
            MessageBeep(k);
        }
    }
    #[cfg(not(windows))]
    let _ = kind;
}

pub fn info(parent: &dyn WxWidget, message: &str) {
    system_sound(Kind::Information);
    wx_utils::show_info(parent, message, APP);
}

pub fn problem(parent: &dyn WxWidget, message: &str) {
    system_sound(Kind::Exclamation);
    wx_utils::show_warning(parent, message, APP);
}

/// Yes or No. With `yes_first` false, No is where focus starts (for things that can't easily be undone).
pub fn yes_no(parent: &dyn WxWidget, message: &str, yes_first: bool) -> bool {
    system_sound(Kind::Question);
    if yes_first {
        wx_utils::confirm(parent, message, APP)
    } else {
        matches!(wx_utils::ask(parent, message, APP, "&Yes", "&No"), wx_utils::Answer::Yes)
    }
}

/// A question with answers to choose from: option buttons in a group named by the question, so the screen
/// reader reads the question as you arrive. None if cancelled.
pub fn choose(parent: &dyn WxWidget, title: &str, question: &str, choices: &[&str], default: usize, ok_label: Option<&str>) -> Option<usize> {
    if choices.is_empty() {
        return None;
    }
    let dialog = Dialog::builder(parent, title).build();
    let pad = dialog_padding(&dialog);
    let sizer = BoxSizer::builder(Orientation::Vertical).build();
    let radio = RadioBox::builder(&dialog, choices).with_label(question).with_major_dimension(1).build();
    sizer.add(&radio, 1, SizerFlag::Expand | SizerFlag::All, pad);
    radio.set_selection(default.min(choices.len() - 1) as i32);
    let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, ok_label.unwrap_or("OK"));
    wx_utils::add_ok_cancel_footer(sizer, ok, cancel);
    dialog.set_sizer_and_fit(sizer, true);
    dialog.centre();
    start_at(&radio);
    let answer = (dialog.show_modal() == ID_OK).then(|| radio.get_selection()).filter(|i| *i >= 0).map(|i| i as usize);
    dialog.destroy();
    answer
}

/// One line of text. None if cancelled.
pub fn text(parent: &dyn WxWidget, title: &str, label: &str, start: &str) -> Option<String> {
    let dialog = Dialog::builder(parent, title).build();
    let mut rows = Rows::new(dialog);
    let box_ = TextCtrl::builder(&dialog).with_value(start).build();
    rows.row(label, &box_);
    let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, "OK");
    rows.finish(ok, cancel);
    start_at(&box_);
    box_.select_all();
    let answer = (dialog.show_modal() == ID_OK).then(|| box_.get_value());
    dialog.destroy();
    answer
}

/// Asks for a budget's password to open it. Returns the password, and whether to remember it on this
/// computer. None if cancelled.
pub fn password_to_open(parent: &dyn WxWidget, budget: &str, wrong: bool, hint: Option<&str>) -> Option<(String, bool)> {
    let dialog = Dialog::builder(parent, s::PASSWORD_OPEN_TITLE).build();
    let mut rows = Rows::new(dialog);
    let said = s::password_open_text(budget, wrong, hint);
    rows.text(&said);
    let box_ = TextCtrl::builder(&dialog).with_style(TextCtrlStyle::Password).build();
    rows.row(s::PASSWORD_LABEL, &box_);
    let remember = CheckBox::builder(&dialog).with_label(s::REMEMBER_PASSWORD_CHECK).build();
    remember.set_tooltip(s::REMEMBER_PASSWORD_HELP);
    rows.wide(&remember);
    let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, s::OPEN_BUTTON);
    rows.finish(ok, cancel);
    start_at(&box_);
    speech::say_after(&said);
    let answer = loop {
        if dialog.show_modal() != ID_OK {
            break None;
        }
        if box_.get_value().is_empty() {
            problem(&dialog, s::NEED_PASSWORD);
            box_.set_focus();
            continue;
        }
        break Some((box_.get_value(), remember.is_checked()));
    };
    dialog.destroy();
    answer
}

/// A file to open or save. None if cancelled.
pub fn file(parent: &dyn WxWidget, title: &str, folder: &str, name: &str, save: bool) -> Option<String> {
    file_with(parent, title, folder, name, save, s::FILE_FILTER)
}

/// A file window with its own list of file types.
pub fn file_with(parent: &dyn WxWidget, title: &str, folder: &str, name: &str, save: bool, wildcard: &str) -> Option<String> {
    let style = if save { FileDialogStyle::Save | FileDialogStyle::OverwritePrompt } else { FileDialogStyle::Open | FileDialogStyle::FileMustExist };
    let d = FileDialog::builder(parent).with_message(title).with_default_dir(folder).with_default_file(name).with_wildcard(wildcard).with_style(style).build();
    let path = (d.show_modal() == ID_OK).then(|| d.get_path()).flatten();
    d.destroy();
    path
}

// ----- laying out a form -----

/// A form's rows: a label and its field side by side, plus lines of text and wide controls. A row can be
/// hidden when it doesn't apply.
pub struct Rows {
    dialog: Dialog,
    sizer: BoxSizer,
    grid: FlexGridSizer,
    pad: i32,
}

impl Rows {
    pub fn new(dialog: Dialog) -> Self {
        let pad = dialog_padding(&dialog);
        let sizer = BoxSizer::builder(Orientation::Vertical).build();
        let grid = FlexGridSizer::builder(0, 2).with_hgap(pad).with_vgap(pad / 2).build();
        grid.add_growable_col(1, 1);
        sizer.add_sizer(&grid, 0, SizerFlag::Expand | SizerFlag::All, pad);
        Self { dialog, sizer, grid, pad }
    }

    /// A label and its field. The screen reader names a field by the label just before it among the
    /// window's controls, so the label is put just before the field there, whichever was made first.
    pub fn row<W: WxWidget>(&mut self, label: &str, field: &W) -> StaticText {
        let l = StaticText::builder(&self.dialog).with_label(label).build();
        l.move_before_in_tab_order(field);
        crate::winsys::label_before(l.get_handle(), field.get_handle());
        self.grid.add(&l, 0, SizerFlag::AlignCenterVertical, 0);
        self.grid.add(field, 1, SizerFlag::Expand, 0);
        l
    }

    /// A line of text across the form (read by the screen reader as you move past it).
    pub fn text(&mut self, text: &str) -> StaticText {
        let l = StaticText::builder(&self.dialog).with_label(text).build();
        l.wrap(520);
        self.grid.add(&l, 0, SizerFlag::Expand, 0);
        self.grid.add_spacer(0);
        l
    }

    /// A check box or button across the form.
    pub fn wide<W: WxWidget>(&mut self, control: &W) {
        self.grid.add(control, 0, SizerFlag::Expand, 0);
        self.grid.add_spacer(0);
    }

    /// A grid of its own (rows of several controls) across the form.
    pub fn sizer_row(&mut self, sizer: FlexGridSizer) {
        self.grid.add_sizer(&sizer, 0, SizerFlag::Expand, 0);
        self.grid.add_spacer(0);
    }

    /// Ends the form with a row of buttons of its own (the last is usually Close).
    pub fn finish_buttons(self, buttons: &[Button]) {
        let row = BoxSizer::builder(Orientation::Horizontal).build();
        row.add_stretch_spacer(1);
        for b in buttons {
            row.add(b, 0, SizerFlag::Left, self.pad / 2);
        }
        self.sizer.add_sizer(&row, 0, SizerFlag::Expand | SizerFlag::All, self.pad);
        self.dialog.set_sizer_and_fit(self.sizer, true);
        self.dialog.centre();
    }

    pub fn finish(self, ok: Button, cancel: Button) {
        let _ = self.pad;
        wx_utils::add_ok_cancel_footer(self.sizer, ok, cancel);
        self.dialog.set_sizer_and_fit(self.sizer, true);
        self.dialog.centre();
    }
}

/// Shows or hides a row, and lays the form out again.
fn show_row<W: WxWidget>(dialog: &Dialog, label: &StaticText, field: &W, show: bool) {
    // Laid out only when something changed: a layout for every row made the forms slow to open.
    if field.is_shown() == show && label.is_shown() == show {
        return;
    }
    label.show(show);
    field.show(show);
    dialog.layout();
    dialog.fit();
}

/// The words of a label without its shortcut and colon: "&Amount:" is "Amount".
pub fn bare(label: &str) -> String {
    label.replace('&', "").trim_end_matches(':').trim().to_owned()
}

// ----- the date box -----

/// A date you type like any text ("12/1/27", "tomorrow", "Dec 1"), read when you leave the box and written
/// out in full. Up and Down Arrow change the day (with Control, the year), Page Up and Page Down the month.
#[derive(Clone)]
pub struct DateBox {
    pub ctrl: TextCtrl,
    value: Rc<Cell<NaiveDate>>,
}

impl DateBox {
    pub fn new(dialog: &dyn WxWidget, value: NaiveDate) -> Self {
        let ctrl = TextCtrl::builder(dialog).with_value(&dates::show_long(value)).build();
        ctrl.set_tooltip(s::DATE_BOX_HINT);
        let me = Self { ctrl, value: Rc::new(Cell::new(value)) };
        let m = me.clone();
        ctrl.on_set_focus(move |e| {
            m.ctrl.select_all();
            e.skip(true);
        });
        let m = me.clone();
        ctrl.on_kill_focus(move |e| {
            if !m.commit() {
                speech::say_after(&s::date_not_read(&m.ctrl.get_value()));
            }
            e.skip(true);
        });
        let m = me.clone();
        ctrl.on_key_down(move |event| {
            event.skip(true);
            if let WindowEventData::Keyboard(key) = &event {
                if key.alt_down() || key.shift_down() {
                    return;
                }
                let (days, months) = match key.get_key_code() {
                    Some(WXK_UP) => if key.control_down() { (0, 12) } else { (1, 0) },
                    Some(WXK_DOWN) => if key.control_down() { (0, -12) } else { (-1, 0) },
                    Some(WXK_PAGEUP) => (0, 1),
                    Some(WXK_PAGEDOWN) => (0, -1),
                    _ => return,
                };
                event.skip(false);
                let Some(d) = m.read() else {
                    speech::say(&s::date_not_read(&m.ctrl.get_value()));
                    return;
                };
                let d = if days != 0 { dates::add_days(d, days) } else { dates::add_months(d, months) };
                m.set(d);
                m.ctrl.select_all();
                speech::say(&dates::show_long(d));
            }
        });
        me
    }

    fn read(&self) -> Option<NaiveDate> {
        dates::try_parse_typed(&self.ctrl.get_value(), schedule::today(), dates::day_first())
    }

    /// Reads what was typed and writes it out in full; false (leaving the text) if it can't be read.
    pub fn commit(&self) -> bool {
        match self.read() {
            Some(d) => {
                if d != self.value.get() || self.ctrl.get_value() != dates::show_long(d) {
                    self.set(d);
                }
                true
            }
            None => false,
        }
    }

    pub fn set(&self, d: NaiveDate) {
        self.value.set(d);
        self.ctrl.change_value(&dates::show_long(d));
    }

    /// The date shown, taking in anything typed that hasn't been read yet.
    pub fn value(&self) -> NaiveDate {
        self.read().unwrap_or_else(|| self.value.get())
    }

    pub fn is_valid(&self) -> bool {
        self.read().is_some()
    }
}

// ----- a transaction -----

pub enum TxnOutcome {
    Saved { draft: TxnDraft, accepted_overdraw: bool },
    /// "Move money from another account first" at the overdraw question.
    MoveMoney(TxnDraft),
    Cancelled,
}

/// The form for adding or changing a transaction. Its sounds play as it closes, before the screen reader
/// moves on to the list.
pub fn transaction(parent: &dyn WxWidget, b: &Budget, account_id: &str, existing_id: Option<&str>, draft: Option<TxnDraft>, offer_repeat: bool) -> TxnOutcome {
    // The window's handlers outlive this call, so they share their own copy of the budget.
    let b: Rc<Budget> = Rc::new(b.clone());
    let b_ref: &Budget = &b;
    let Some(account) = b_ref.find_account(Some(account_id)).cloned() else { return TxnOutcome::Cancelled };
    let existing = b_ref.find_txn(existing_id).cloned();
    let existing = existing.as_ref();
    let offer_repeat = offer_repeat && existing.is_none();
    let fresh = existing.is_none() && draft.is_none();
    let start = draft.unwrap_or_else(|| existing.map_or_else(TxnDraft::default, |t| TxnDraft::from(b_ref, t)));
    let others: Vec<Account> = b_ref.open_accounts().filter(|a| a.id != account.id).cloned().collect();
    let title = if existing.is_none() { s::new_transaction_title(&account.name) } else { s::edit_transaction_title(&account.name) };
    let dialog = Dialog::builder(parent, &title).build();
    let mut rows = Rows::new(dialog);

    let kind_names: Vec<&str> = KINDS.iter().map(|k| s::draft_kind_name(k, &account)).collect();
    let kind = Choice::builder(&dialog).with_choices(kind_names.iter().map(|k| (*k).to_owned()).collect()).build();
    rows.row(s::KIND_LABEL, &kind);
    let payee = TextCtrl::builder(&dialog).build();
    let payee_label = rows.row(s::PAYEE_LABEL, &payee);
    let other = Choice::builder(&dialog).with_choices(others.iter().map(|a| a.name.clone()).collect()).build();
    let other_label = rows.row(s::OTHER_ACCOUNT_LABEL, &other);
    let amount = TextCtrl::builder(&dialog).build();
    rows.row(s::AMOUNT_LABEL, &amount);
    let interest_box = TextCtrl::builder(&dialog).build();
    let interest_label = rows.row(s::INTEREST_BOX_LABEL, &interest_box);
    let date = DateBox::new(&dialog, start.date);
    rows.row(s::DATE_LABEL, &date.ctrl);
    let category = ComboBox::builder(&dialog).with_choices(ledger::known_categories(b_ref)).build();
    let category_label = rows.row(s::CATEGORY_LABEL, &category);
    let memo = TextCtrl::builder(&dialog).build();
    rows.row(s::MEMO_LABEL, &memo);
    let cleared = CheckBox::builder(&dialog).with_label(s::CLEARED_CHECK).build();
    rows.wide(&cleared);
    // Changing a transaction: a way to its repeat settings (or to make it repeat). It saves first.
    let repeat_pressed = Rc::new(Cell::new(false));
    if let Some(t) = existing {
        let repeats = schedule::recurring_of(b_ref, t).is_some();
        let repeat = Button::builder(&dialog).with_label(if repeats { s::REPEATS_BUTTON } else { s::MAKE_REPEAT_BUTTON }).build();
        repeat.set_tooltip(if repeats { s::REPEATS_BUTTON_HELP } else { s::MAKE_REPEAT_BUTTON_HELP });
        rows.wide(&repeat);
        let pressed = repeat_pressed.clone();
        repeat.on_click(move |_| {
            pressed.set(true);
            dialog.end_modal(ID_OK);
        });
    }
    let happens = Choice::builder(&dialog).with_choices(vec![s::HAPPENS_ONCE.to_owned(), s::HAPPENS_REPEATS.to_owned()]).build();
    if offer_repeat {
        rows.row(s::HAPPENS_LABEL, &happens);
    } else {
        happens.show(false);
    }

    kind.set_selection(KINDS.iter().position(|k| *k == start.kind).unwrap_or(0) as u32);
    payee.set_value(if start.is_transfer() { "" } else { &start.payee });
    if let Some(i) = others.iter().position(|a| Some(a.id.as_str()) == start.other_account_id.as_deref()).or((!others.is_empty()).then_some(0)) {
        other.set_selection(i as u32);
    }
    amount.set_value(&if start.amount > Decimal::ZERO { money::for_editing(start.amount) } else { String::new() });
    interest_box.set_value(&if start.interest > Decimal::ZERO { money::for_editing(start.interest) } else { String::new() });
    category.set_value(&start.category);
    memo.set_value(&start.memo);
    cleared.set_value(start.cleared);
    if offer_repeat {
        happens.set_selection(u32::from(start.repeats));
    }

    let kind_now = move || KINDS[kind.get_selection().map_or(0, |i| i as usize).min(KINDS.len() - 1)];
    let other_ids: Vec<String> = others.iter().map(|a| a.id.clone()).collect();
    let other_now = {
        let ids = other_ids.clone();
        move || other.get_selection().and_then(|i| ids.get(i as usize).cloned())
    };
    // The card or loan this pays, when it's a payment to one (then the interest box shows).
    let debt_paid = {
        let other_now = other_now.clone();
        let (b, account) = (b.clone(), account.clone());
        move || -> Option<String> {
            let k = kind_now();
            let o = other_now();
            if !interest::is_payment_draft(Some(&account), k, b.find_account(o.as_deref())) {
                return None;
            }
            if k == KIND_TRANSFER_OUT { o } else { Some(account.id.clone()) }
        }
    };
    let auto_interest = Rc::new(std::cell::RefCell::new(String::new()));
    let interest_set = start.interest_set;
    let is_new = existing.is_none();
    let update = {
        let (debt_paid, auto_interest) = (debt_paid.clone(), auto_interest.clone());
        let date = date.clone();
        let b = b.clone();
        move || {
            let k = kind_now();
            let transfer = k == KIND_TRANSFER_OUT || k == KIND_TRANSFER_IN;
            show_row(&dialog, &payee_label, &payee, !transfer);
            show_row(&dialog, &category_label, &category, !transfer);
            show_row(&dialog, &other_label, &other, transfer);
            other_label.set_label(if k == KIND_TRANSFER_IN { s::FROM_ACCOUNT_LABEL } else { s::OTHER_ACCOUNT_LABEL });
            let debt = debt_paid();
            show_row(&dialog, &interest_label, &interest_box, debt.is_some());
            if let Some(debt_id) = debt {
                let debt = b.find_account(Some(&debt_id));
                let mut suggested = Decimal::ZERO;
                if is_new && !interest_set {
                    // A new payment to a card or loan with its rate set: this month's estimate is filled in,
                    // so interest isn't forgotten. Only while the box is empty or still shows that estimate.
                    suggested = interest::suggested(&b, debt, date.value());
                    let shown = interest_box.get_value();
                    if shown.trim().is_empty() || shown == *auto_interest.borrow() {
                        let est = if suggested > Decimal::ZERO { money::for_editing(suggested) } else { String::new() };
                        interest_box.change_value(&est);
                        *auto_interest.borrow_mut() = est;
                    }
                }
                if let Some(debt) = debt {
                    interest_box.set_tooltip(&s::interest_box_help(debt, interest::estimate(&b, Some(debt)), suggested > Decimal::ZERO && interest_box.get_value() == *auto_interest.borrow()));
                }
            }
        }
    };
    let update_cleared = {
        let date = date.clone();
        move || {
            let later = date.value() > schedule::today();
            if later {
                cleared.set_value(false);
            }
            cleared.enable(!later);
            cleared.set_tooltip(if later { s::CLEARED_LATER_HELP } else { "" });
        }
    };
    update();
    update_cleared();
    let u = update.clone();
    kind.on_selection_changed(move |_| u());
    let u = update.clone();
    other.on_selection_changed(move |_| u());
    let uc = update_cleared.clone();
    date.ctrl.on_text_changed(move |_| uc());
    let bp = b.clone();
    payee.on_kill_focus(move |e| {
        if category.get_value().trim().is_empty()
            && let Some(usual) = ledger::usual_category(&bp, &payee.get_value())
        {
            category.set_value(&usual);
        }
        e.skip(true);
    });

    let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, s::SAVE_BUTTON);
    rows.finish(ok, cancel);
    let read = {
        let (date, debt_paid, other_now) = (date.clone(), debt_paid.clone(), other_now.clone());
        move || -> TxnDraft {
            let later = date.value() > schedule::today();
            let debt = debt_paid();
            let mut d = TxnDraft {
                kind: kind_now().to_owned(),
                payee: payee.get_value().trim().to_owned(),
                amount: money::try_parse(&amount.get_value()).unwrap_or_default(),
                date: date.value(),
                category: category.get_value().trim().to_owned(),
                memo: memo.get_value().trim().to_owned(),
                cleared: cleared.is_checked() && !later,
                icon: start.icon.clone(),
                other_account_id: other_now(),
                repeats: offer_repeat && happens.get_selection() == Some(1),
                interest_set: debt.is_some(),
                ..TxnDraft::default()
            };
            if debt.is_some()
                && let Some(i) = money::try_parse(&interest_box.get_value()).filter(|i| *i > Decimal::ZERO)
            {
                d.interest = i;
            }
            d
        }
    };
    if fresh { start_at(&kind) } else { start_at(&amount) }
    let outcome = loop {
        repeat_pressed.set(false);
        if dialog.show_modal() != ID_OK {
            break TxnOutcome::Cancelled;
        }
        if !date.is_valid() {
            problem(&dialog, &s::date_not_read(&date.ctrl.get_value()));
            date.ctrl.set_focus();
            continue;
        }
        if money::try_parse(&amount.get_value()).is_none_or(|a| a.is_zero()) {
            problem(&dialog, s::NEED_AMOUNT);
            amount.set_focus();
            continue;
        }
        let d = read();
        if d.is_transfer() && d.other_account_id.is_none() {
            problem(&dialog, if others.is_empty() { s::NO_OTHER_ACCOUNTS } else { s::NEED_OTHER_ACCOUNT });
            kind.set_focus();
            continue;
        }
        if debt_paid().is_some()
            && let Some(p) = txn_editor::interest_problem(&interest_box.get_value(), d.amount.abs())
        {
            problem(&dialog, &p);
            interest_box.set_focus();
            interest_box.select_all();
            continue;
        }
        let mut accepted = false;
        if let Some(warn) = txn_editor::check(b_ref, account_id, &d, existing) {
            sounds::play(Sound::Overdraw);
            match choose(&dialog, s::OVERDRAW_TITLE, &s::overdraw_message(b_ref, &warn), &s::OVERDRAW_CHOICES, s::OVERDRAW_DEFAULT, None) {
                Some(0) => accepted = true,
                Some(1) => {
                    amount.set_focus();
                    amount.select_all();
                    continue;
                }
                Some(2) => break TxnOutcome::MoveMoney(d),
                Some(3) => break TxnOutcome::Cancelled,
                _ => continue,
            }
        }
        // Its sounds play as the window closes, before the screen reader moves on to the list.
        let was_cleared = existing.is_some_and(|t| t.cleared);
        let mut d = d;
        let mut played = false;
        if d.cleared && !was_cleared {
            sounds::play(Sound::Cleared);
            played = true;
        }
        if existing.is_none() {
            sounds::play(sound_for(&d));
            played = true;
        }
        d.sound_played = played;
        d.open_repeat = repeat_pressed.get();
        break TxnOutcome::Saved { draft: d, accepted_overdraw: accepted };
    };
    dialog.destroy();
    outcome
}

/// The sound money makes: in, out, or moving between accounts.
pub fn sound_for(d: &TxnDraft) -> Sound {
    if d.is_transfer() {
        Sound::Transfer
    } else if d.signed() < Decimal::ZERO {
        Sound::MoneyOut
    } else {
        Sound::MoneyIn
    }
}

/// Whether a draft is money in, for the kinds a refund and income share.
pub fn is_money_in(kind: &str) -> bool {
    kind == KIND_IN || kind == KIND_REFUND
}

// ----- an account -----

/// A yearly percent such as 24.99 or 24.99%. Empty is fine (no rate).
fn read_rate(text: &str) -> Option<Decimal> {
    let t = text.trim().trim_end_matches('%').trim();
    if t.is_empty() {
        return Some(Decimal::ZERO);
    }
    t.replace(',', "").parse::<Decimal>().ok().filter(|v| *v >= Decimal::ZERO && *v < Decimal::from(100))
}

fn read_signed(text: &str) -> Option<Decimal> {
    let t = text.trim();
    if t.is_empty() {
        return Some(Decimal::ZERO);
    }
    let negative = t.starts_with('-') || (t.starts_with('(') && t.ends_with(')'));
    let v = money::try_parse(t)?;
    Some(if negative { -v.abs() } else { v })
}

/// The form for adding or changing an account. `account` is the one to change, or a draft for a new one
/// (filled in from a statement or Money Talks file); with neither, a new, empty account. Returns the
/// account with the answers in it.
pub fn account(parent: &dyn WxWidget, title: &str, account: Option<&Account>, is_new: bool) -> Option<Account> {
    let from_file = is_new && account.is_some();
    let start = account.cloned().unwrap_or_default();
    let dialog = Dialog::builder(parent, title).build();
    let mut rows = Rows::new(dialog);
    let name = TextCtrl::builder(&dialog).with_value(&start.name).build();
    rows.row(s::ACCOUNT_NAME_LABEL, &name);
    let kind = Choice::builder(&dialog).with_choices(account_types::ALL.iter().map(|t| s::account_type_name(t).to_owned()).collect()).build();
    rows.row(s::ACCOUNT_TYPE_LABEL, &kind);
    let balance = TextCtrl::builder(&dialog).build();
    let balance_label = rows.row(s::BALANCE_NOW_LABEL, &balance);
    let as_of = DateBox::new(&dialog, parse_date(&start.starting_date));
    rows.row(if from_file { s::FILE_START_DATE_LABEL } else { s::AS_OF_LABEL }, &as_of.ctrl);
    if from_file {
        rows.text(&s::from_file_explanation(parse_date(&start.starting_date)));
    }
    let limit = TextCtrl::builder(&dialog).build();
    let limit_label = rows.row(s::CREDIT_LIMIT_LABEL, &limit);
    let rate = TextCtrl::builder(&dialog).build();
    rate.set_tooltip(s::INTEREST_RATE_HELP);
    let rate_label = rows.row(s::INTEREST_RATE_LABEL, &rate);
    let monthly = TextCtrl::builder(&dialog).build();
    monthly.set_tooltip(s::INTEREST_MONTHLY_HELP);
    let monthly_label = rows.row(s::INTEREST_MONTHLY_LABEL, &monthly);
    let buffer = TextCtrl::builder(&dialog).build();
    let buffer_label = rows.row(s::BUFFER_LABEL, &buffer);
    rows.text(s::BUFFER_EXPLANATION);

    kind.set_selection(account_types::ALL.iter().position(|t| *t == start.kind).unwrap_or(0) as u32);
    let owed_start = start.is_credit();
    let shown_start = if owed_start { -start.starting_balance } else { start.starting_balance };
    balance.set_value(&if is_new && !from_file { String::new() } else { format!("{:.2}", round2(shown_start)) });
    limit.set_value(&if start.credit_limit > Decimal::ZERO { money::for_editing(start.credit_limit) } else { String::new() });
    buffer.set_value(&format!("{}{}", if start.buffer < Decimal::ZERO { "-" } else { "" }, money::for_editing(start.buffer.abs())));
    rate.set_value(&if start.interest_rate > Decimal::ZERO { start.interest_rate.normalize().to_string() } else { String::new() });
    monthly.set_value(&if start.interest_monthly > Decimal::ZERO { money::for_editing(start.interest_monthly) } else { String::new() });

    let kind_now = move || account_types::ALL[kind.get_selection().map_or(0, |i| i as usize).min(account_types::ALL.len() - 1)];
    let update = {
        let as_of = as_of.clone();
        move || {
            let k = kind_now();
            let owed = k == account_types::CREDIT_CARD || k == account_types::LOAN;
            let card = k == account_types::CREDIT_CARD;
            let label = if from_file {
                if owed { s::FILE_START_OWED_LABEL } else { s::FILE_START_BALANCE_LABEL }
            } else if is_new {
                if owed { s::OWED_NOW_LABEL } else { s::BALANCE_NOW_LABEL }
            } else if owed {
                s::STARTING_OWED_LABEL
            } else {
                s::STARTING_BALANCE_LABEL
            };
            balance_label.set_label(label);
            if from_file {
                balance.set_tooltip(&s::from_file_balance_help(as_of.value()));
            }
            buffer_label.set_label(if card { s::BUFFER_CREDIT_LABEL } else { s::BUFFER_LABEL });
            show_row(&dialog, &limit_label, &limit, card);
            show_row(&dialog, &rate_label, &rate, owed);
            show_row(&dialog, &monthly_label, &monthly, owed);
            // A loan isn't spent from, so there's nothing to keep a cushion against.
            show_row(&dialog, &buffer_label, &buffer, k != account_types::LOAN);
        }
    };
    update();
    let u = update.clone();
    kind.on_selection_changed(move |_| u());
    let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, if is_new { s::ADD_ACCOUNT_BUTTON } else { s::SAVE_BUTTON });
    rows.finish(ok, cancel);
    start_at(&name);
    let mut reminded = false;
    let result = loop {
        if dialog.show_modal() != ID_OK {
            break None;
        }
        let k = kind_now();
        let owed = k == account_types::CREDIT_CARD || k == account_types::LOAN;
        let card = k == account_types::CREDIT_CARD;
        if name.get_value().trim().is_empty() {
            problem(&dialog, s::NEED_ACCOUNT_NAME);
            name.set_focus();
            continue;
        }
        let Some(bal) = read_signed(&balance.get_value()) else {
            problem(&dialog, &s::could_not_read_amount(&bare(&balance_label.get_label())));
            balance.set_focus();
            continue;
        };
        if !as_of.is_valid() {
            problem(&dialog, &s::date_not_read(&as_of.ctrl.get_value()));
            as_of.ctrl.set_focus();
            continue;
        }
        let lim = if card && !limit.get_value().trim().is_empty() { money::try_parse(&limit.get_value()) } else { Some(Decimal::ZERO) };
        let Some(lim) = lim else {
            problem(&dialog, &s::could_not_read_amount(&bare(s::CREDIT_LIMIT_LABEL)));
            limit.set_focus();
            continue;
        };
        let Some(buf) = read_signed(&buffer.get_value()) else {
            problem(&dialog, &s::could_not_read_amount(&bare(&buffer_label.get_label())));
            buffer.set_focus();
            continue;
        };
        let r = if owed { read_rate(&rate.get_value()) } else { Some(Decimal::ZERO) };
        let Some(r) = r else {
            problem(&dialog, s::INTEREST_RATE_PROBLEM);
            rate.set_focus();
            continue;
        };
        let m = if owed && !monthly.get_value().trim().is_empty() { money::try_parse(&monthly.get_value()).filter(|m| *m >= Decimal::ZERO) } else { Some(Decimal::ZERO) };
        let Some(m) = m else {
            problem(&dialog, &s::could_not_read_amount(&bare(s::INTEREST_MONTHLY_LABEL)));
            monthly.set_focus();
            continue;
        };
        // A new card or loan with no interest set: a gentle reminder, since interest is easy to forget.
        if is_new && !reminded && owed && r.is_zero() && m.is_zero() {
            let loan = k == account_types::LOAN;
            match choose(&dialog, s::RATE_REMINDER_TITLE, &s::rate_reminder_question(name.get_value().trim(), loan), &s::RATE_REMINDER_CHOICES, 0, None) {
                None => continue,
                Some(0) => {
                    reminded = true;
                    rate.set_focus();
                    continue;
                }
                Some(_) => {}
            }
        }
        let mut a = start.clone();
        a.name = name.get_value().trim().to_owned();
        a.kind = k.to_owned();
        a.starting_balance = if owed { -bal } else { bal };
        a.starting_date = date_text(as_of.value());
        a.credit_limit = if card { lim } else { Decimal::ZERO };
        a.interest_rate = r;
        a.interest_monthly = m;
        a.buffer = if k == account_types::LOAN { Decimal::ZERO } else { buf };
        break Some(a);
    };
    dialog.destroy();
    result
}

/// The control a form starts on: focused now, and again once the form is on screen, so the screen reader
/// is in the form straight away.
pub fn start_at(w: &dyn WxWidget) {
    w.set_focus();
    crate::winsys::focus_when_shown(w.get_handle());
}

/// Text to read in a box of its own, with a Close button (Help, Sound check).
pub fn show_text(parent: &dyn WxWidget, title: &str, text: &str) {
    let dialog = Dialog::builder(parent, title).build();
    let mut rows = Rows::new(dialog);
    let box_ = TextCtrl::builder(&dialog)
        .with_style(TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly)
        .with_value(&text.replace("\r\n", "\n").replace('\n', "\r\n"))
        .with_size(Size::new(560, 320))
        .build();
    rows.wide(&box_);
    let close = Button::builder(&dialog).with_id(ID_CANCEL).with_label(s::CLOSE_BUTTON).build();
    close.set_default();
    dialog.set_escape_id(ID_CANCEL);
    rows.finish_buttons(&[close]);
    start_at(&box_);
    box_.set_insertion_point(0);
    dialog.show_modal();
    dialog.destroy();
}
