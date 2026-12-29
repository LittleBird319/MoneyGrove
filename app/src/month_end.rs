//! Leftovers at the end of the month: moving what's free, and what's left in the baskets, to a goal or to
//! savings, as in the C# Money Grove's EndOfMonthDialog.

use moneygrove_core::{
    end_of_month::{self, LeftoverFigures, LeftoverTarget},
    baskets, ledger, money, s,
};
use rust_decimal::Decimal;
use wxdragon::prelude::*;

use crate::{
    dialogs::{info, problem, start_at, Rows},
    sounds::{self, Sound},
    speech::say,
    App,
};

/// What the window says to do. None for a part means keep it where it is.
struct Answer {
    free: Option<(LeftoverTarget, Decimal)>,
    baskets: Option<(LeftoverTarget, Vec<(String, Decimal)>)>,
}

const KEEP: usize = 0;
const TO_GOAL: usize = 1;
const TO_SAVINGS: usize = 2;

fn eom_form(parent: &dyn WxWidget, b: &moneygrove_core::model::Budget, f: &LeftoverFigures) -> Option<Answer> {
    let mut options = vec![KEEP];
    if !f.goals.is_empty() {
        options.push(TO_GOAL);
    }
    if !f.savings_accounts.is_empty() {
        options.push(TO_SAVINGS);
    }
    let dialog = Dialog::builder(parent, &s::eom_title(&f.month)).build();
    let mut rows = Rows::new(dialog);
    rows.text(&s::eom_intro(&f.month));
    let free_section = f.free > Decimal::ZERO;
    if free_section || f.saved_on_bills > Decimal::ZERO {
        rows.text(&s::eom_free_text(f));
    }
    let choice = |baskets: bool| Choice::builder(&dialog).with_choices(options.iter().map(|o| s::eom_choice_name(*o, baskets).to_owned()).collect()).build();
    let goal_names: Vec<String> = f.goals.iter().map(|g| s::eom_goal_item(b, g)).collect();
    let savings_names: Vec<String> = f.savings_accounts.iter().map(|a| a.name.clone()).collect();
    let list = |names: &[String]| {
        let c = Choice::builder(&dialog).with_choices(names.to_vec()).build();
        if !names.is_empty() {
            c.set_selection(0);
        }
        c
    };

    // The money that's free to move.
    let what1 = choice(false);
    let goal1 = list(&goal_names);
    let savings1 = list(&savings_names);
    let amount1 = TextCtrl::builder(&dialog).with_value(&money::for_editing(f.free)).build();
    let (mut goal1_l, mut savings1_l, mut amount1_l) = (None, None, None);
    if free_section {
        rows.row(s::EOM_WHAT_LABEL, &what1);
        goal1_l = Some(rows.row(s::EOM_GOAL_LABEL, &goal1));
        savings1_l = Some(rows.row(s::EOM_SAVINGS_LABEL, &savings1));
        amount1_l = Some(rows.row(s::EOM_AMOUNT_LABEL, &amount1));
    } else {
        for w in [&what1 as &dyn WxWidget, &goal1, &savings1, &amount1] {
            w.show(false);
        }
    }
    what1.set_selection(0);

    // What's left in the baskets.
    let basket_section = !f.basket_leftovers.is_empty();
    let what2 = choice(true);
    let which = CheckListBox::builder(&dialog).with_size(Size::new(320, 110)).build();
    crate::own_voice::watch_checks(&which);
    let goal2 = list(&goal_names);
    let savings2 = list(&savings_names);
    let (mut which_l, mut goal2_l, mut savings2_l) = (None, None, None);
    if basket_section {
        rows.text(&s::eom_baskets_text(f));
        rows.row(s::EOM_BASKETS_WHAT_LABEL, &what2);
        for (i, (k, v)) in f.basket_leftovers.iter().enumerate() {
            which.append(&s::eom_basket_item(k, *v));
            which.check(i as u32, true);
        }
        which_l = Some(rows.row(s::EOM_WHICH_BASKETS_LABEL, &which));
        goal2_l = Some(rows.row(s::EOM_GOAL_LABEL2, &goal2));
        savings2_l = Some(rows.row(s::EOM_SAVINGS_LABEL2, &savings2));
    } else {
        for w in [&what2 as &dyn WxWidget, &which, &goal2, &savings2] {
            w.show(false);
        }
    }
    what2.set_selection(0);

    let opts = options.clone();
    let picked = move |c: &Choice| c.get_selection().map(|i| i as usize).and_then(|i| opts.get(i).copied()).unwrap_or(KEEP);
    let show = |l: &Option<StaticText>, w: &dyn WxWidget, on: bool| {
        if let Some(l) = l {
            l.show(on);
            w.show(on);
        }
    };
    let update = {
        let picked = picked.clone();
        move || {
            let (a, c) = (picked(&what1), picked(&what2));
            show(&goal1_l, &goal1, a == TO_GOAL);
            show(&savings1_l, &savings1, a == TO_SAVINGS);
            show(&amount1_l, &amount1, a != KEEP);
            show(&which_l, &which, c != KEEP);
            show(&goal2_l, &goal2, c == TO_GOAL);
            show(&savings2_l, &savings2, c == TO_SAVINGS);
            dialog.layout();
            dialog.fit();
        }
    };
    update();
    let u = update.clone();
    what1.on_selection_changed(move |_| u());
    let u = update.clone();
    what2.on_selection_changed(move |_| u());

    let (done, later) = wx_utils::build_ok_cancel_buttons(&dialog, s::EOM_DONE_BUTTON);
    later.set_label(s::EOM_LATER_BUTTON);
    rows.finish(done, later);
    if free_section { start_at(&what1) } else { start_at(&what2) }
    let target = |choice: usize, goal: &Choice, savings: &Choice| -> LeftoverTarget {
        let i = |c: &Choice| c.get_selection().map_or(0, |i| i as usize);
        if choice == TO_GOAL {
            LeftoverTarget::Goal(f.goals[i(goal).min(f.goals.len() - 1)].id.clone())
        } else {
            LeftoverTarget::Savings(f.savings_accounts[i(savings).min(f.savings_accounts.len() - 1)].id.clone())
        }
    };
    let answer = loop {
        if dialog.show_modal() != ID_OK {
            break None;
        }
        let c1 = if free_section { picked(&what1) } else { KEEP };
        let c2 = if basket_section { picked(&what2) } else { KEEP };
        let mut ans = Answer { free: None, baskets: None };
        if c1 != KEEP {
            let Some(a) = money::try_parse(&amount1.get_value()).filter(|a| *a > Decimal::ZERO) else {
                problem(&dialog, s::NEED_AMOUNT);
                amount1.set_focus();
                continue;
            };
            if a > f.free {
                problem(&dialog, &s::eom_too_much(f.free));
                amount1.set_focus();
                continue;
            }
            ans.free = Some((target(c1, &goal1, &savings1), a));
        }
        if c2 != KEEP {
            let chosen: Vec<(String, Decimal)> = f.basket_leftovers.iter().enumerate().filter(|(i, _)| which.is_checked(*i as u32)).map(|(_, kv)| kv.clone()).collect();
            if chosen.is_empty() {
                problem(&dialog, s::EOM_NO_BASKETS_CHECKED);
                which.set_focus();
                continue;
            }
            ans.baskets = Some((target(c2, &goal2, &savings2), chosen));
        }
        break Some(ans);
    };
    dialog.destroy();
    answer
}

impl App {
    /// Goals menu, or Enter on the Home screen's leftovers line.
    pub fn open_leftovers(&self) {
        let Some(b) = self.budget_copy() else { return };
        let month = end_of_month::offer_month(&b).unwrap_or_else(baskets::this_month);
        let f = end_of_month::figure(&b, &month);
        let Some(main) = f.main.clone() else {
            info(&self.frame, &s::nothing_left_over(&month));
            return;
        };
        if !f.has_targets() {
            info(&self.frame, s::NO_LEFTOVER_TARGETS);
            return;
        }
        if f.free <= Decimal::ZERO && f.basket_total() <= Decimal::ZERO {
            info(&self.frame, &s::nothing_left_over(&month));
            return;
        }
        let Some(ans) = eom_form(&self.frame, &b, &f) else { return };
        let mut parts: Vec<String> = Vec::new();
        if let Some((t, a)) = &ans.free {
            parts.push(s::eom_moved(*a, &s::eom_target_name(&b, t)));
        }
        let main_id = main.id.clone();
        let (m, memo) = (month.clone(), s::leftover_memo(&month));
        let result = std::rc::Rc::new(std::cell::Cell::new((Decimal::ZERO, Decimal::ZERO)));
        let r2 = result.clone();
        let basket_target = ans.baskets.as_ref().map(|(t, _)| s::eom_target_name(&b, t));
        self.change(&s::undo_leftovers(&month), None, move |b| {
            if let Some((t, a)) = &ans.free {
                end_of_month::move_to(b, &main_id, t, *a, &memo);
            }
            if let Some((t, chosen)) = &ans.baskets {
                r2.set(end_of_month::move_baskets(b, &main_id, &m, chosen, t, &memo));
            }
            b.settings.leftovers_done_month = Some(m);
        });
        let (moved, could_not) = result.get();
        if moved > Decimal::ZERO {
            parts.push(s::eom_baskets_moved(moved, &basket_target.unwrap_or_default()));
        }
        if could_not > Decimal::ZERO {
            parts.push(s::eom_could_not_move(could_not));
        }
        if parts.is_empty() {
            say(s::EOM_KEPT_ALL);
            return;
        }
        let total = self
            .with_budget(|b| b.find_account(Some(&main.id)).map(|a| s::total_said(&a.name, &money::balance(Some(a), ledger::total(b, a), true))))
            .flatten()
            .unwrap_or_default();
        sounds::play(Sound::Transfer);
        say(&format!("{} {total}", parts.join(" ")));
    }

    /// Delete on the Home screen's leftovers line: nothing moves this month, and it stops asking.
    pub fn skip_leftovers(&self) {
        let Some(month) = self.with_budget(end_of_month::offer_month).flatten() else { return };
        let m = month.clone();
        self.change(&s::undo_leftovers(&month), None, move |b| b.settings.leftovers_done_month = Some(m));
        say(&s::leftovers_skipped(&month));
    }
}
