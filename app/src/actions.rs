//! What Money Grove's commands do, as in the C# Money Grove: opening and saving budgets, accounts,
//! transactions, bills and income, and what it says.

use std::{
    collections::{HashMap, HashSet},
    path::Path,
    rc::Rc,
};

use moneygrove_core::{
    baskets, goals, interest, ledger, list_order,
    model::{date_text, Budget, Txn},
    money, pictures, practice, s, schedule,
    storage::{self, AppSettings},
    txn_editor::{self, TxnDraft, KIND_TRANSFER_IN, KIND_TRANSFER_OUT},
    views::{GoalTag, HomeKind},
};
use rust_decimal::Decimal;
use wxdragon::prelude::*;

use crate::{
    data_folder,
    dialogs::{self, TxnOutcome},
    sounds::{self, Sound},
    speech::{after_next, say},
    App, Area,
};

/// What a change might bring about, noted before it: goals reached, cards paid off.
pub struct Before {
    reached: HashSet<String>,
    owed: HashMap<String, Decimal>,
}

impl Before {
    pub fn of(b: &Budget) -> Self {
        Self {
            reached: goals::reached_ids(b),
            owed: b.open_accounts().filter(|a| a.is_credit()).map(|a| (a.id.clone(), ledger::total(b, a))).collect(),
        }
    }

    /// Goals reached, cards or loans paid off and trees grown since: their sounds and words, said after
    /// whatever is said next.
    pub fn celebrate(&self, b: &mut Budget, st: &AppSettings) {
        let newly: Vec<(String, String)> =
            b.goals.iter().filter(|g| !self.reached.contains(&g.id) && goals::is_reached(b, g)).map(|g| (g.account_id.clone().unwrap_or_default(), s::goal_reached_said(g))).collect();
        let bird = st.bird_name.as_deref();
        let paid_off: Vec<String> = b
            .open_accounts()
            .filter(|a| a.is_credit() && self.owed.get(&a.id).is_some_and(|o| *o < Decimal::ZERO) && ledger::total(b, a) >= Decimal::ZERO && ledger::worth_celebrating(b, a))
            .filter(|a| !newly.iter().any(|(acc, _)| *acc == a.id))
            .map(|a| s::paid_off_said(&a.name, bird, pictures::spoken() && !st.bird_off && !st.pictures_off))
            .collect();
        if !paid_off.is_empty() {
            after_next(Some(Sound::GoalReached), &paid_off.join(" "));
        }
        let grew = pictures::update_trees(b);
        if !newly.is_empty() {
            after_next(Some(Sound::GoalReached), &newly.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(" "));
        }
        if !grew.is_empty() {
            let words = if pictures::spoken() {
                grew.iter().filter_map(|id| b.find_account(Some(id))).map(|a| s::tree_grew(a, a.tree_stage)).collect::<Vec<_>>().join(" ")
            } else {
                String::new()
            };
            after_next(Some(Sound::LeafRustle), &words);
        }
    }
}

impl App {
    /// A sound, then words: all of them, only the ones the sound doesn't already say, or none, as chosen
    /// in Settings. When the sound won't be heard, everything is said.
    fn sound_and_words(&self, sound: Sound, echo: &str, info: &str, played: bool) {
        let heard = sounds::is_on(sound);
        if !played {
            sounds::play(sound);
        }
        let mode = if heard { self.settings.borrow().sound_words.clone().unwrap_or_else(|| s::SOUND_WORDS_ALL.to_owned()) } else { s::SOUND_WORDS_ALL.to_owned() };
        let text = if mode == s::SOUND_WORDS_NONE {
            String::new()
        } else if mode == s::SOUND_WORDS_BRIEF {
            info.to_owned()
        } else {
            format!("{echo} {info}")
        };
        say(text.trim());
    }

    // ----- budgets -----

    pub fn new_budget(self: &Rc<Self>) {
        let folder = data_folder(&self.settings.borrow());
        let Some(path) = dialogs::file(&self.frame, s::NEW_BUDGET_TITLE, &folder, s::DEFAULT_BUDGET_FILE_NAME, true) else { return };
        let name = Path::new(&path).file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let mut b = Budget { name, ..Budget::default() };
        b.fix_up();
        if let Err(e) = storage::save_budget(Path::new(&path), &b, None) {
            dialogs::problem(&self.frame, &s::save_failed(&e.to_string()));
            return;
        }
        if self.open_budget(&path, false) {
            // Setup says how it ended, so nothing is said over it first.
            self.ask_setup_now_or_later();
        }
    }

    pub fn open_budget_dialog(self: &Rc<Self>) {
        let folder = data_folder(&self.settings.borrow());
        if let Some(path) = dialogs::file(&self.frame, s::OPEN_BUDGET_TITLE, &folder, "", false) {
            self.open_budget(&path, true);
        }
    }

    pub fn save_and_backup(&self) {
        let (ok, problem) = {
            let mut session = self.session.borrow_mut();
            let Some(s) = session.as_mut() else { return };
            let ok = s.save_with_backup();
            (ok, s.last_error.clone())
        };
        self.garden.set_trouble(self, !ok);
        if ok {
            self.garden.settle(self);
            self.sound_and_words(Sound::Saved, s::SAVED_AND_BACKED_UP, "", false);
        } else {
            sounds::play(Sound::SaveFailed);
            dialogs::problem(&self.frame, &problem.unwrap_or_default());
        }
    }

    pub fn open_practice(self: &Rc<Self>) {
        let path = practice::file_path();
        let path = if path.exists() {
            match dialogs::choose(&self.frame, s::PRACTICE_TITLE, s::PRACTICE_AGAIN_QUESTION, &s::PRACTICE_AGAIN_CHOICES, 0, None) {
                None => return,
                Some(1) => self.make_practice(),
                Some(_) => Some(path),
            }
        } else {
            self.make_practice()
        };
        let Some(path) = path else { return };
        if let Some(current) = self.with_budget(|b| b.is_practice).filter(|p| !p).and(self.session.borrow().as_ref().map(|s| s.path.to_string_lossy().into_owned())) {
            *self.before_practice.borrow_mut() = Some(current);
        }
        self.open_budget(&path.to_string_lossy(), true);
    }

    fn make_practice(&self) -> Option<std::path::PathBuf> {
        match practice::create_fresh() {
            Ok(p) => Some(p),
            Err(e) => {
                dialogs::problem(&self.frame, &s::save_failed(&e.to_string()));
                None
            }
        }
    }

    pub fn restart_practice(self: &Rc<Self>) {
        if !dialogs::yes_no(&self.frame, s::PRACTICE_RESTART_QUESTION, true) {
            return;
        }
        self.drop_session();
        if let Some(p) = self.make_practice() {
            self.open_budget(&p.to_string_lossy(), true);
        }
    }

    fn drop_session(&self) {
        if let Some(mut s) = self.session.borrow_mut().take() {
            s.save();
        }
    }

    pub fn leave_practice(self: &Rc<Self>) {
        self.drop_session();
        let back = self.before_practice.borrow_mut().take().or_else(|| self.settings.borrow().last_budget.clone());
        if let Some(back) = back.filter(|b| Path::new(b).exists())
            && self.open_budget(&back, false)
        {
            let name = self.with_budget(|b| b.name.clone()).unwrap_or_default();
            say(&s::practice_left_to(&name));
            return;
        }
        self.show_home(None, false);
        say(s::PRACTICE_LEFT);
    }

    pub fn close_budget(&self) {
        let problem = {
            let mut session = self.session.borrow_mut();
            let Some(s) = session.as_mut() else { return };
            (!s.save_with_backup()).then(|| s.last_error.clone()).flatten()
        };
        if let Some(p) = problem {
            dialogs::problem(&self.frame, &p);
        }
        self.release_shared();
        *self.session.borrow_mut() = None;
        self.show_home(None, false);
        say(s::BUDGET_CLOSED);
    }

    pub fn undo(&self) {
        self.undo_or_redo(true);
    }

    pub fn redo(&self) {
        self.undo_or_redo(false);
    }

    /// Undo puts the budget back as it was, but days already noticed stay noticed, so what arrived today
    /// isn't announced again.
    fn undo_or_redo(&self, undo: bool) {
        let what = {
            let mut session = self.session.borrow_mut();
            let Some(s) = session.as_mut() else { return };
            let checked = s.budget.settings.arrivals_checked_through.clone();
            let what = if undo { s.undo() } else { s.redo() };
            if let Some(c) = checked.filter(|c| !c.is_empty()) {
                let now = s.budget.settings.arrivals_checked_through.clone().unwrap_or_default();
                if now.is_empty() || now < c {
                    s.budget.settings.arrivals_checked_through = Some(c);
                    s.save();
                }
            }
            what
        };
        self.refresh();
        if let Some(w) = what {
            say(&if undo { s::undid(&w) } else { s::redid(&w) });
        }
    }

    // ----- Home -----

    pub fn open_selected(self: &Rc<Self>) {
        // Nothing chosen yet (just opened): the first row.
        if self.list.selected_index().is_none() && self.list.len() > 0 {
            self.list.select_index(0);
        }
        let Some(e) = self.home_selected() else {
            tracing::debug!("open: no row chosen");
            return;
        };
        tracing::debug!("open {:?}", e.kind);
        let id = e.id.clone();
        match e.kind {
            HomeKind::Account | HomeKind::Attention => {
                if let Some(id) = id {
                    self.show_account(&id, None);
                }
            }
            HomeKind::Bill => self.show_bills(id.as_deref()),
            HomeKind::BillsNote => self.show_bills(None),
            HomeKind::Basket => self.show_baskets(id.as_deref(), baskets::this_month()),
            HomeKind::AddAccount => self.add_account_ask(),
            HomeKind::OpenRecent => {
                if let Some(p) = id {
                    self.open_budget(&p, true);
                }
            }
            HomeKind::NewBudget => self.new_budget(),
            HomeKind::Practice => self.open_practice(),
            HomeKind::LeavePractice => self.leave_practice(),
            HomeKind::OpenOther => self.open_budget_dialog(),
            HomeKind::Leftovers => self.open_leftovers(),
            HomeKind::ImportQuestion => {
                if let Some(q) = id {
                    self.answer_import_question(&q);
                }
            }
            HomeKind::RunSetup => self.run_setup_assistant(),
            HomeKind::Info => say(&self.list.selected_text().unwrap_or_default()),
        }
    }

    pub fn back_home(&self) {
        let from = (self.area.get() == Area::Account).then(|| self.account_id.borrow().clone()).flatten();
        self.show_home(from.as_deref(), false);
    }

    // ----- accounts -----

    pub fn add_account(self: &Rc<Self>) {
        let Some(a) = dialogs::account(&self.frame, s::ADD_ACCOUNT_TITLE, None, true) else { return };
        let (id, name, start) = (a.id.clone(), a.name.clone(), money::balance(Some(&a), a.starting_balance, true));
        self.change(&s::undo_add_account(&name), Some(id), |b| b.accounts.push(a));
        say(&s::account_added(&name, &start));
    }

    pub fn edit_account(self: &Rc<Self>) {
        let Some(id) = self.context_account(false) else { return };
        let Some(current) = self.with_budget(|b| b.find_account(Some(&id)).cloned()).flatten() else { return };
        let Some(changed) = dialogs::account(&self.frame, &s::edit_account_title(&current.name), Some(&current), false) else { return };
        let name = changed.name.clone();
        self.change(&s::undo_edit_account(&current.name), None, |b| {
            if let Some(a) = b.find_account_mut(&id) {
                *a = changed;
            }
        });
        say(&s::account_saved(&name));
    }

    pub fn close_account(self: &Rc<Self>) {
        let Some(id) = self.context_account(false) else { return };
        let Some((name, total, has_others)) = self.with_budget(|b| {
            let a = b.find_account(Some(&id))?;
            Some((a.name.clone(), ledger::total(b, a), b.open_accounts().any(|x| x.id != id)))
        }).flatten() else { return };
        let title = s::close_account_title(&name);
        if !total.is_zero() {
            let mut choices = Vec::new();
            if has_others {
                choices.push(s::CLOSE_MOVE_IT);
            }
            choices.push(s::CLOSE_RECORD_WITHDRAWN);
            choices.push(s::CLOSE_ANYWAY);
            let question = self.with_budget(|b| b.find_account(Some(&id)).map(|a| s::close_money_left(a, total))).flatten().unwrap_or_default();
            let Some(i) = dialogs::choose(&self.frame, &title, &question, &choices, 0, None) else { return };
            match choices[i] {
                c if c == s::CLOSE_MOVE_IT => {
                    let draft = TxnDraft {
                        kind: if total > Decimal::ZERO { KIND_TRANSFER_OUT } else { KIND_TRANSFER_IN }.to_owned(),
                        amount: total.abs(),
                        memo: s::CLOSING_MEMO.to_owned(),
                        ..TxnDraft::default()
                    };
                    if !self.edit_transaction_loop(&id, None, Some(draft)) {
                        return;
                    }
                }
                c if c == s::CLOSE_RECORD_WITHDRAWN => {
                    let aid = id.clone();
                    self.change(s::UNDO_RECORD_WITHDRAWN, None, move |b| {
                        let mut t = Txn {
                            account_id: Some(aid),
                            amount: -total,
                            kind: if total > Decimal::ZERO { moneygrove_core::model::txn_kinds::MONEY_OUT } else { moneygrove_core::model::txn_kinds::MONEY_IN }.to_owned(),
                            payee: s::CLOSING_PAYEE.to_owned(),
                            cleared: true,
                            cleared_on: Some(date_text(schedule::today())),
                            ..Txn::default()
                        };
                        t.date = date_text(schedule::today());
                        b.transactions.push(t);
                    });
                }
                _ => {}
            }
        }
        let waiting = self.with_budget(|b| b.find_account(Some(&id)).map(|a| ledger::uncleared_count(b, a))).flatten().unwrap_or(0);
        if waiting > 0 {
            let Some(i) = dialogs::choose(&self.frame, &title, &s::close_uncleared(waiting), &[s::CLOSE_CLEAR_ALL, s::CLOSE_LEAVE_UNCLEARED], 1, None) else { return };
            if i == 0 {
                sounds::play(Sound::Cleared);
                let aid = id.clone();
                self.change(s::UNDO_CLEAR_ALL, None, move |b| {
                    let today = date_text(schedule::today());
                    for t in b.transactions.iter_mut().filter(|t| t.in_account(&aid) && !t.cleared) {
                        t.cleared = true;
                        t.cleared_on = Some(today.clone());
                    }
                });
            }
        }
        // Bills, income and transfers that use this account.
        let recs: Vec<String> = self.with_budget(|b| b.recurring.iter().filter(|r| r.account_id.as_deref() == Some(&id) || r.to_account_id.as_deref() == Some(&id)).map(|r| r.id.clone()).collect()).unwrap_or_default();
        for rid in recs {
            let Some((question, others)) = self.with_budget(|b| {
                let r = b.find_recurring(Some(&rid))?;
                let other_end = if r.account_id.as_deref() == Some(&id) { r.to_account_id.clone() } else { r.account_id.clone() };
                let others: Vec<(String, String)> = b.open_accounts().filter(|x| x.id != id && Some(&x.id) != other_end.as_ref()).map(|x| (x.id.clone(), x.name.clone())).collect();
                Some((s::close_rec_question(r, &name), others))
            }).flatten() else { continue };
            let mut options = vec![s::CLOSE_REC_PAUSE];
            if !others.is_empty() {
                options.push(s::CLOSE_REC_OTHER);
            }
            options.push(s::CLOSE_REC_END);
            let Some(pick) = dialogs::choose(&self.frame, &title, &question, &options, 0, None) else { return };
            let r2 = rid.clone();
            match options[pick] {
                c if c == s::CLOSE_REC_PAUSE => self.change(s::UNDO_PAUSE, None, move |b| {
                    if let Some(r) = b.find_recurring_mut(&r2) {
                        r.paused = true;
                    }
                }),
                c if c == s::CLOSE_REC_END => self.change(s::UNDO_END_REC, None, move |b| b.recurring.retain(|r| r.id != r2)),
                _ => {
                    let rec_name = self.with_budget(|b| b.find_recurring(Some(&rid)).map(|r| r.name.clone())).flatten().unwrap_or_default();
                    let names: Vec<&str> = others.iter().map(|(_, n)| n.as_str()).collect();
                    match dialogs::choose(&self.frame, &title, &s::which_account_for(&rec_name), &names, 0, None) {
                        None => self.change(s::UNDO_PAUSE, None, move |b| {
                            if let Some(r) = b.find_recurring_mut(&r2) {
                                r.paused = true;
                            }
                        }),
                        Some(w) => {
                            let (new_id, old_id) = (others[w].0.clone(), id.clone());
                            self.change(s::UNDO_REC_ACCOUNT, None, move |b| {
                                if let Some(r) = b.find_recurring_mut(&r2) {
                                    if r.account_id.as_deref() == Some(&old_id) {
                                        r.account_id = Some(new_id);
                                    } else {
                                        r.to_account_id = Some(new_id);
                                    }
                                }
                            });
                        }
                    }
                }
            }
        }
        let aid = id.clone();
        self.change(&s::undo_close_account(&name), None, move |b| {
            if let Some(a) = b.find_account_mut(&aid) {
                a.closed = true;
            }
        });
        self.show_home(None, false);
        say(&s::account_closed(&name));
    }

    pub fn closed_accounts(self: &Rc<Self>) {
        let closed: Vec<(String, String)> = self.with_budget(|b| b.accounts.iter().filter(|a| a.closed).map(|a| (a.id.clone(), a.name.clone())).collect()).unwrap_or_default();
        if closed.is_empty() {
            dialogs::info(&self.frame, s::NO_CLOSED_ACCOUNTS);
            return;
        }
        let names: Vec<&str> = closed.iter().map(|(_, n)| n.as_str()).collect();
        let Some(i) = dialogs::choose(&self.frame, s::CLOSED_ACCOUNTS_TITLE, s::CLOSED_ACCOUNTS_QUESTION, &names, 0, Some(s::REOPEN_BUTTON)) else { return };
        let (id, name) = closed[i].clone();
        let aid = id.clone();
        self.change(&s::undo_reopen(&name), None, move |b| {
            if let Some(a) = b.find_account_mut(&aid) {
                a.closed = false;
            }
        });
        self.show_home(Some(&id), false);
        say(&s::account_reopened(&name));
    }

    pub fn delete_account(self: &Rc<Self>) {
        let id = match self.context_account(false) {
            Some(id) => id,
            None => {
                let mut all: Vec<(String, String, bool)> = self.with_budget(|b| b.accounts.iter().map(|a| (a.id.clone(), a.name.clone(), a.closed)).collect()).unwrap_or_default();
                all.sort_by_key(|a| a.2);
                let names: Vec<String> = all.iter().map(|(_, n, c)| if *c { s::closed_name(n) } else { n.clone() }).collect();
                let refs: Vec<&str> = names.iter().map(String::as_str).collect();
                let Some(i) = dialogs::choose(&self.frame, s::DELETE_ACCOUNT_TITLE, s::DELETE_WHICH_ACCOUNT, &refs, 0, None) else { return };
                all[i].0.clone()
            }
        };
        let Some((name, question)) = self.with_budget(|b| {
            let a = b.find_account(Some(&id))?;
            let sum = list_order::delete_summary(b, &id);
            Some((a.name.clone(), s::delete_account_question(&a.name, sum.transactions, sum.recurring, sum.goals, sum.transfers, a.closed)))
        }).flatten() else { return };
        if !dialogs::yes_no(&self.frame, &question, false) {
            return;
        }
        let aid = id.clone();
        self.change(&s::undo_delete_account(&name), None, move |b| list_order::delete_account(b, &aid));
        self.show_home(None, false);
        say(&s::account_deleted(&name));
    }

    // ----- transactions -----

    pub fn new_transaction(self: &Rc<Self>) {
        let id = self.context_account(true).or_else(|| self.ask_which_account(s::WHICH_ACCOUNT_QUESTION));
        if let Some(id) = id {
            self.edit_transaction_loop(&id, None, None);
        }
    }

    fn ask_which_account(&self, question: &str) -> Option<String> {
        let open: Vec<(String, String)> = self.with_budget(|b| b.open_accounts().map(|a| (a.id.clone(), a.name.clone())).collect()).unwrap_or_default();
        match open.len() {
            0 => None,
            1 => Some(open[0].0.clone()),
            _ => {
                let names: Vec<&str> = open.iter().map(|(_, n)| n.as_str()).collect();
                dialogs::choose(&self.frame, dialogs::APP, question, &names, 0, None).map(|i| open[i].0.clone())
            }
        }
    }

    pub fn edit_transaction(self: &Rc<Self>) {
        let (Some(t), Some(a)) = (self.selected_id(), self.account_id.borrow().clone()) else { return };
        self.edit_transaction_loop(&a, Some(&t), None);
    }

    /// Shows the transaction form until it's saved or cancelled, with "move money from another account
    /// first" along the way. True when saved.
    pub fn edit_transaction_loop(self: &Rc<Self>, account_id: &str, existing_id: Option<&str>, draft: Option<TxnDraft>) -> bool {
        let mut draft = draft;
        let d = loop {
            let Some(b) = self.budget_copy() else { return false };
            match dialogs::transaction(&self.frame, &b, account_id, existing_id, draft.take(), existing_id.is_none()) {
                TxnOutcome::Cancelled => return false,
                TxnOutcome::Saved { draft, .. } => break draft,
                TxnOutcome::MoveMoney(d) => {
                    // Money is short in the account the money leaves: bring some in, then back to this form.
                    let short = if d.kind == KIND_TRANSFER_IN { d.other_account_id.clone().unwrap_or_default() } else { account_id.to_owned() };
                    let shortfall = txn_editor::check(&b, account_id, &d, b.find_txn(existing_id)).map_or(Decimal::ZERO, |i| (i.shortfall * Decimal::from(100)).ceil() / Decimal::from(100));
                    let donor = b
                        .open_accounts()
                        .find(|x| x.id != short && Some(&x.id) != d.other_account_id.as_ref())
                        .or_else(|| b.open_accounts().find(|x| x.id != short))
                        .map(|x| x.id.clone());
                    draft = Some(d);
                    let Some(donor) = donor else {
                        dialogs::info(&self.frame, s::NO_OTHER_ACCOUNTS);
                        continue;
                    };
                    let mv = TxnDraft { kind: KIND_TRANSFER_IN.to_owned(), amount: shortfall, other_account_id: Some(donor), ..TxnDraft::default() };
                    self.edit_transaction_loop(&short, None, Some(mv));
                }
            }
        };
        // New money into or out of a savings account that holds goals: which goal is it for?
        let (mut goal_here, mut goal_there) = (None, None);
        if existing_id.is_none() {
            goal_here = self.ask_which_goal(Some(account_id), d.signed() > Decimal::ZERO, None);
            if d.is_transfer() {
                goal_there = self.ask_which_goal(d.other_account_id.as_deref(), d.signed() < Decimal::ZERO, None);
            }
        }
        let (was_cleared, partner_account) = self
            .with_budget(|b| {
                let e = b.find_txn(existing_id);
                let partner = e.and_then(|t| b.find_txn(t.link_id.as_deref())).filter(|_| e.is_some_and(Txn::is_transfer));
                (e.is_some_and(|t| t.cleared), partner.map(|p| b.find_account(p.account_id.as_deref()).map(|a| a.name.clone()).unwrap_or_default()))
            })
            .unwrap_or((false, None));
        let both = match partner_account {
            Some(other) => dialogs::yes_no(&self.frame, &s::change_both_sides(&other), true),
            None => true,
        };
        let mut saved_id = String::new();
        let on_account = self.area.get() == Area::Account;
        {
            let d = d.clone();
            let aid = account_id.to_owned();
            let eid = existing_id.map(str::to_owned);
            let saved = &mut saved_id;
            self.change(if existing_id.is_none() { s::UNDO_ADD_TXN } else { s::UNDO_EDIT_TXN }, None, |b| {
                *saved = txn_editor::apply(b, &aid, &d, eid.as_deref(), both);
                let link = b.find_txn(Some(saved)).and_then(|t| t.link_id.clone());
                if let Some(g) = goal_here
                    && let Some(t) = b.find_txn_mut(saved)
                {
                    t.goal_id = (!g.is_empty()).then_some(g);
                }
                if let Some(g) = goal_there
                    && let Some(other) = link
                    && let Some(t) = b.find_txn_mut(&other)
                {
                    t.goal_id = (!g.is_empty()).then_some(g);
                }
            });
        }
        if saved_id.is_empty() {
            return false;
        }
        *self.select_after.borrow_mut() = Some(if on_account { saved_id.clone() } else { account_id.to_owned() });
        self.refresh();
        let said = self
            .with_budget(|b| {
                let acc = b.find_account(Some(account_id))?;
                let total = ledger::total(b, acc);
                let mut said = s::txn_saved_info(&acc.name, &money::balance(Some(acc), total, true));
                if let Some(t) = b.find_txn(Some(&saved_id))
                    && !ledger::has_happened(t)
                {
                    said = format!("{} {said}", s::saved_for_later(t.when()));
                }
                said.push_str(&s::projected_said(acc, ledger::projected(b, acc), ledger::last_later(b, acc), total));
                said.push_str(&interest_split(b, &saved_id));
                Some(said)
            })
            .flatten()
            .unwrap_or_default();
        let mut said = said;
        if existing_id.is_none() && !d.is_transfer() && d.signed() < Decimal::ZERO && !d.category.trim().is_empty() {
            let cover = self.cover_shortfall(&baskets::top_level(&d.category), &baskets::month_key(d.date), true);
            if !cover.is_empty() {
                said = format!("{said} {cover}");
            }
        }
        let said = self
            .with_budget(|b| {
                let mut said = said.clone();
                if !d.is_transfer() && baskets::uses_plans(b) && !d.category.trim().is_empty() && baskets::month_key(d.date) == baskets::this_month() {
                    let basket = baskets::top_level(&d.category);
                    let over = baskets::shortfall(b, &basket, &baskets::this_month());
                    if over > Decimal::ZERO && baskets::has_plan(b, &basket, &baskets::this_month()) {
                        said.push(' ');
                        said.push_str(&s::now_over_plan(&basket, over));
                    }
                }
                Some(said)
            })
            .flatten()
            .unwrap_or_default();
        // Saved as already cleared: the water drop first (it played as the window closed).
        if existing_id.is_none() {
            self.garden.bird_for(self, &saved_id);
            if d.signed() < Decimal::ZERO && !d.is_transfer() && d.kind != moneygrove_core::txn_editor::KIND_REFUND {
                sounds::play(Sound::FruitPluck);
            }
            self.sound_and_words(dialogs::sound_for(&d), &s::txn_saved_echo(true), &said, d.sound_played);
        } else {
            if d.cleared && !was_cleared && !d.sound_played {
                sounds::play(Sound::Cleared);
            }
            say(&format!("{} {said}", s::txn_saved_echo(false)));
        }
        if d.repeats {
            self.make_repeat_from(&saved_id);
        } else if d.open_repeat {
            self.open_repeat_of(&saved_id);
        }
        true
    }

    pub fn toggle_cleared(&self) {
        let Some(id) = self.selected_id() else { return };
        let Some((cleared, happened, when)) = self.with_budget(|b| b.find_txn(Some(&id)).map(|t| (t.cleared, ledger::has_happened(t), t.when()))).flatten() else { return };
        let now_cleared = !cleared;
        if now_cleared && !happened {
            say(&s::cant_clear_later(when));
            return;
        }
        if now_cleared {
            sounds::play(Sound::Cleared);
        }
        let tid = id.clone();
        self.change(if now_cleared { s::UNDO_CLEAR } else { s::UNDO_UNCLEAR }, None, move |b| {
            if let Some(t) = b.find_txn_mut(&tid) {
                t.cleared = now_cleared;
                t.cleared_on = now_cleared.then(|| date_text(schedule::today()));
                t.changed_at = Some(moneygrove_core::model::stamp());
            }
        });
        let info = self
            .with_budget(|b| self.account_id.borrow().as_deref().and_then(|a| b.find_account(Some(a))).map(|a| s::cleared_balance_info("", &money::balance(Some(a), ledger::cleared(b, a), true))))
            .flatten()
            .unwrap_or_default();
        if now_cleared {
            self.sound_and_words(Sound::Cleared, &s::cleared_echo(true), &info, true);
        } else {
            say(&format!("{} {info}", s::cleared_echo(false)));
        }
    }

    pub fn delete_transaction(&self) {
        let Some(id) = self.selected_id() else { return };
        let partner = self
            .with_budget(|b| {
                let t = b.find_txn(Some(&id))?;
                let p = b.find_txn(t.link_id.as_deref()).filter(|_| t.is_transfer())?;
                Some(b.find_account(p.account_id.as_deref()).map(|a| a.name.clone()).unwrap_or_default())
            })
            .flatten();
        let both = match partner {
            Some(other) => dialogs::yes_no(&self.frame, &s::delete_both_sides(&other), true),
            None => true,
        };
        let neighbor = self.neighbor_id();
        let tid = id.clone();
        self.change(s::UNDO_DELETE_TXN, neighbor, move |b| ledger::remove_txn(b, &tid, both));
        let left = self
            .with_budget(|b| self.account_id.borrow().as_deref().and_then(|a| b.find_account(Some(a))).map(|a| money::balance(Some(a), ledger::total(b, a), true)))
            .flatten()
            .unwrap_or_default();
        say(&s::deleted(&left));
    }

    pub fn speak_details(&self) {
        let text = self.with_budget(|b| match self.area.get() {
            Area::Baskets => {
                let month = self.month.borrow().clone();
                match self.selected_id() {
                    Some(basket) => s::basket_details(b, &basket, &month),
                    None if baskets::style(b) == moneygrove_core::model::budget_styles::BASKETS => {
                        format!("{}.", s::not_in_basket_row(baskets::not_in_a_basket(b, &month), 1, baskets::ripening_total(b, &month))[0])
                    }
                    None => s::undecided_or_tracking(&baskets::style(b)),
                }
            }
            Area::Goals => match self.goal_selected() {
                Some(GoalTag::Goal(id)) => b.find_goal(Some(&id)).map(|g| s::goal_details(b, g)).unwrap_or_default(),
                Some(GoalTag::NotInAGoal(id)) => b.find_account(Some(&id)).map(|a| s::not_in_goal_details(a, goals::not_in_a_goal(b, a))).unwrap_or_default(),
                _ => s::NO_GOALS_YET.to_owned(),
            },
            Area::Bills => match b.find_recurring(self.selected_id().as_deref()) {
                Some(r) => s::rec_details(b, r),
                None => s::NO_BILLS_YET.to_owned(),
            },
            Area::Account => {
                let Some(a) = self.account_id.borrow().as_deref().and_then(|id| b.find_account(Some(id))) else { return String::new() };
                let Some(t) = b.find_txn(self.selected_id().as_deref()) else { return s::NO_TRANSACTIONS_YET.to_owned() };
                let mut running = a.starting_balance;
                for x in ledger::in_order(b, a) {
                    running += x.amount;
                    if x.id == t.id {
                        break;
                    }
                }
                s::txn_details(t, &money::balance(Some(a), running, true))
            }
            _ => {
                if let Some(r) = self.home_selected().filter(|e| e.kind == HomeKind::Bill).and_then(|e| b.find_recurring(e.id.as_deref())) {
                    return s::rec_details(b, r);
                }
                match self.context_account(false).and_then(|id| b.find_account(Some(&id))) {
                    Some(a) => s::account_details(a, &ledger::account_summary(b, a), ledger::uncleared_count(b, a)),
                    None => self.list.selected_text().unwrap_or_default(),
                }
            }
        });
        if let Some(t) = text {
            say(&t);
        }
    }

    // ----- bills and income -----

    pub fn mark_paid(self: &Rc<Self>) {
        let Some(id) = self.context_recurring() else {
            say(s::CHOOSE_BILL_FIRST);
            return;
        };
        // Pressed again for one just paid: take the payment back.
        let back = self.with_budget(|b| b.find_recurring(Some(&id)).and_then(|r| schedule::payment_to_take_back(b, r)).map(|t| t.id.clone())).flatten();
        if let Some(txn) = back {
            let rid = id.clone();
            self.change(s::UNDO_TAKE_BACK, Some(id.clone()), move |b| schedule::take_back(b, &rid, &txn));
            let said = self.with_budget(|b| {
                let r = b.find_recurring(Some(&id))?;
                let a = b.find_account(r.account_id.as_deref());
                Some(s::taken_back(r, a.map_or("", |a| a.name.as_str()), &a.map(|a| money::balance(Some(a), ledger::total(b, a), true)).unwrap_or_default()))
            });
            say(&said.flatten().unwrap_or_default());
            return;
        }
        let Some(b) = self.budget_copy() else { return };
        let Some(r) = b.find_recurring(Some(&id)) else { return };
        let acc = b.find_account(r.account_id.as_deref()).filter(|a| !a.closed);
        let to_ok = !r.is_transfer() || b.find_account(r.to_account_id.as_deref()).is_some_and(|a| !a.closed);
        let Some(acc) = acc.filter(|_| to_ok) else {
            dialogs::problem(&self.frame, &s::no_rec_account(&r.name));
            return;
        };
        let acc_id = acc.id.clone();
        let mut amount = r.next_amount();
        // A payment to a card or loan always asks: the amount, and how much went to interest.
        let debt = if r.is_transfer() { b.find_account(r.to_account_id.as_deref()).filter(|a| a.is_credit()) } else { None };
        let mut interest_amount = debt.map_or(Decimal::ZERO, |d| interest::suggested(&b, Some(d), schedule::today()));
        if r.amount_varies || debt.is_some() {
            let Some((a, i)) = self.ask_amount(&b, r, amount, debt.map(|d| d.id.as_str()), interest_amount) else { return };
            amount = a;
            interest_amount = i;
        }
        // A bill with a goal: offer to bring the saved money over to pay it.
        let mut said_first = String::new();
        let bill_goal = if r.is_income() { None } else { b.goals.iter().find(|g| g.recurring_id.as_deref() == Some(id.as_str()) && g.kind == moneygrove_core::model::goal_kinds::BILL) };
        let goal_acc = bill_goal.and_then(|g| b.find_account(g.account_id.as_deref()));
        if let (Some(g), Some(ga)) = (bill_goal, goal_acc)
            && !ga.closed
            && ga.id != acc_id
        {
            let in_goal = moneygrove_core::goals::saved(&b, g);
            if in_goal > Decimal::ZERO {
                let mv = in_goal.min(amount);
                let yes = s::pay_from_goal_yes(mv, &ga.name);
                let no = s::pay_from_goal_no(&acc.name);
                let Some(pick) = dialogs::choose(&self.frame, &s::amount_prompt_title(r), &s::pay_from_goal_question(g, in_goal, &ga.name, &acc.name), &[yes.as_str(), no.as_str()], 0, None) else { return };
                if pick == 0 {
                    let (gid, from, to) = (g.id.clone(), ga.id.clone(), acc_id.clone());
                    self.change(s::UNDO_MOVE_GOAL, None, move |b| {
                        let draft = TxnDraft { kind: moneygrove_core::txn_editor::KIND_TRANSFER_OUT.to_owned(), amount: mv, other_account_id: Some(to), memo: s::FROM_GOAL_MEMO.to_owned(), ..TxnDraft::default() };
                        let t = txn_editor::apply(b, &from, &draft, None, true);
                        let shared = b.find_goal(Some(&gid)).is_some_and(moneygrove_core::goals::is_shared);
                        if shared && let Some(x) = b.find_txn_mut(&t) {
                            x.goal_id = Some(gid);
                        }
                    });
                    said_first = format!("{} ", s::basket_moved_plain(mv, &ga.name, &acc.name));
                }
            }
        }
        // A repeating transfer into a savings account with goals: which goal does it go to?
        let transfer_goal = if r.is_transfer() { self.ask_which_goal(r.to_account_id.as_deref(), true, r.goal_id.as_deref()) } else { None };
        if !r.is_income() {
            // The same overdraw check as entering a transaction by hand.
            loop {
                let Some(b) = self.budget_copy() else { return };
                let Some(acc) = b.find_account(Some(&acc_id)) else { return };
                let Some(info) = ledger::check_overdraw(&b, acc, -amount, None, None) else { break };
                sounds::play(Sound::Overdraw);
                match dialogs::choose(&self.frame, s::OVERDRAW_TITLE, &s::overdraw_message(&b, &info), &s::OVERDRAW_CHOICES, s::OVERDRAW_DEFAULT, None) {
                    Some(0) => break,
                    Some(1) => {
                        let r = b.find_recurring(Some(&id)).expect("there");
                        let Some((a, i)) = self.ask_amount(&b, r, amount, debt.map(|d| d.id.as_str()), interest_amount) else { return };
                        amount = a;
                        interest_amount = i;
                    }
                    Some(2) => {
                        let to = b.find_recurring(Some(&id)).and_then(|r| r.to_account_id.clone());
                        let donor = b.open_accounts().find(|x| x.id != acc_id && Some(&x.id) != to.as_ref()).or_else(|| b.open_accounts().find(|x| x.id != acc_id)).map(|x| x.id.clone());
                        let Some(donor) = donor else {
                            dialogs::info(&self.frame, s::NO_OTHER_ACCOUNTS);
                            return;
                        };
                        let mv = TxnDraft { kind: KIND_TRANSFER_IN.to_owned(), amount: (info.shortfall * Decimal::from(100)).ceil() / Decimal::from(100), other_account_id: Some(donor), ..TxnDraft::default() };
                        self.edit_transaction_loop(&acc_id, None, Some(mv));
                    }
                    _ => return,
                }
            }
        }
        // The sound first, before the list changes and the screen reader starts reading it.
        let pay_sound = if r.is_income() { Sound::MoneyIn } else if r.is_transfer() { Sound::Transfer } else { Sound::MoneyOut };
        sounds::play(pay_sound);
        if !r.is_income() && !r.is_transfer() {
            sounds::play(Sound::FruitPluck);
        }
        let rid = id.clone();
        let mut paid_txn = String::new();
        {
            let paid = &mut paid_txn;
            self.change(s::UNDO_MARK_PAID, Some(id.clone()), |b| {
                let t = schedule::mark_paid(b, &rid, amount, schedule::today(), None);
                if interest_amount > Decimal::ZERO {
                    interest::add_to(b, &t, interest_amount);
                }
                if let Some(g) = transfer_goal {
                    let goal = (!g.is_empty()).then_some(g);
                    if let Some(partner) = b.find_txn(Some(&t)).and_then(|x| x.link_id.clone())
                        && let Some(p) = b.find_txn_mut(&partner)
                    {
                        p.goal_id = goal.clone();
                    }
                    if let Some(rec) = b.find_recurring_mut(&rid) {
                        rec.goal_id = goal;
                    }
                }
                // The goal for this bill starts over for the next one.
                let due = b.find_recurring(Some(&rid)).map(|r| (date_text(schedule::due(r)), r.amount));
                if let Some((due, target)) = due {
                    for g in b.goals.iter_mut().filter(|g| g.recurring_id.as_deref() == Some(&rid) && g.kind == moneygrove_core::model::goal_kinds::BILL) {
                        g.target_date = Some(due.clone());
                        g.target = target;
                    }
                }
                *paid = t;
            });
        }
        let category = self.with_budget(|b| b.find_recurring(Some(&id)).filter(|r| r.is_bill() && !r.category.trim().is_empty()).map(|r| r.category.clone())).flatten();
        let covered = category.map(|c| self.cover_shortfall(&baskets::top_level(&c), &baskets::this_month(), true)).unwrap_or_default();
        let said = self.with_budget(|b| {
            let r = b.find_recurring(Some(&id))?;
            let a = b.find_account(Some(&acc_id))?;
            let covered = if covered.is_empty() { String::new() } else { format!(" {covered}") };
            Some((
                s::marked_paid_echo(r, amount),
                format!("{said_first}{}{covered}{}", s::marked_paid_info(r, &a.name, &money::balance(Some(a), ledger::total(b, a), true)), interest_split(b, &paid_txn)),
            ))
        });
        if !paid_txn.is_empty() {
            self.garden.bird_for(self, &paid_txn);
        }
        if let Some(Some((echo, info))) = said {
            self.sound_and_words(pay_sound, &echo, &info, true);
        }
    }

    /// A small window with just the amount (and, paying a card or loan, how much went to interest).
    fn ask_amount(&self, b: &Budget, r: &moneygrove_core::model::Recurring, start: Decimal, debt: Option<&str>, interest_start: Decimal) -> Option<(Decimal, Decimal)> {
        let dialog = Dialog::builder(&self.frame, &s::amount_prompt_title(r)).build();
        let mut rows = dialogs::Rows::new(dialog);
        let amount = TextCtrl::builder(&dialog).with_value(&money::for_editing(start)).build();
        rows.row(s::AMOUNT_LABEL, &amount);
        let debt_acc = b.find_account(debt);
        let interest_box = debt_acc.map(|d| {
            let estimated = interest_start > Decimal::ZERO && interest_start == interest::suggested(b, Some(d), schedule::today());
            let i = TextCtrl::builder(&dialog).with_value(&if interest_start > Decimal::ZERO { money::for_editing(interest_start) } else { String::new() }).build();
            i.set_tooltip(&s::interest_box_help(d, interest::estimate(b, Some(d)), estimated));
            rows.row(s::INTEREST_BOX_LABEL, &i);
            i
        });
        let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, if r.is_income() { s::MARK_RECEIVED_BUTTON } else { s::MARK_PAID_BUTTON });
        rows.finish(ok, cancel);
        amount.set_focus();
        amount.select_all();
        let result = loop {
            if dialog.show_modal() != ID_OK {
                break None;
            }
            let Some(a) = money::try_parse(&amount.get_value()).filter(|a| !a.is_zero()) else {
                dialogs::problem(&dialog, s::NEED_AMOUNT);
                amount.set_focus();
                amount.select_all();
                continue;
            };
            let mut i = Decimal::ZERO;
            if let Some(ib) = interest_box {
                if let Some(p) = txn_editor::interest_problem(&ib.get_value(), a.abs()) {
                    dialogs::problem(&dialog, &p);
                    ib.set_focus();
                    ib.select_all();
                    continue;
                }
                i = money::try_parse(&ib.get_value()).filter(|i| *i > Decimal::ZERO).unwrap_or_default();
            }
            break Some((a, i));
        };
        dialog.destroy();
        result
    }

    /// On the bills screen, Space clears (or unclears) the selected one's last payment.
    pub fn toggle_bill_cleared(&self) {
        let Some(id) = self.selected_id() else { return };
        let Some((name, last)) = self.with_budget(|b| b.find_recurring(Some(&id)).map(|r| (r.name.clone(), schedule::last_payment(b, r).map(|t| (t.id.clone(), t.cleared, t.account_id.clone()))))).flatten() else { return };
        let Some((txn, was, account)) = last else {
            say(&s::no_payment_to_clear(&name));
            return;
        };
        let now_cleared = !was;
        if now_cleared {
            sounds::play(Sound::Cleared);
        }
        self.change(if now_cleared { s::UNDO_CLEAR } else { s::UNDO_UNCLEAR }, Some(id), move |b| {
            if let Some(t) = b.find_txn_mut(&txn) {
                t.cleared = now_cleared;
                t.cleared_on = now_cleared.then(|| date_text(schedule::today()));
                t.changed_at = Some(moneygrove_core::model::stamp());
            }
        });
        let info = self
            .with_budget(|b| match b.find_account(account.as_deref()) {
                Some(a) => s::cleared_balance_info(&a.name, &money::balance(Some(a), ledger::cleared(b, a), true)),
                None => s::cleared_balance_info("", ""),
            })
            .unwrap_or_default();
        if now_cleared {
            self.sound_and_words(Sound::Cleared, &s::payment_cleared_echo(&name, true), &info, true);
        } else {
            say(&format!("{} {info}", s::payment_cleared_echo(&name, false)));
        }
    }

    /// Ctrl+Shift+Up and Down on Home: an account up or down the list.
    pub fn move_account(&self, direction: i32) {
        let Some(id) = self.home_selected().and_then(|e| e.id) else { return };
        let mine = {
            let st = self.settings.borrow();
            st.account_sort.as_deref().unwrap_or(storage::account_sorts::MINE) == storage::account_sorts::MINE && !st.account_sort_reversed
        };
        if !mine {
            // Moving only means something in your own order: offer to switch to it.
            if !dialogs::yes_no(&self.frame, s::MOVE_NEEDS_MY_ORDER, true) {
                return;
            }
            let mut st = self.settings.borrow_mut();
            st.account_sort = Some(storage::account_sorts::MINE.to_owned());
            st.account_sort_reversed = false;
            storage::save_app_settings(&st);
        }
        let Some((name, at, count)) = self.with_budget(|b| {
            let open: Vec<&str> = b.open_accounts().map(|a| a.id.as_str()).collect();
            let at = open.iter().position(|x| *x == id)?;
            Some((b.find_account(Some(&id))?.name.clone(), at as i32, open.len()))
        }).flatten() else { return };
        let to = at + direction;
        if to < 0 || to as usize >= count {
            say(&if direction < 0 { s::account_already_first(&name) } else { s::account_already_last(&name) });
            return;
        }
        let aid = id.clone();
        self.change(&s::moved_account_undo(&name), Some(id), move |b| {
            list_order::move_account(b, &aid, direction);
        });
        say(&s::account_moved_said(&name, to as usize + 1, count));
    }

    pub fn skip_once(&self) {
        let Some(id) = self.context_recurring() else { return };
        let Some(was) = self.with_budget(|b| b.find_recurring(Some(&id)).map(schedule::due)).flatten() else { return };
        let rid = id.clone();
        self.change(s::UNDO_SKIP, Some(id.clone()), move |b| {
            if let Some(r) = b.find_recurring_mut(&rid) {
                schedule::advance(r);
            }
        });
        if let Some(t) = self.with_budget(|b| b.find_recurring(Some(&id)).map(|r| s::skipped(r, was))).flatten() {
            say(&t);
        }
    }

    pub fn postpone_once(&self) {
        let Some(id) = self.context_recurring() else { return };
        let Some((name, question, due)) = self.with_budget(|b| b.find_recurring(Some(&id)).map(|r| (r.name.clone(), s::postpone_question(r), schedule::due(r)))).flatten() else { return };
        let dialog = Dialog::builder(&self.frame, &s::edit_rec_title(&name)).build();
        let mut rows = dialogs::Rows::new(dialog);
        rows.text(&question);
        let picker = dialogs::DateBox::new(&dialog, due);
        rows.row(s::POSTPONE_DATE_LABEL, &picker.ctrl);
        let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, s::SAVE_BUTTON);
        rows.finish(ok, cancel);
        picker.ctrl.set_focus();
        let when = loop {
            if dialog.show_modal() != ID_OK {
                break None;
            }
            if picker.is_valid() {
                break Some(picker.value());
            }
            dialogs::problem(&dialog, &s::date_not_read(&picker.ctrl.get_value()));
            picker.ctrl.set_focus();
        };
        dialog.destroy();
        let Some(when) = when else { return };
        let rid = id.clone();
        self.change(s::UNDO_POSTPONE, Some(id.clone()), move |b| {
            if let Some(r) = b.find_recurring_mut(&rid) {
                r.next_date_override = Some(date_text(when));
            }
        });
        if let Some(t) = self.with_budget(|b| b.find_recurring(Some(&id)).map(s::postponed)).flatten() {
            say(&t);
        }
    }

    pub fn pause_or_resume(&self) {
        let Some(id) = self.context_recurring() else { return };
        let Some(pausing) = self.with_budget(|b| b.find_recurring(Some(&id)).map(|r| !r.paused)).flatten() else { return };
        let rid = id.clone();
        self.change(s::UNDO_PAUSE, Some(id.clone()), move |b| {
            if let Some(r) = b.find_recurring_mut(&rid) {
                r.paused = pausing;
                // Resuming: occurrences that went by while paused are not owed.
                if !pausing {
                    let today = schedule::today();
                    for _ in 0..400 {
                        if schedule::due(r) >= today {
                            break;
                        }
                        schedule::advance(r);
                    }
                }
            }
        });
        if let Some(t) = self.with_budget(|b| b.find_recurring(Some(&id)).map(|r| if pausing { s::paused_said(&r.name) } else { s::resumed_said(r) })).flatten() {
            say(&t);
        }
    }

    pub fn end_recurring(&self) {
        let Some(id) = self.selected_id() else { return };
        let Some(name) = self.with_budget(|b| b.find_recurring(Some(&id)).map(|r| r.name.clone())).flatten() else { return };
        if !dialogs::yes_no(&self.frame, &s::end_rec_question(&name), false) {
            return;
        }
        let neighbor = self.neighbor_id();
        self.change(s::UNDO_END_REC, neighbor, move |b| b.recurring.retain(|r| r.id != id));
        say(&s::rec_ended(&name));
    }

    pub fn dismiss_bills_note(&self) {
        self.change(s::UNDO_DISMISS_NOTE, None, |b| b.settings.bills_note_dismissed = true);
        say(s::BILLS_NOTE_DISMISSED);
    }

    // ----- baskets -----

    pub fn change_month(&self, delta: i32) {
        let month = baskets::shift(&self.month.borrow(), delta);
        *self.month.borrow_mut() = month.clone();
        self.list.forget();
        self.refresh();
        say(&s::month_said(&month, 0));
    }

    // ----- what's said -----

    pub fn speak_balance(&self, cleared: bool) {
        let text = self.with_budget(|b| {
            let a = self.context_account(true).and_then(|id| b.find_account(Some(&id)))?;
            Some(if cleared {
                s::say_cleared_balance(&a.name, &money::balance(Some(a), ledger::cleared(b, a), true))
            } else {
                let v = ledger::total(b, a);
                format!("{}{}", s::say_total_balance(&a.name, &money::balance(Some(a), v, true)), s::projected_said(a, ledger::projected(b, a), ledger::last_later(b, a), v))
            })
        });
        say(&text.flatten().unwrap_or_else(|| s::CHOOSE_ACCOUNT_FIRST.to_owned()));
    }

    pub fn speak_all(&self) {
        let text = self.with_budget(|b| {
            let mut said = ledger::all_accounts_total_said(b);
            let owed = ledger::owed_on_cards(b);
            if owed > Decimal::ZERO {
                said.push(' ');
                said.push_str(&s::cards_owed_counted(&money::plain(owed), ledger::owed_kinds(b)));
            }
            said
        });
        say(&text.unwrap_or_default());
    }

    pub fn quick_status(&self) {
        let text = self.with_budget(|b| {
            let Some(a) = self.context_account(true).and_then(|id| b.find_account(Some(&id))) else { return ledger::opening_summary(b) };
            let mut parts = vec![ledger::account_summary(b, a)];
            match ledger::below_buffer_now(b, a) {
                Some(below) => parts.push(s::quick_below_buffer(&money::plain(below))),
                None => {
                    let measure = ledger::total(b, a) + if a.is_credit() { a.credit_limit } else { Decimal::ZERO };
                    if !a.is_credit() || a.credit_limit > Decimal::ZERO {
                        parts.push(s::quick_above_buffer(&money::plain(measure - a.buffer), a.is_credit()));
                    }
                }
            }
            if let Some(next) = schedule::next_bill(b, a) {
                parts.push(s::quick_next_bill(next));
            }
            parts.join(" ")
        });
        say(&text.unwrap_or_default());
    }
}

/// For a payment with interest: " Of your $250 payment, $50 went to interest...". Otherwise "".
fn interest_split(b: &Budget, saved_id: &str) -> String {
    let Some(t) = b.find_txn(Some(saved_id)) else { return String::new() };
    let Some(pay) = interest::payment_side(b, t) else { return String::new() };
    let Some(charge) = interest::charge_for(b, pay) else { return String::new() };
    let Some(debt) = b.find_account(pay.account_id.as_deref()) else { return String::new() };
    format!(" {}", s::interest_split_said(&debt.name, pay.amount, -charge.amount, &money::balance(Some(debt), ledger::total(b, debt), true)))
}
