//! Adding and changing bills, income and repeating transfers, and goals, as in the C# Money Grove.

use std::rc::Rc;

use chrono::NaiveDate;
use moneygrove_core::{
    baskets, goals, ledger, money,
    model::{account_types, date_text, frequencies, goal_kinds, rec_kinds, weekend_rules, Goal, GoalMove, Recurring},
    s, schedule,
    views::GoalTag,
};
use rust_decimal::Decimal;

use crate::{
    dialogs,
    forms::{self, BillAnswer},
    sounds::{self, Sound},
    speech::say,
    App, Area,
};

/// How close the 1st has to be for "Use the first day of the month" to check it's wanted.
const SOON_FIRST_DAYS: i64 = 10;

/// Only the parts of an item that decide its dates, to work out a date without changing the item.
fn schedule_only(r: &Recurring) -> Recurring {
    Recurring {
        frequency: r.frequency.clone(),
        day_of_month: r.day_of_month,
        second_day: r.second_day,
        last_day_of_month: r.last_day_of_month,
        custom_every: r.custom_every,
        custom_unit: r.custom_unit.clone(),
        weekend: r.weekend.clone(),
        early_days: r.early_days,
        next_scheduled: r.next_scheduled.clone(),
        ..Recurring::default()
    }
}

/// Happens less often than once a month, so it's worth saving up for.
fn less_often_than_monthly(r: &Recurring) -> bool {
    if r.frequency == frequencies::YEARLY {
        return true;
    }
    if r.frequency != frequencies::CUSTOM {
        return false;
    }
    match r.custom_unit.as_str() {
        "months" => r.custom_every >= 2,
        "weeks" => r.custom_every >= 9,
        "days" => r.custom_every >= 60,
        _ => false,
    }
}

impl App {
    /// Words said after a sound, unless the sound is heard and the words after sounds are turned off.
    fn words_after_sound(&self, sound: Sound, text: &str) {
        let heard = sounds::is_on(sound);
        if heard && self.settings.borrow().sound_words.as_deref() == Some(s::SOUND_WORDS_NONE) {
            return;
        }
        say(text);
    }

    // ----- bills and income -----

    /// N on Bills and income.
    pub fn new_recurring_cmd(self: &Rc<Self>) {
        // It starts in the account being worked with: the one open, chosen on Home, or the chosen bill's.
        let account_id = self.context_account(false);
        let remind_days = self.with_budget(|b| b.settings.default_remind_days).unwrap_or_default();
        let prefill = account_id.is_some().then(|| Recurring { account_id, remind_days, ..Recurring::default() });
        self.new_recurring(prefill, None);
    }

    /// Adding a bill, income or repeating transfer; `link_txn` is the transaction it was made from.
    pub fn new_recurring(self: &Rc<Self>, prefill: Option<Recurring>, link_txn: Option<String>) {
        let Some(b) = self.budget_copy() else { return };
        let Some(answer) = forms::bill(&self.frame, &b, None, prefill.as_ref(), link_txn.is_some()) else { return };
        let mut r = Recurring::default();
        answer.apply_details(&mut r);
        r.amount = answer.amount;
        let Some(start) = self.confirm_soon_first(&answer, &r, link_txn.is_some()) else { return };
        schedule::start(&mut r, start);
        // A date that has already gone by is usually the last time it was paid, not one still owed.
        let today = schedule::today();
        let mut pay_first: Option<chrono::NaiveDate> = None;
        let mut link_entered: Option<String> = None;
        if schedule::due(&r) < today {
            let mut next = schedule_only(&r);
            for _ in 0..1000 {
                if schedule::due(&next) >= today {
                    break;
                }
                schedule::advance(&mut next);
            }
            let done = s::past_date_done(&r, schedule::due(&next));
            let owed = s::past_date_owed(&r);
            let Some(pick) = dialogs::choose(&self.frame, s::PAST_DATE_TITLE, &s::past_date_question(&r, answer.date), &[done.as_str(), owed], 0, None) else { return };
            if pick == 0 {
                // The last time it was due before today: that's the one just said to be paid.
                let mut last = schedule_only(&r);
                for _ in 0..1000 {
                    let mut after = last.clone();
                    schedule::advance(&mut after);
                    if schedule::due(&after) >= today {
                        break;
                    }
                    last = after;
                }
                let paid_on = schedule::due(&last);
                // Its payment goes into the account, unless it's there already (entered by hand or brought in
                // from the bank), the bill was made from that payment, or the account started after it, so its
                // starting balance already has it taken off.
                let acc = r.account_id.as_deref().and_then(|id| b.find_account(Some(id)));
                let started_after = acc.is_some_and(|a| moneygrove_core::model::parse_date(&a.starting_date) > paid_on);
                let signed = if r.is_income() { r.amount } else { -r.amount };
                let entered = acc.and_then(|a| {
                    b.transactions.iter().find(|t| {
                        t.account_id.as_deref() == Some(a.id.as_str())
                            && t.recurring_id.is_none()
                            && t.amount == signed
                            && (moneygrove_core::model::parse_date(&t.date) - paid_on).num_days().abs() <= 7
                    })
                });
                if link_txn.is_none() && entered.is_none() && !started_after && acc.is_some() && r.amount > Decimal::ZERO {
                    r.next_scheduled = last.next_scheduled.clone();
                    pay_first = Some(paid_on);
                } else {
                    r.next_scheduled = next.next_scheduled.clone();
                    if let Some(t) = entered.filter(|_| link_txn.is_none()) {
                        link_entered = Some(t.id.clone());
                    }
                }
            }
        }
        // Its sound first, before the list changes and the screen reader reads it.
        let sound = if r.is_income() { Sound::IncomeAdded } else { Sound::BillAdded };
        sounds::play(sound);
        let id = r.id.clone();
        let select = (self.area.get() == Area::Bills).then(|| id.clone());
        self.change(s::UNDO_ADD_REC, select, move |b| {
            r.category = baskets::ensure(b, &r.category);
            if let Some(tid) = link_txn.as_deref()
                && let Some(t) = b.find_txn_mut(tid)
            {
                t.recurring_id = Some(r.id.clone());
                t.occurrence_date = Some(t.date.clone());
            }
            if let Some(tid) = link_entered.as_deref()
                && let Some(t) = b.find_txn_mut(tid)
            {
                t.recurring_id = Some(r.id.clone());
                t.occurrence_date = Some(t.date.clone());
            }
            let (rid, amount) = (r.id.clone(), r.amount);
            b.recurring.push(r);
            // Already paid but not in the account yet: the payment is added, on the day it was due.
            if let Some(day) = pay_first {
                schedule::mark_paid(b, &rid, amount, day, None);
            }
        });
        if let Some(mut text) = self.with_budget(|b| b.find_recurring(Some(&id)).map(s::rec_added)).flatten() {
            if let Some(day) = pay_first
                && let Some(more) = self.with_budget(|b| {
                    let r = b.find_recurring(Some(&id))?;
                    let a = b.find_account(r.account_id.as_deref())?;
                    Some(s::past_payment_added(r, day, &a.name, &money::balance(Some(a), ledger::total(b, a), true)))
                }).flatten()
            {
                text = format!("{text} {more}");
            }
            self.words_after_sound(sound, &text);
        }
        self.offer_goal_for_bill(&id);
    }

    /// "Use the first day of the month" picked a 1st that's only days away: checks that's wanted, or starts
    /// the time after. Easy to miss when you've just paid this month's. None: cancelled.
    fn confirm_soon_first(&self, answer: &BillAnswer, details: &Recurring, just_paid: bool) -> Option<NaiveDate> {
        let date = answer.date;
        let days = (date - schedule::today()).num_days();
        if !answer.first_of_month || chrono::Datelike::day(&date) != 1 || !(0..=SOON_FIRST_DAYS).contains(&days) {
            return Some(date);
        }
        let mut later = schedule_only(details);
        later.weekend = weekend_rules::AS_IS.to_owned();
        later.next_scheduled = None;
        schedule::start(&mut later, date);
        schedule::advance(&mut later);
        let after = schedule::scheduled(&later);
        if after <= date {
            return Some(date);
        }
        let (keep, put_off) = (s::soon_first_keep(date), s::soon_first_later(after));
        let pick = dialogs::choose(&self.frame, s::SOON_FIRST_TITLE, &s::soon_first_question(details, date, days), &[keep.as_str(), put_off.as_str()], usize::from(just_paid), None)?;
        Some(if pick == 0 { date } else { after })
    }

    /// Enter on Bills and income.
    pub fn edit_recurring_cmd(self: &Rc<Self>) {
        if let Some(id) = self.selected_id() {
            self.edit_recurring(&id);
        }
    }

    pub fn edit_recurring(self: &Rc<Self>, id: &str) {
        let Some(b) = self.budget_copy() else { return };
        let Some(r) = b.find_recurring(Some(id)).cloned() else { return };
        let Some(answer) = forms::bill(&self.frame, &b, Some(&r), None, false) else { return };
        let amount_changed = answer.amount != r.next_amount();
        let date_changed = answer.date != schedule::due(&r);
        let restart = answer.schedule_changed(&r);
        let mut this_time_only = false;
        if !restart && (amount_changed || date_changed) {
            let Some(i) = dialogs::choose(&self.frame, &s::edit_rec_title(&r.name), s::THIS_TIME_OR_FROM_NOW, &[s::THIS_TIME_ONLY, s::FROM_NOW_ON], 0, None) else { return };
            this_time_only = i == 0;
        }
        let amount = answer.amount;
        let mut date = answer.date;
        if date_changed {
            let mut probe = Recurring::default();
            answer.apply_details(&mut probe);
            let Some(start) = self.confirm_soon_first(&answer, &probe, false) else { return };
            date = start;
        }
        let rid = id.to_owned();
        let select = (self.area.get() == Area::Bills).then(|| rid.clone());
        self.change(s::UNDO_EDIT_REC, select, move |b| {
            let Some(x) = b.find_recurring_mut(&rid) else { return };
            let old_day = x.day_of_month;
            answer.apply_details(x);
            if restart {
                x.amount = amount;
                schedule::start(x, date);
            } else {
                if x.frequency != frequencies::TWICE_A_MONTH {
                    x.day_of_month = old_day;
                }
                if this_time_only {
                    if amount_changed {
                        x.next_amount_override = Some(amount);
                    }
                    if date_changed {
                        x.next_date_override = Some(date_text(date));
                    }
                } else {
                    if amount_changed {
                        x.amount = amount;
                        x.next_amount_override = None;
                    }
                    if date_changed {
                        schedule::start(x, date);
                    }
                }
            }
        });
        if let Some(name) = self.with_budget(|b| b.find_recurring(Some(id)).map(|r| r.name.clone())).flatten() {
            say(&s::rec_saved(&name));
        }
    }

    /// "Make it repeat" on an account's transaction.
    pub fn make_repeat_cmd(self: &Rc<Self>) {
        if let Some(id) = self.selected_id() {
            self.make_repeat_from(&id);
        }
    }

    /// Sets up a bill, income or repeating transfer from a transaction, starting with the next time.
    pub fn make_repeat_from(self: &Rc<Self>, txn_id: &str) {
        let Some(r) = self
            .with_budget(|b| {
                let t = b.find_txn(Some(txn_id))?;
                let mut r = Recurring {
                    remind_days: b.settings.default_remind_days,
                    name: t.payee.clone(),
                    amount: t.amount.abs(),
                    category: t.category.clone(),
                    ..Recurring::default()
                };
                let partner = b.find_txn(t.link_id.as_deref());
                match partner.filter(|_| t.is_transfer()) {
                    Some(p) => {
                        r.kind = rec_kinds::TRANSFER.to_owned();
                        let out = t.amount < Decimal::ZERO;
                        r.account_id = if out { t.account_id.clone() } else { p.account_id.clone() };
                        r.to_account_id = if out { p.account_id.clone() } else { t.account_id.clone() };
                        r.name = s::transfer_to(&b.find_account(r.to_account_id.as_deref()).map(|a| a.name.clone()).unwrap_or_default());
                    }
                    None => {
                        r.kind = if t.amount < Decimal::ZERO { rec_kinds::BILL } else { rec_kinds::INCOME }.to_owned();
                        r.account_id = t.account_id.clone();
                    }
                }
                schedule::start(&mut r, t.when());
                schedule::advance(&mut r);
                Some(r)
            })
            .flatten()
        else {
            return;
        };
        self.new_recurring(Some(r), Some(txn_id.to_owned()));
    }

    /// After a transaction is saved with the Repeats button: on to how it repeats, or make it repeat.
    pub fn open_repeat_of(self: &Rc<Self>, txn_id: &str) {
        let rec = self.with_budget(|b| b.find_txn(Some(txn_id)).and_then(|t| schedule::recurring_of(b, t)).map(|r| r.id.clone())).flatten();
        match rec {
            Some(id) => self.edit_recurring(&id),
            None => self.make_repeat_from(txn_id),
        }
    }

    /// A bill that comes less often than monthly: offers to save up for it with a goal.
    fn offer_goal_for_bill(self: &Rc<Self>, id: &str) {
        let Some(prefill) = self
            .with_budget(|b| {
                let r = b.find_recurring(Some(id))?;
                if r.is_income() || !less_often_than_monthly(r) || b.settings.no_yearly_bill_goal_offer || b.goals.iter().any(|g| g.recurring_id.as_deref() == Some(id)) {
                    return None;
                }
                let savings = b.open_accounts().find(|a| a.kind == account_types::SAVINGS).map(|a| a.id.clone());
                Some((
                    r.name.clone(),
                    Goal {
                        kind: goal_kinds::BILL.to_owned(),
                        name: r.name.clone(),
                        target: r.amount,
                        target_date: Some(date_text(schedule::due(r))),
                        recurring_id: Some(r.id.clone()),
                        account_id: savings,
                        ..Goal::default()
                    },
                ))
            })
            .flatten()
        else {
            return;
        };
        if dialogs::choose(&self.frame, s::NEW_GOAL_TITLE, &s::offer_goal_question(&prefill.0), &s::OFFER_GOAL_CHOICES, 0, None) == Some(0) {
            self.new_goal(Some(prefill.1));
        }
    }

    // ----- goals -----

    pub fn new_goal_cmd(self: &Rc<Self>) {
        self.new_goal(None);
    }

    pub fn new_goal(self: &Rc<Self>, prefill: Option<Goal>) {
        let Some(b) = self.budget_copy() else { return };
        let Some(g) = forms::goal(&self.frame, &b, None, prefill.as_ref()) else { return };
        let (id, name) = (g.id.clone(), g.name.clone());
        let select = (self.area.get() == Area::Goals).then(|| id.clone());
        self.change(&s::undo_add_goal(&name), select, move |b| b.goals.push(g));
        if let Some(t) = self.with_budget(|b| b.find_goal(Some(&id)).map(|g| s::goal_added(b, g))).flatten() {
            say(&t);
        }
    }

    fn selected_goal_id(&self) -> Option<String> {
        match self.goal_selected()? {
            GoalTag::Goal(id) => Some(id),
            _ => None,
        }
    }

    /// Enter on Goals.
    pub fn edit_goal(self: &Rc<Self>) {
        let Some(id) = self.selected_goal_id() else { return };
        let Some(b) = self.budget_copy() else { return };
        let Some(g) = b.find_goal(Some(&id)).cloned() else { return };
        let Some(changed) = forms::goal(&self.frame, &b, Some(&g), None) else { return };
        let gid = id.clone();
        self.change(&s::undo_change_goal(&g.name), Some(id.clone()), move |b| {
            if let Some(x) = b.goals.iter_mut().find(|x| x.id == gid) {
                *x = changed;
            }
        });
        if let Some(t) = self.with_budget(|b| b.find_goal(Some(&id)).map(|g| format!("{} {}", s::goal_saved(&g.name), s::goal_progress(b, g)))).flatten() {
            say(&t);
        }
    }

    /// The goal after the selected one (or before it), to land on after ending it.
    fn neighbor_goal_id(&self) -> Option<String> {
        let i = self.list.selected_index()?;
        let tags = self.tags.borrow();
        let crate::Tags::Goals(g) = &*tags else { return None };
        let at = |k: usize| match g.get(k) {
            Some(GoalTag::Goal(id)) => Some(id.clone()),
            _ => None,
        };
        at(i + 1).or_else(|| i.checked_sub(1).and_then(at))
    }

    /// Delete on Goals.
    pub fn end_goal(self: &Rc<Self>) {
        let Some(id) = self.selected_goal_id() else { return };
        let Some(name) = self.with_budget(|b| b.find_goal(Some(&id)).map(|g| g.name.clone())).flatten() else { return };
        if !dialogs::yes_no(&self.frame, &s::end_goal_question(&name), false) {
            return;
        }
        let neighbor = self.neighbor_goal_id();
        self.change(&s::undo_end_goal(&name), neighbor, move |b| b.goals.retain(|g| g.id != id));
        say(&s::goal_ended(&name));
    }

    /// M on Goals: moves money between goals that share an account, or in or out of them.
    pub fn move_between_goals(self: &Rc<Self>) {
        let Some(b) = self.budget_copy() else { return };
        let row = self.goal_selected();
        let mut account_id = match &row {
            Some(GoalTag::Goal(id)) => b.find_goal(Some(id)).and_then(|g| g.account_id.clone()),
            Some(GoalTag::NotInAGoal(a)) => Some(a.clone()),
            _ => None,
        };
        let mut shared: Vec<Goal> = account_id.as_deref().map(|a| goals::shared_in(&b, a).into_iter().cloned().collect()).unwrap_or_default();
        if shared.is_empty() {
            // The first account that has shared goals.
            let Some(acc) = b.open_accounts().find(|a| !goals::shared_in(&b, &a.id).is_empty()) else {
                dialogs::info(&self.frame, s::NO_SHARED_GOALS);
                return;
            };
            account_id = Some(acc.id.clone());
            shared = goals::shared_in(&b, &acc.id).into_iter().cloned().collect();
        }
        let Some(account_id) = account_id else { return };
        let mut places = vec![s::NOT_IN_A_GOAL_PLACE.to_owned()];
        places.extend(shared.iter().map(|g| g.name.clone()));
        // With a goal selected, the usual move is new money into it.
        let to = match &row {
            Some(GoalTag::Goal(id)) => shared.iter().position(|g| &g.id == id).map_or(1, |i| i + 1),
            _ => 1,
        };
        let Some(acc) = b.find_account(Some(&account_id)).cloned() else { return };
        let have = |i: usize| if i == 0 { goals::not_in_a_goal(&b, &acc) } else { forms::goal_saved(&b, &shared[i - 1]) };
        let Some((from, to, amount)) = forms::move_money(&self.frame, s::MOVE_GOAL_TITLE, &places, 0, to, Decimal::ZERO, &have) else { return };
        let from_id = (from > 0).then(|| shared[from - 1].id.clone());
        let to_id = (to > 0).then(|| shared[to - 1].id.clone());
        let select = to_id.clone().or_else(|| from_id.clone());
        self.change(s::UNDO_MOVE_GOAL, select, move |b| {
            b.goal_moves.push(GoalMove { account_id: Some(account_id), from_goal_id: from_id, to_goal_id: to_id, amount, ..GoalMove::default() });
        });
        say(&s::goal_moved(amount, &places[from], &places[to]));
    }

    /// X: the goal calculator, starting from the selected goal on Goals.
    pub fn open_calculator(&self) {
        let Some(b) = self.budget_copy() else { return };
        let start = if self.area.get() == Area::Goals { self.selected_goal_id().and_then(|id| b.find_goal(Some(&id)).cloned()) } else { None };
        forms::calculator(&self.frame, &b, start.as_ref());
    }
}
