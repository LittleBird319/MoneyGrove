//! Sharing a budget, one person at a time: the in-use note beside the budget, waiting for someone else to close
//! it (and opening it by itself when they do), and combining Dropbox's conflicted copies. As in the C# Money
//! Grove, so the two can share a budget.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use chrono::Local;
use moneygrove_core::{
    model::Budget,
    s, sharing,
    storage::{self, OpenError},
};
use wxdragon::prelude::*;

use crate::{
    App, dialogs,
    sounds::{self, Sound},
    speech::say,
};

thread_local! {
    /// The budget we're waiting for someone else to close.
    static WAITING_FOR: RefCell<Option<String>> = const { RefCell::new(None) };
    /// When this computer opened the budget it has, as the note says it.
    static OPENED_AT: RefCell<String> = const { RefCell::new(String::new()) };
    /// Copies you said not now to, this time Money Grove is open.
    static DECLINED: RefCell<HashSet<PathBuf>> = RefCell::new(HashSet::new());
    static TICKS: Cell<u32> = const { Cell::new(0) };
    static TIMER: RefCell<Option<Timer<Panel>>> = const { RefCell::new(None) };
}

fn now() -> chrono::NaiveDateTime {
    Local::now().naive_local()
}

impl App {
    /// Every 10 seconds: is the budget being waited for free yet? Every 2 minutes: our note is refreshed, and
    /// conflicted copies looked for.
    pub fn start_sharing(self: &Rc<Self>) {
        let timer = Timer::new(&self.panel);
        timer.on_tick(|_| {
            if let Some(app) = crate::running() {
                app.sharing_tick();
            }
        });
        timer.start(10_000, false);
        TIMER.with(|t| *t.borrow_mut() = Some(timer));
    }

    /// Before a budget opens: false when someone else has it (and Money Grove waits for it), or a stale note's
    /// question was answered No.
    pub fn may_open_shared(&self, path: &Path) -> bool {
        WAITING_FOR.with(|w| *w.borrow_mut() = None);
        let note = sharing::read(path);
        if sharing::held_by_other(note.as_ref(), now()) {
            let n = note.unwrap();
            WAITING_FOR.with(|w| *w.borrow_mut() = Some(path.to_string_lossy().into_owned()));
            let stem = path.file_stem().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
            dialogs::info(&self.frame, &s::in_use_wait(&stem, n.name.as_deref().unwrap_or(""), n.computer.as_deref().unwrap_or(""), n.opened_at()));
            return false;
        }
        if sharing::stale(note.as_ref(), now()) {
            let n = note.unwrap();
            if !dialogs::yes_no(&self.frame, &s::in_use_stale(n.name.as_deref().unwrap_or(""), n.computer.as_deref().unwrap_or(""), n.seen_at()), false) {
                return false;
            }
        }
        true
    }

    /// Once a budget (not the practice one) is open: our note, and a look for conflicted copies.
    pub fn claim_shared(&self, path: &Path) {
        let opened = sharing::stamp_now();
        OPENED_AT.with(|o| *o.borrow_mut() = opened.clone());
        sharing::claim(path, &sharing::my_name(&self.settings.borrow()), &opened);
        wxdragon::call_after(Box::new(|| {
            if let Some(app) = crate::running() {
                app.offer_conflicts();
            }
        }));
    }

    /// Our note goes when the budget closes (never someone else's).
    pub fn release_shared(&self) {
        if let Some(p) = self.session.borrow().as_ref().map(|s| s.path.clone()) {
            sharing::release(&p);
        }
    }

    fn sharing_tick(self: &Rc<Self>) {
        let tick = TICKS.with(|t| {
            t.set(t.get().wrapping_add(1));
            t.get()
        });
        if let Some(path) = WAITING_FOR.with(|w| w.borrow().clone())
            && !sharing::held_by_other(sharing::read(Path::new(&path)).as_ref(), now())
            && self.depth.get() == 0
        {
            WAITING_FOR.with(|w| *w.borrow_mut() = None);
            sounds::play(Sound::Startup);
            let stem = Path::new(&path).file_stem().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
            say(&s::in_use_free(&stem));
            if let Some(sess) = self.session.borrow_mut().as_mut() {
                sess.save_with_backup();
            }
            self.release_shared();
            *self.session.borrow_mut() = None;
            self.open_budget(&path, true);
            return;
        }
        if tick % 12 == 0 {
            let path = self.session.borrow().as_ref().filter(|s| !s.budget.is_practice).map(|s| s.path.clone());
            if let Some(p) = path {
                let opened = OPENED_AT.with(|o| o.borrow().clone());
                sharing::claim(&p, &sharing::my_name(&self.settings.borrow()), &opened);
                self.offer_conflicts();
            }
        }
    }

    /// Dropbox made a conflicted copy (both changed the budget at once): offer to combine it.
    fn offer_conflicts(self: &Rc<Self>) {
        let path = self.session.borrow().as_ref().filter(|s| !s.budget.is_practice).map(|s| s.path.clone());
        let Some(path) = path else { return };
        if self.depth.get() > 0 || !self.frame.is_shown() {
            return;
        }
        for copy in sharing::find_conflicts(&path) {
            if DECLINED.with(|d| d.borrow().contains(&copy)) {
                continue;
            }
            let who = sharing::who(&copy);
            let when = std::fs::metadata(&copy)
                .and_then(|m| m.modified())
                .map(|t| chrono::DateTime::<Local>::from(t).naive_local())
                .unwrap_or_else(|_| now());
            if !dialogs::yes_no(&self.frame, &s::conflict_found(who.as_deref(), when), true) {
                DECLINED.with(|d| d.borrow_mut().insert(copy.clone()));
                continue;
            }
            self.combine_conflict(&path, &copy, who.as_deref());
        }
    }

    fn combine_conflict(self: &Rc<Self>, path: &Path, copy_path: &Path, who: Option<&str>) {
        let decline = || DECLINED.with(|d| d.borrow_mut().insert(copy_path.to_path_buf()));
        let key = self.session.borrow().as_ref().and_then(|s| s.key.clone());
        let name = copy_path.file_stem().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
        let mut ask = |_: &str, tries: u32| -> Option<String> { dialogs::password_to_open(&self.frame, &name, tries > 0, None).map(|(pw, _)| pw) };
        let copy: Budget = match storage::load_budget(copy_path, Some(&mut ask), key.as_ref()) {
            Ok((b, _)) => b,
            Err(OpenError::Cancelled) => {
                decline();
                return;
            }
            Err(OpenError::Problem(p)) => {
                dialogs::problem(&self.frame, &p);
                decline();
                return;
            }
        };
        let mut items = self.with_budget(|b| sharing::compare(b, &copy)).unwrap_or_default();
        if items.is_empty() {
            say(s::CONFLICT_NOTHING_NEW);
        } else {
            if !self.choose_merge(who, &mut items) {
                decline();
                return;
            }
            let taken: Rc<Cell<usize>> = Rc::new(Cell::new(0));
            let t = taken.clone();
            self.change(s::UNDO_COMBINE, None, move |b| t.set(sharing::apply(b, &copy, &items)));
            say(&s::combined(taken.get() as i32, who));
        }
        // The copy goes with the backups, so it's out of the way but can still be restored.
        let folder = storage::backup_folder(path);
        let moved = std::fs::create_dir_all(&folder).and_then(|_| {
            let target = folder.join(copy_path.file_name().unwrap_or_default());
            if target.exists() {
                std::fs::remove_file(&target)?;
            }
            std::fs::rename(copy_path, &target)
        });
        if moved.is_err() {
            decline();
        }
    }

    /// What to take from a conflicted copy: a list with a check for each thing.
    fn choose_merge(&self, who: Option<&str>, items: &mut [sharing::MergeItem]) -> bool {
        let dialog = Dialog::builder(&self.frame, s::COMBINE_TITLE).build();
        let mut rows = dialogs::Rows::new(dialog);
        let added = items.iter().filter(|i| !i.changed).count() as i32;
        rows.text(&s::merge_intro(who, added, items.len() as i32 - added));
        let list = CheckListBox::builder(&dialog).with_size(Size::new(680, 300)).build();
        list.set_tooltip(s::MERGE_LIST_HELP);
        crate::own_voice::watch_checks(&list);
        rows.row(&format!("{}:", s::MERGE_LIST_NAME), &list);
        for (k, it) in items.iter().enumerate() {
            list.append(&it.said);
            list.check(k as u32, it.use_copy);
        }
        list.set_selection(0, true);
        let combine = Button::builder(&dialog).with_id(ID_OK).with_label(s::COMBINE_BUTTON).build();
        let not_now = Button::builder(&dialog).with_id(ID_CANCEL).with_label(s::NOT_NOW_BUTTON).build();
        combine.set_default();
        dialog.set_escape_id(ID_CANCEL);
        rows.finish_buttons(&[combine, not_now]);
        dialogs::start_at(&list);
        let ok = dialog.show_modal() == ID_OK;
        if ok {
            for (k, it) in items.iter_mut().enumerate() {
                it.use_copy = list.is_checked(k as u32);
            }
        }
        dialog.destroy();
        ok
    }
}
