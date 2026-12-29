//! The forms for bills and income, goals, and moving money between goals, as in the C# Money Grove.
//! Like the other forms, every field has a label the screen reader reads, and fields that don't apply
//! are hidden. Number fields are plain lists, not spin boxes (JAWS said a spin box's name twice).

use std::rc::Rc;

use chrono::{Datelike, NaiveDate};
use moneygrove_core::{
    goals, ledger,
    model::{account_types, date_text, frequencies, goal_kinds, parse_date, rec_kinds, weekend_rules, Account, Budget, Goal, Recurring},
    money, s, schedule,
};
use rust_decimal::Decimal;
use wxdragon::prelude::*;

use crate::{
    dialogs::{problem, start_at, DateBox, Rows},
    speech,
};

const KINDS: [&str; 3] = [rec_kinds::BILL, rec_kinds::INCOME, rec_kinds::TRANSFER];

/// A number box: up and down arrows change it, or the number can be typed. A drop-down of every number was
/// slow to open with a screen reader, which hears each of hundreds of items being added.
fn number_list(dialog: &Dialog, from: i32, to: i32) -> SpinCtrl {
    SpinCtrl::builder(dialog).with_range(from, to).build()
}

fn num(c: &SpinCtrl, from: i32) -> i32 {
    c.value().max(from)
}

fn set_num(c: &SpinCtrl, from: i32, to: i32, value: i32) {
    c.set_value(value.clamp(from, to));
}

fn pick(c: &Choice) -> usize {
    c.get_selection().map_or(0, |i| i as usize)
}

fn show_row<W: WxWidget>(dialog: &Dialog, label: Option<&StaticText>, field: &W, show: bool) {
    // Only shown or hidden here: the form is laid out once, after all its rows are set, since laying it out
    // after every row made opening it slow.
    let _ = dialog;
    if let Some(l) = label {
        l.show(show);
    }
    field.show(show);
}

/// Lays a form out again after rows were shown or hidden.
fn relayout(dialog: &Dialog) {
    dialog.layout();
    dialog.fit();
}

/// What the bill form says: everything about the item, its amount and next date, and whether "use the
/// first day of the month" was chosen.
#[derive(Clone)]
pub struct BillAnswer {
    pub details: Recurring,
    pub amount: Decimal,
    pub date: NaiveDate,
    pub first_of_month: bool,
    /// The "last day" box as checked, before "first of the month" overrides it.
    pub last_day_checked: bool,
}

impl BillAnswer {
    /// Copies everything except the amount and next date onto the item.
    pub fn apply_details(&self, r: &mut Recurring) {
        let d = &self.details;
        r.kind = d.kind.clone();
        r.name = d.name.clone();
        r.amount_varies = d.amount_varies;
        r.account_id = d.account_id.clone();
        r.to_account_id = d.to_account_id.clone();
        r.category = d.category.clone();
        r.frequency = d.frequency.clone();
        r.custom_every = d.custom_every;
        r.custom_unit = d.custom_unit.clone();
        r.second_day = d.second_day;
        r.last_day_of_month = d.last_day_of_month;
        r.weekend = d.weekend.clone();
        r.early_days = d.early_days;
        r.remind_days = d.remind_days;
        r.autopay = d.autopay;
        r.day_of_month = d.day_of_month;
    }

    /// Did how it repeats change, as opposed to just this time's date?
    pub fn schedule_changed(&self, r: &Recurring) -> bool {
        let d = &self.details;
        r.frequency != d.frequency
            || r.custom_every != d.custom_every
            || r.custom_unit != d.custom_unit
            || r.last_day_of_month != self.last_day_checked
            || r.weekend != d.weekend
            || (d.frequency == frequencies::TWICE_A_MONTH && (r.day_of_month != d.day_of_month || r.second_day != d.second_day))
    }
}

/// Adding or changing a bill, income or repeating transfer. `from_transaction`: making a transaction just
/// saved repeat, so it says so and starts at how often.
pub fn bill(parent: &dyn WxWidget, b: &Budget, existing: Option<&Recurring>, prefill: Option<&Recurring>, from_transaction: bool) -> Option<BillAnswer> {
    let title = match (existing, prefill) {
        (Some(e), _) => s::edit_rec_title(&e.name),
        (None, Some(p)) if from_transaction => s::repeat_title(&p.name),
        _ => s::NEW_REC_TITLE.to_owned(),
    };
    let b = Rc::new(b.clone());
    let accounts: Vec<Account> = b.open_accounts().cloned().collect();
    let r = existing.or(prefill).cloned().unwrap_or_else(|| Recurring { remind_days: b.settings.default_remind_days, ..Recurring::default() });
    let offer_last_day = r.last_day_of_month && r.frequency != frequencies::TWICE_A_MONTH;
    let dialog = Dialog::builder(parent, &title).build();
    let mut rows = Rows::new(dialog);
    if from_transaction {
        rows.text(s::REPEAT_INTRO);
    }
    let kind = Choice::builder(&dialog).with_choices(KINDS.iter().map(|k| s::rec_kind_name(k).to_owned()).collect()).build();
    rows.row(s::REC_KIND_LABEL, &kind);
    // Which account comes straight after what kind it is, so it isn't missed in a shared budget.
    let names: Vec<String> = accounts.iter().map(|a| a.name.clone()).collect();
    let account = Choice::builder(&dialog).with_choices(names.clone()).build();
    let account_label = rows.row(s::REC_ACCOUNT_BILL_LABEL, &account);
    let to = Choice::builder(&dialog).with_choices(names).build();
    let to_label = rows.row(s::REC_TO_LABEL, &to);
    let name = TextCtrl::builder(&dialog).with_value(&r.name).build();
    rows.row(s::REC_NAME_LABEL, &name);
    let amount = TextCtrl::builder(&dialog).build();
    rows.row(s::REC_AMOUNT_LABEL, &amount);
    let varies = CheckBox::builder(&dialog).with_label(s::REC_VARIES_CHECK).build();
    rows.wide(&varies);
    let suggest = Button::builder(&dialog).with_label(s::SUGGEST_BUTTON).build();
    rows.wide(&suggest);
    // No Windows auto-complete: on an editable drop-down it stops screen readers from echoing typing.
    let category = ComboBox::builder(&dialog).with_choices(ledger::known_categories(&b)).build();
    let category_label = rows.row(s::REC_CATEGORY_LABEL, &category);
    let frequency = Choice::builder(&dialog).with_choices(frequencies::ALL.iter().map(|f| s::frequency_name(f).to_owned()).collect()).build();
    rows.row(s::REC_FREQUENCY_LABEL, &frequency);
    let start = if r.next_scheduled.as_deref().is_none_or(str::is_empty) { schedule::today() } else { schedule::due(&r) };
    let date = DateBox::new(&dialog, start);
    rows.row(s::REC_FIRST_DATE_LABEL, &date.ctrl);
    let every = number_list(&dialog, 1, 365);
    let every_label = rows.row(s::REC_EVERY_LABEL, &every);
    let unit = Choice::builder(&dialog).with_choices(s::UNITS.iter().map(|u| s::unit_name(u).to_owned()).collect()).build();
    let unit_label = rows.row(s::REC_UNIT_LABEL, &unit);
    let first_day = number_list(&dialog, 1, 31);
    let first_day_label = rows.row(s::REC_FIRST_DAY_LABEL, &first_day);
    let second_day = number_list(&dialog, 1, 31);
    let second_day_label = rows.row(s::REC_SECOND_DAY_LABEL, &second_day);
    let first_of_month = CheckBox::builder(&dialog).with_label(s::REC_FIRST_OF_MONTH_CHECK).build();
    rows.wide(&first_of_month);
    let last_day = CheckBox::builder(&dialog).with_label(s::REC_LAST_DAY_CHECK).build();
    rows.wide(&last_day);
    let weekend = Choice::builder(&dialog).with_choices(weekend_rules::ALL.iter().map(|w| s::weekend_name(w).to_owned()).collect()).build();
    rows.row(s::REC_WEEKEND_LABEL, &weekend);
    let early = Choice::builder(&dialog).with_choices((0..=schedule::MAX_EARLY_DAYS).map(s::early_choice).collect()).build();
    early.set_tooltip(s::REC_EARLY_HELP);
    let early_label = rows.row(s::REC_EARLY_LABEL, &early);
    let remind = number_list(&dialog, 0, 30);
    rows.row(s::REC_REMIND_LABEL, &remind);
    let autopay = CheckBox::builder(&dialog).with_label(s::REC_AUTOPAY_CHECK).build();
    rows.wide(&autopay);

    // Fill in.
    kind.set_selection(KINDS.iter().position(|k| *k == r.kind).unwrap_or(0) as u32);
    amount.set_value(&if r.amount > Decimal::ZERO { money::for_editing(if existing.is_some() { r.next_amount() } else { r.amount }) } else { String::new() });
    varies.set_value(r.amount_varies);
    let ai = accounts.iter().position(|a| Some(&a.id) == r.account_id.as_ref());
    if let Some(i) = ai.or((!accounts.is_empty()).then_some(0)) {
        account.set_selection(i as u32);
    }
    let ti = accounts.iter().position(|a| Some(&a.id) == r.to_account_id.as_ref());
    if let Some(i) = ti.or((accounts.len() > 1).then(|| if account.get_selection() == Some(0) { 1 } else { 0 })) {
        to.set_selection(i as u32);
    }
    category.set_value(&r.category);
    frequency.set_selection(frequencies::ALL.iter().position(|f| *f == r.frequency).unwrap_or(0) as u32);
    set_num(&every, 1, 365, r.custom_every);
    unit.set_selection(s::UNITS.iter().position(|u| *u == r.custom_unit).unwrap_or(0) as u32);
    set_num(&first_day, 1, 31, if r.day_of_month > 0 { r.day_of_month } else { start.day() as i32 });
    set_num(&second_day, 1, 31, if r.second_day > 0 { r.second_day } else { 15 });
    last_day.set_value(r.last_day_of_month);
    first_of_month.set_value(
        !r.last_day_of_month && r.frequency != frequencies::TWICE_A_MONTH && r.next_scheduled.as_deref().is_some_and(|n| !n.is_empty()) && schedule::scheduled(&r).day() == 1,
    );
    weekend.set_selection(weekend_rules::ALL.iter().position(|w| *w == r.weekend).unwrap_or(0) as u32);
    early.set_selection(r.early_days.clamp(0, schedule::MAX_EARLY_DAYS) as u32);
    set_num(&remind, 0, 30, r.remind_days);
    autopay.set_value(r.autopay);

    let kind_now = move || KINDS[pick(&kind).min(KINDS.len() - 1)];
    let freq_now = move || frequencies::ALL[pick(&frequency).min(frequencies::ALL.len() - 1)];
    let update = move || {
        let (k, f) = (kind_now(), freq_now());
        let (transfer, income) = (k == rec_kinds::TRANSFER, k == rec_kinds::INCOME);
        account_label.set_label(if transfer { s::REC_ACCOUNT_TRANSFER_LABEL } else if income { s::REC_ACCOUNT_INCOME_LABEL } else { s::REC_ACCOUNT_BILL_LABEL });
        show_row(&dialog, None, &suggest, varies.is_checked());
        show_row(&dialog, Some(&to_label), &to, transfer);
        show_row(&dialog, Some(&category_label), &category, !transfer);
        show_row(&dialog, None, &autopay, !income);
        show_row(&dialog, Some(&early_label), &early, !transfer);
        let custom = f == frequencies::CUSTOM;
        let months = f == frequencies::MONTHLY || f == frequencies::YEARLY || (custom && s::UNITS[pick(&unit).min(2)] == "months");
        let twice = f == frequencies::TWICE_A_MONTH;
        show_row(&dialog, Some(&every_label), &every, custom);
        show_row(&dialog, Some(&unit_label), &unit, custom);
        show_row(&dialog, Some(&first_day_label), &first_day, twice);
        show_row(&dialog, Some(&second_day_label), &second_day, twice && !last_day.is_checked());
        show_row(&dialog, None, &last_day, twice || (months && (offer_last_day || last_day.is_checked())));
        show_row(&dialog, None, &first_of_month, months);
        last_day.set_label(if twice { s::REC_SECOND_IS_LAST_CHECK } else { s::REC_LAST_DAY_CHECK });
        relayout(&dialog);
    };
    update();
    let u = update.clone();
    kind.on_selection_changed(move |_| u());
    let u = update.clone();
    frequency.on_selection_changed(move |_| u());
    let u = update.clone();
    unit.on_selection_changed(move |_| u());
    let u = update.clone();
    varies.on_toggled(move |_| u());
    let u = update.clone();
    last_day.on_toggled(move |_| {
        if last_day.is_checked() && freq_now() != frequencies::TWICE_A_MONTH {
            first_of_month.set_value(false);
        }
        u();
    });
    let d2 = date.clone();
    first_of_month.on_toggled(move |_| {
        if !first_of_month.is_checked() {
            return;
        }
        last_day.set_value(false);
        // The 1st of this month, or of next month if that has already gone by.
        let d = d2.value();
        let mut first = NaiveDate::from_ymd_opt(d.year(), d.month(), 1).expect("valid");
        if first < schedule::today() {
            first = moneygrove_core::dates::add_months(first, 1);
        }
        d2.set(first);
    });
    let d3 = date.clone();
    date.ctrl.on_kill_focus(move |e| {
        if first_of_month.is_checked() && d3.value().day() != 1 {
            first_of_month.set_value(false);
        }
        e.skip(true);
    });
    let (bs, original_id) = (b.clone(), existing.map(|e| e.id.clone()));
    suggest.on_click(move |_| {
        let probe = Recurring { id: original_id.clone().unwrap_or_default(), kind: kind_now().to_owned(), name: name.get_value().trim().to_owned(), ..Recurring::default() };
        match schedule::suggest_estimate(&bs, &probe) {
            (Some(est), n) => {
                amount.set_value(&money::for_editing(est));
                amount.set_focus();
                amount.select_all();
                speech::say(&s::suggested(&money::plain(est), n));
            }
            _ => {
                speech::say(s::NOTHING_TO_SUGGEST);
                crate::dialogs::info(&dialog, s::NOTHING_TO_SUGGEST);
            }
        }
    });

    let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, s::SAVE_BUTTON);
    rows.finish(ok, cancel);
    // Start where it's most useful: making a transaction repeat, at how often it happens.
    if from_transaction {
        frequency.set_tooltip(s::REPEAT_INTRO);
        start_at(&frequency);
    } else if existing.is_none() && (prefill.is_none() || !from_transaction) {
        start_at(&kind);
    } else {
        start_at(&amount);
    }
    let answer = loop {
        if dialog.show_modal() != ID_OK {
            break None;
        }
        if name.get_value().trim().is_empty() {
            problem(&dialog, s::NEED_REC_NAME);
            name.set_focus();
            continue;
        }
        let Some(amt) = money::try_parse(&amount.get_value()).filter(|a| !a.is_zero()) else {
            problem(&dialog, s::NEED_REC_AMOUNT);
            amount.set_focus();
            continue;
        };
        let Some(ai) = account.get_selection().map(|i| i as usize).filter(|i| *i < accounts.len()) else {
            problem(&dialog, s::NEED_REC_ACCOUNT);
            account.set_focus();
            continue;
        };
        let k = kind_now();
        let ti = to.get_selection().map(|i| i as usize);
        if k == rec_kinds::TRANSFER && ti.is_none_or(|t| t == ai || t >= accounts.len()) {
            problem(&dialog, s::NEED_REC_TO_ACCOUNT);
            to.set_focus();
            continue;
        }
        if !date.is_valid() {
            problem(&dialog, &s::date_not_read(&date.ctrl.get_value()));
            date.ctrl.set_focus();
            continue;
        }
        let f = freq_now();
        let fom = first_of_month.is_checked() && first_of_month.is_shown();
        let details = Recurring {
            kind: k.to_owned(),
            name: name.get_value().trim().to_owned(),
            amount_varies: varies.is_checked(),
            account_id: Some(accounts[ai].id.clone()),
            to_account_id: (k == rec_kinds::TRANSFER).then(|| accounts[ti.unwrap_or(0)].id.clone()),
            category: if k == rec_kinds::TRANSFER { String::new() } else { category.get_value().trim().to_owned() },
            frequency: f.to_owned(),
            custom_every: num(&every, 1),
            custom_unit: s::UNITS[pick(&unit).min(2)].to_owned(),
            second_day: num(&second_day, 1),
            last_day_of_month: last_day.is_checked() && !(first_of_month.is_checked() && f != frequencies::TWICE_A_MONTH),
            weekend: weekend_rules::ALL[pick(&weekend).min(weekend_rules::ALL.len() - 1)].to_owned(),
            early_days: if k == rec_kinds::TRANSFER { 0 } else { pick(&early) as i32 },
            remind_days: num(&remind, 0),
            autopay: k != rec_kinds::INCOME && autopay.is_checked(),
            // Twice a month keeps its first day; otherwise it's taken from the next date when it starts.
            day_of_month: if f == frequencies::TWICE_A_MONTH { num(&first_day, 1) } else { 0 },
            icon: r.icon.clone(),
            ..Recurring::default()
        };
        break Some(BillAnswer { details, amount: amt, date: date.value(), first_of_month: fom, last_day_checked: last_day.is_checked() });
    };
    dialog.destroy();
    answer
}

/// Adding or changing a goal. Returns the goal with the answers in it (a copy of `existing` when changing).
pub fn goal(parent: &dyn WxWidget, b: &Budget, existing: Option<&Goal>, prefill: Option<&Goal>) -> Option<Goal> {
    let title = existing.map_or_else(|| s::NEW_GOAL_TITLE.to_owned(), |g| s::change_goal_title(&g.name));
    let b = Rc::new(b.clone());
    let accounts: Vec<Account> = b.open_accounts().cloned().collect();
    let mut bills: Vec<Recurring> = b.recurring.iter().filter(|r| !r.is_income()).cloned().collect();
    bills.sort_by(|x, y| moneygrove_core::serde_util::cmp_ci(&x.name, &y.name));
    let g = existing.or(prefill).cloned().unwrap_or_default();
    let dialog = Dialog::builder(parent, &title).build();
    let mut rows = Rows::new(dialog);
    let kind = Choice::builder(&dialog).with_choices(goal_kinds::ALL.iter().map(|k| s::goal_kind_name(k).to_owned()).collect()).build();
    rows.row(s::GOAL_KIND_LABEL, &kind);
    let name = TextCtrl::builder(&dialog).with_value(&g.name).build();
    rows.row(s::GOAL_NAME_LABEL, &name);
    let target = TextCtrl::builder(&dialog).with_value(&if g.target > Decimal::ZERO { money::for_editing(g.target) } else { String::new() }).build();
    let target_label = rows.row(s::GOAL_TARGET_LABEL, &target);
    let bill = Choice::builder(&dialog).with_choices(bills.iter().map(|r| r.name.clone()).collect()).build();
    let bill_label = rows.row(s::GOAL_BILL_LABEL, &bill);
    let account = Choice::builder(&dialog).with_choices(accounts.iter().map(|a| a.name.clone()).collect()).build();
    rows.row(s::GOAL_ACCOUNT_LABEL, &account);
    let whole = CheckBox::builder(&dialog).with_label(s::GOAL_WHOLE_CHECK).build();
    rows.wide(&whole);
    let has_date = CheckBox::builder(&dialog).with_label(s::GOAL_HAS_DATE_CHECK).build();
    rows.wide(&has_date);
    let when = g.target_date.as_deref().filter(|d| !d.is_empty()).map_or_else(|| moneygrove_core::dates::add_months(schedule::today(), 12), parse_date);
    let date = DateBox::new(&dialog, when);
    let date_label = rows.row(s::GOAL_DATE_LABEL, &date.ctrl);

    kind.set_selection(goal_kinds::ALL.iter().position(|k| *k == g.kind).unwrap_or(0) as u32);
    let ai = accounts.iter().position(|a| Some(&a.id) == g.account_id.as_ref()).or_else(|| accounts.iter().position(|a| a.kind == account_types::SAVINGS));
    if !accounts.is_empty() {
        account.set_selection(ai.unwrap_or(0) as u32);
    }
    whole.set_value(g.whole_account);
    has_date.set_value(g.target_date.as_deref().is_some_and(|d| !d.is_empty()));
    if !bills.is_empty() {
        bill.set_selection(bills.iter().position(|r| Some(&r.id) == g.recurring_id.as_ref()).unwrap_or(0) as u32);
    }
    let kind_now = move || goal_kinds::ALL[pick(&kind).min(goal_kinds::ALL.len() - 1)];
    let has_bills = !bills.is_empty();
    let update = {
        let (b, accounts, date) = (b.clone(), accounts.clone(), date.clone());
        move || {
            let k = kind_now();
            let (debt, is_bill) = (k == goal_kinds::DEBT, k == goal_kinds::BILL);
            target_label.set_label(if debt { s::GOAL_DEBT_TARGET_LABEL } else { s::GOAL_TARGET_LABEL });
            show_row(&dialog, Some(&bill_label), &bill, is_bill && has_bills);
            show_row(&dialog, None, &whole, !debt);
            show_row(&dialog, Some(&date_label), &date.ctrl, has_date.is_checked());
            relayout(&dialog);
            if debt
                && target.get_value().trim().is_empty()
                && let Some(a) = account.get_selection().and_then(|i| accounts.get(i as usize))
            {
                let owed = -ledger::total(&b, a);
                if owed > Decimal::ZERO {
                    target.set_value(&money::for_editing(owed));
                }
            }
        }
    };
    update();
    let u = update.clone();
    kind.on_selection_changed(move |_| u());
    let u = update.clone();
    has_date.on_toggled(move |_| u());
    let (u, bl, d2) = (update.clone(), bills.clone(), date.clone());
    bill.on_selection_changed(move |_| {
        if kind_now() != goal_kinds::BILL {
            return;
        }
        let Some(r) = bill.get_selection().and_then(|i| bl.get(i as usize)) else { return };
        if name.get_value().trim().is_empty() {
            name.set_value(&r.name);
        }
        if target.get_value().trim().is_empty() {
            target.set_value(&money::for_editing(r.amount));
        }
        has_date.set_value(true);
        d2.set(schedule::due(r));
        u();
    });
    let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, s::SAVE_BUTTON);
    rows.finish(ok, cancel);
    if existing.is_none() && prefill.is_none() { start_at(&kind) } else { start_at(&target) }
    let answer = loop {
        if dialog.show_modal() != ID_OK {
            break None;
        }
        if name.get_value().trim().is_empty() {
            problem(&dialog, s::NEED_GOAL_NAME);
            name.set_focus();
            continue;
        }
        let Some(t) = money::try_parse(&target.get_value()).filter(|t| !t.is_zero()) else {
            problem(&dialog, s::NEED_GOAL_TARGET);
            target.set_focus();
            continue;
        };
        let Some(acc) = account.get_selection().and_then(|i| accounts.get(i as usize)) else {
            problem(&dialog, s::NEED_REC_ACCOUNT);
            account.set_focus();
            continue;
        };
        if has_date.is_checked() && !date.is_valid() {
            problem(&dialog, &s::date_not_read(&date.ctrl.get_value()));
            date.ctrl.set_focus();
            continue;
        }
        let k = kind_now();
        let mut out = existing.cloned().unwrap_or_default();
        out.kind = k.to_owned();
        out.name = name.get_value().trim().to_owned();
        out.target = t;
        if existing.is_none() || out.account_id.as_deref() != Some(acc.id.as_str()) {
            out.start_owed = (-ledger::total(&b, acc)).max(Decimal::ZERO);
        }
        out.account_id = Some(acc.id.clone());
        out.whole_account = k != goal_kinds::DEBT && whole.is_checked();
        out.target_date = has_date.is_checked().then(|| date_text(date.value()));
        out.recurring_id = if k == goal_kinds::BILL { bill.get_selection().and_then(|i| bills.get(i as usize)).map(|r| r.id.clone()) } else { None };
        break Some(out);
    };
    dialog.destroy();
    answer
}

/// Moving money from one place to another: from, to and how much. `available` says how much each place
/// has, so more can't be moved out than is there. Returns (from, to, amount).
pub fn move_money(parent: &dyn WxWidget, title: &str, places: &[String], from: usize, to: usize, amount: Decimal, available: &dyn Fn(usize) -> Decimal) -> Option<(usize, usize, Decimal)> {
    let dialog = Dialog::builder(parent, title).build();
    let mut rows = Rows::new(dialog);
    let from_c = Choice::builder(&dialog).with_choices(places.to_vec()).build();
    rows.row(s::MOVE_FROM_LABEL, &from_c);
    let to_c = Choice::builder(&dialog).with_choices(places.to_vec()).build();
    rows.row(s::MOVE_TO_LABEL, &to_c);
    let amount_box = TextCtrl::builder(&dialog).with_value(&if amount > Decimal::ZERO { money::for_editing(amount) } else { String::new() }).build();
    rows.row(s::AMOUNT_LABEL, &amount_box);
    let last = places.len().saturating_sub(1);
    from_c.set_selection(from.min(last) as u32);
    to_c.set_selection(to.min(last) as u32);
    let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, s::MOVE_BUTTON);
    rows.finish(ok, cancel);
    if amount > Decimal::ZERO { start_at(&from_c) } else { start_at(&amount_box) }
    let answer = loop {
        if dialog.show_modal() != ID_OK {
            break None;
        }
        let (f, t) = (pick(&from_c), pick(&to_c));
        if f == t {
            problem(&dialog, s::MOVE_SAME_PLACE);
            to_c.set_focus();
            continue;
        }
        let Some(a) = money::try_parse(&amount_box.get_value()).filter(|a| *a > Decimal::ZERO) else {
            problem(&dialog, s::NEED_AMOUNT);
            amount_box.set_focus();
            continue;
        };
        let have = available(f);
        if a > have {
            problem(&dialog, &s::move_too_much(&places[f], have));
            amount_box.set_focus();
            continue;
        }
        break Some((f, t, a));
    };
    dialog.destroy();
    answer
}

/// How much is saved toward a goal, for the move window.
pub fn goal_saved(b: &Budget, g: &Goal) -> Decimal {
    goals::saved(b, g)
}

/// The goal calculator: how long a goal takes, or how much to save each month. "Work it out" says the
/// answer and puts it in the Result box; the window stays open to try other numbers.
pub fn calculator(parent: &dyn WxWidget, b: &Budget, start: Option<&Goal>) {
    let dialog = Dialog::builder(parent, s::CALCULATOR_TITLE).build();
    let mut rows = Rows::new(dialog);
    let mode = Choice::builder(&dialog).with_choices(vec![s::CALC_HOW_LONG.to_owned(), s::CALC_HOW_MUCH.to_owned()]).build();
    rows.row(s::CALC_MODE_LABEL, &mode);
    let target = TextCtrl::builder(&dialog).build();
    rows.row(s::CALC_TARGET_LABEL, &target);
    let saved = TextCtrl::builder(&dialog).with_value("0.00").build();
    rows.row(s::CALC_SAVED_LABEL, &saved);
    let monthly = TextCtrl::builder(&dialog).build();
    let monthly_label = rows.row(s::CALC_MONTHLY_LABEL, &monthly);
    let months = number_list(&dialog, 1, 120);
    let months_label = rows.row(s::CALC_MONTHS_LABEL, &months);
    let rate = TextCtrl::builder(&dialog).build();
    rows.row(s::CALC_RATE_LABEL, &rate);
    let result = TextCtrl::builder(&dialog).with_style(TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly).with_size(Size::new(400, 70)).build();
    rows.row(s::CALC_RESULT_LABEL, &result);
    mode.set_selection(0);
    set_num(&months, 1, 120, 12);
    if let Some(g) = start {
        target.set_value(&money::for_editing(g.target));
        saved.set_value(&money::for_editing(goals::saved(b, g)));
        if let Some((_, m)) = goals::monthly_to_date(b, g) {
            mode.set_selection(1);
            set_num(&months, 1, 120, m);
        }
    }
    let update = move || {
        let how_long = mode.get_selection() == Some(0);
        show_row(&dialog, Some(&monthly_label), &monthly, how_long);
        show_row(&dialog, Some(&months_label), &months, !how_long);
        relayout(&dialog);
    };
    update();
    let u = update.clone();
    mode.on_selection_changed(move |_| u());
    // "Work it out" is the default button (Enter) but doesn't close the window; Close and Escape do.
    let work = Button::builder(&dialog).with_label(s::CALC_WORK_BUTTON).build();
    let close = Button::builder(&dialog).with_id(ID_CANCEL).with_label(s::CLOSE_BUTTON).build();
    dialog.set_escape_id(ID_CANCEL);
    work.set_default();
    // Empty counts as zero only where that's allowed.
    let read = |t: &TextCtrl, allow_empty: bool| -> Option<Decimal> {
        let text = t.get_value();
        if text.trim().is_empty() {
            return allow_empty.then_some(Decimal::ZERO);
        }
        money::try_parse(&text)
    };
    work.on_click(move |_| {
        let Some(tg) = read(&target, false).filter(|t| *t > Decimal::ZERO) else {
            problem(&dialog, s::NEED_GOAL_TARGET);
            target.set_focus();
            return;
        };
        let Some(sv) = read(&saved, true) else {
            problem(&dialog, s::NEED_AMOUNT);
            saved.set_focus();
            return;
        };
        let Some(rt) = read(&rate, true) else {
            problem(&dialog, s::CALC_RATE_PROBLEM);
            rate.set_focus();
            return;
        };
        let answer = if mode.get_selection() == Some(0) {
            let Some(m) = read(&monthly, false) else {
                problem(&dialog, s::NEED_AMOUNT);
                monthly.set_focus();
                return;
            };
            s::calc_how_long_answer(tg, sv, m, goals::months_to_reach(tg, sv, m, rt), rt > Decimal::ZERO)
        } else {
            let n = num(&months, 1);
            s::calc_how_much_answer(tg, sv, n, goals::monthly_needed(tg, sv, n, rt), rt > Decimal::ZERO)
        };
        result.set_value(&answer);
        speech::say(&answer);
    });
    rows.finish(work, close);
    if start.is_none() { start_at(&mode) } else { start_at(&monthly) }
    dialog.show_modal();
    dialog.destroy();
}
