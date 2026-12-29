//! File menu: the budget's password (set, change, remove, and remembering it on this computer), and restoring
//! a backup. As in the C# Money Grove.

use std::rc::Rc;

use moneygrove_core::{
    lock::{self, LockKey},
    s,
    storage::{self, AppSettings, OpenError},
};
use wxdragon::prelude::*;

use crate::{
    App,
    dialogs::{self, Rows, choose, problem, start_at},
    speech::say,
    winsys,
};

struct NewPassword {
    password: String,
    hint: String,
    remember: bool,
}

fn password_box(dialog: &Dialog) -> TextCtrl {
    TextCtrl::builder(dialog).with_style(TextCtrlStyle::Password).with_size(Size::new(320, -1)).build()
}

/// What's wrong with a new password, or None.
fn new_password_problem(password: &str, again: &str, hint: &str) -> Option<&'static str> {
    if password.is_empty() {
        Some(s::NEED_PASSWORD)
    } else if password.chars().count() < 4 {
        Some(s::PASSWORD_TOO_SHORT)
    } else if password != again {
        Some(s::PASSWORDS_DIFFER)
    } else if !hint.trim().is_empty() && hint.to_lowercase().contains(&password.to_lowercase()) {
        Some(s::HINT_HAS_PASSWORD)
    } else {
        None
    }
}

impl App {
    /// Whether `password` opens the budget as it is on disk.
    fn is_current_password(&self, password: &str) -> bool {
        let Some(path) = self.session.borrow().as_ref().filter(|s| s.key.is_some()).map(|s| s.path.clone()) else { return false };
        let Ok(data) = std::fs::read(&path) else { return false };
        lock::key_for(&data, password).is_ok_and(|k| lock::fits(&data, &k))
    }

    /// Setting a password, or changing one (`changing` asks for the current one first). None for Cancel.
    fn ask_new_password(&self, changing: bool, hint: Option<&str>, remembered: bool) -> Option<NewPassword> {
        let dialog = Dialog::builder(&self.frame, if changing { s::PASSWORD_CHANGE_TITLE } else { s::PASSWORD_SET_TITLE }).build();
        let mut rows = Rows::new(dialog);
        rows.text(s::PASSWORD_SET_INTRO);
        let current = changing.then(|| {
            let c = password_box(&dialog);
            rows.row(s::CURRENT_PASSWORD_LABEL, &c);
            c
        });
        let pw = password_box(&dialog);
        rows.row(s::NEW_PASSWORD_LABEL, &pw);
        let again = password_box(&dialog);
        rows.row(s::PASSWORD_AGAIN_LABEL, &again);
        let hint_box = TextCtrl::builder(&dialog).with_value(hint.unwrap_or("")).with_size(Size::new(320, -1)).build();
        hint_box.set_tooltip(s::HINT_HELP);
        rows.row(s::HINT_LABEL, &hint_box);
        let keep = CheckBox::builder(&dialog).with_label(s::REMEMBER_PASSWORD_CHECK).build();
        keep.set_value(remembered);
        keep.set_tooltip(s::REMEMBER_PASSWORD_HELP);
        rows.wide(&keep);
        let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, if changing { s::CHANGE_PASSWORD_BUTTON } else { s::SET_PASSWORD_BUTTON });
        rows.finish(ok, cancel);
        match &current {
            Some(c) => start_at(c),
            None => start_at(&pw),
        }
        let answer = loop {
            if dialog.show_modal() != ID_OK {
                break None;
            }
            if let Some(c) = &current
                && !self.is_current_password(&c.get_value())
            {
                problem(&dialog, s::WRONG_PASSWORD);
                c.set_focus();
                c.select_all();
                continue;
            }
            if let Some(p) = new_password_problem(&pw.get_value(), &again.get_value(), &hint_box.get_value()) {
                problem(&dialog, p);
                pw.set_focus();
                pw.select_all();
                continue;
            }
            break Some(NewPassword { password: pw.get_value(), hint: hint_box.get_value().trim().to_owned(), remember: keep.is_checked() });
        };
        dialog.destroy();
        answer
    }

    /// Asks for the current password (to remove it, or remember it). None for Cancel.
    fn ask_current_password(&self, title: &str, text: &str) -> Option<String> {
        let dialog = Dialog::builder(&self.frame, title).build();
        let mut rows = Rows::new(dialog);
        rows.text(text);
        let box_ = password_box(&dialog);
        rows.row(s::CURRENT_PASSWORD_LABEL, &box_);
        let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, s::OK_BUTTON);
        rows.finish(ok, cancel);
        start_at(&box_);
        let answer = loop {
            if dialog.show_modal() != ID_OK {
                break None;
            }
            if !self.is_current_password(&box_.get_value()) {
                problem(&dialog, s::WRONG_PASSWORD);
                box_.set_focus();
                box_.select_all();
                continue;
            }
            break Some(box_.get_value());
        };
        dialog.destroy();
        answer
    }

    /// File, Password: set one, or change it, remove it, or remember or forget it on this computer.
    pub fn manage_password(self: &Rc<Self>) {
        let Some((id, practice, locked)) = self.session.borrow().as_ref().map(|s| (s.budget.id.clone(), s.budget.is_practice, s.key.is_some())) else { return };
        let Some(id) = id else { return };
        if practice {
            return;
        }
        let (hint, remembered) = {
            let st = self.settings.borrow();
            (AppSettings::local_get(&st.password_hints, &id), AppSettings::local_get(&st.saved_passwords, &id).is_some())
        };
        if !locked {
            if let Some(np) = self.ask_new_password(false, hint.as_deref(), false) {
                self.apply_new_password(&id, np, None);
            }
            return;
        }
        let third = if remembered { s::PASSWORD_FORGET_CHOICE } else { s::PASSWORD_REMEMBER_CHOICE };
        let Some(pick) = choose(&self.frame, s::PASSWORD_TITLE, &s::password_manage_question(remembered), &[s::PASSWORD_CHANGE_CHOICE, s::PASSWORD_REMOVE_CHOICE, third], 0, None) else {
            return;
        };
        match pick {
            0 => {
                if let Some(np) = self.ask_new_password(true, hint.as_deref(), remembered) {
                    let old = self.session.borrow().as_ref().and_then(|s| s.key.clone());
                    self.apply_new_password(&id, np, old);
                }
            }
            1 => {
                if self.ask_current_password(s::PASSWORD_REMOVE_TITLE, s::PASSWORD_REMOVE_TEXT).is_none() {
                    return;
                }
                let (ok, err, path, old) = {
                    let mut session = self.session.borrow_mut();
                    let Some(sess) = session.as_mut() else { return };
                    let old = sess.key.take();
                    let ok = sess.save();
                    if !ok {
                        sess.key = old.clone();
                    }
                    (ok, sess.last_error.clone(), sess.path.clone(), old)
                };
                if !ok {
                    problem(&self.frame, &err.unwrap_or_default());
                    return;
                }
                let skipped = storage::relock_backups(&path, old.as_ref(), None, &id);
                {
                    let mut st = self.settings.borrow_mut();
                    AppSettings::local_set(&mut st.password_hints, &id, None);
                    AppSettings::local_set(&mut st.saved_passwords, &id, None);
                    storage::save_app_settings(&st);
                }
                say(&with_skipped(s::PASSWORD_REMOVED, skipped));
            }
            _ if remembered => {
                let mut st = self.settings.borrow_mut();
                AppSettings::local_set(&mut st.saved_passwords, &id, None);
                storage::save_app_settings(&st);
                say(s::PASSWORD_FORGOTTEN);
            }
            _ => {
                let Some(pw) = self.ask_current_password(s::PASSWORD_REMEMBER_TITLE, s::REMEMBER_PASSWORD_HELP) else { return };
                match winsys::protect(&pw) {
                    Some(locked) => {
                        let mut st = self.settings.borrow_mut();
                        AppSettings::local_set(&mut st.saved_passwords, &id, Some(&locked));
                        storage::save_app_settings(&st);
                        say(s::PASSWORD_REMEMBERED);
                    }
                    None => problem(&self.frame, &s::save_failed("Windows couldn't keep the password safely.")),
                }
            }
        }
    }

    fn apply_new_password(&self, id: &str, np: NewPassword, old: Option<LockKey>) {
        let key = lock::new_key(&np.password);
        let (ok, err, path) = {
            let mut session = self.session.borrow_mut();
            let Some(sess) = session.as_mut() else { return };
            sess.key = Some(key.clone());
            let ok = sess.save();
            if !ok {
                sess.key = old.clone();
            }
            (ok, sess.last_error.clone(), sess.path.clone())
        };
        if !ok {
            problem(&self.frame, &err.unwrap_or_default());
            return;
        }
        // Backups get the same lock, so none is left open (or opens with the old password).
        let skipped = storage::relock_backups(&path, old.as_ref(), Some(&key), id);
        {
            let mut st = self.settings.borrow_mut();
            AppSettings::local_set(&mut st.password_hints, id, (!np.hint.is_empty()).then_some(np.hint.as_str()));
            let saved = if np.remember { winsys::protect(&np.password) } else { None };
            AppSettings::local_set(&mut st.saved_passwords, id, saved.as_deref());
            storage::save_app_settings(&st);
        }
        say(&with_skipped(if old.is_none() { s::PASSWORD_SET } else { s::PASSWORD_CHANGED }, skipped));
    }

    /// File, Restore a backup: go back to one of the copies made each time the budget is saved and backed up.
    pub fn restore_backup(self: &Rc<Self>) {
        let Some((path, key)) = self.session.borrow().as_ref().map(|s| (s.path.clone(), s.key.clone())) else { return };
        let list = storage::list_backups(&path);
        if list.is_empty() {
            dialogs::info(&self.frame, s::NO_BACKUPS);
            return;
        }
        let names: Vec<String> = list
            .iter()
            .map(|f| {
                let when = std::fs::metadata(f).and_then(|m| m.modified()).map(|t| chrono::DateTime::<chrono::Local>::from(t).naive_local()).unwrap_or_default();
                s::backup_item(when)
            })
            .collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let Some(i) = choose(&self.frame, s::RESTORE_TITLE, s::RESTORE_QUESTION, &refs, 0, Some(&dialogs::bare(s::RESTORE_BUTTON))) else { return };
        if !dialogs::yes_no(&self.frame, &s::restore_confirm(&names[i]), false) {
            return;
        }
        let file_name = list[i].file_stem().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
        let mut ask = |_: &str, tries: u32| -> Option<String> { dialogs::password_to_open(&self.frame, &file_name, tries > 0, None).map(|(pw, _)| pw) };
        let restored = match storage::load_budget(&list[i], Some(&mut ask), key.as_ref()) {
            Ok((b, _)) => b,
            Err(OpenError::Cancelled) => return,
            Err(OpenError::Problem(p)) => {
                problem(&self.frame, &p);
                return;
            }
        };
        // A restored backup keeps the budget's current password (or none).
        if let Some(sess) = self.session.borrow_mut().as_mut() {
            sess.save_with_backup();
            sess.replace_with(restored);
        }
        self.show_home(None, false);
        say(&s::restored(&names[i]));
    }
}

fn with_skipped(said: &str, skipped: usize) -> String {
    if skipped > 0 { format!("{said} {}", s::backups_not_changed(skipped as i32)) } else { said.to_owned() }
}
