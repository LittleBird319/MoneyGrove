//! Help menu: Check for updates, and checking when Money Grove opens. The going online happens on a thread
//! of its own, so you can keep working; what it found comes back to the window. Nothing is installed unless
//! you choose Install now, and the installer is checked against its published fingerprint first.

use std::rc::Rc;

use moneygrove_core::{s, storage, updater};

use crate::{App, VERSION, dialogs, speech::say};

thread_local! {
    static CHECKING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn agent() -> String {
    format!("MoneyGrove/{VERSION}")
}

impl App {
    pub fn checking_for_updates(&self) -> bool {
        CHECKING.with(|c| c.get())
    }

    /// Help menu: whether to check when Money Grove opens.
    pub fn toggle_update_check(&self) {
        let on = {
            let mut st = self.settings.borrow_mut();
            st.check_updates_at_start = !st.check_updates_at_start;
            storage::save_app_settings(&st);
            st.check_updates_at_start
        };
        self.update_checks();
        say(if on { s::CHECK_AT_START_ON } else { s::CHECK_AT_START_OFF });
    }

    /// `manual`: you chose Check for updates; otherwise the quiet check at opening, which says nothing unless
    /// there's a new version you haven't skipped.
    pub fn check_for_updates(self: &Rc<Self>, manual: bool) {
        let feed = self.settings.borrow().update_feed_url.clone().filter(|f| !f.trim().is_empty()).unwrap_or_else(|| updater::FEED_URL.to_owned());
        if self.checking_for_updates() {
            return;
        }
        if !updater::is_https(&feed) {
            if manual {
                dialogs::problem(&self.frame, &s::update_check_failed(s::UPDATE_NEEDS_HTTPS));
            }
            return;
        }
        CHECKING.with(|c| c.set(true));
        if manual {
            say(s::CHECKING_FOR_UPDATES);
        }
        std::thread::spawn(move || {
            let found = crate::net::get(&feed, &agent(), 256 * 1024).and_then(|body| {
                updater::read_info(&String::from_utf8_lossy(&body)).ok_or_else(|| s::UPDATE_FEED_UNREADABLE.to_owned())
            });
            wxdragon::call_after(Box::new(move || {
                CHECKING.with(|c| c.set(false));
                let Some(app) = crate::running() else { return };
                match found {
                    Err(why) => {
                        if manual {
                            dialogs::problem(&app.frame, &s::update_check_failed(&why));
                        }
                    }
                    Ok(info) if !updater::is_newer(&info.version, VERSION) => {
                        if manual {
                            dialogs::info(&app.frame, &s::up_to_date(VERSION));
                        }
                    }
                    Ok(info) => {
                        if !manual && app.settings.borrow().skipped_version.as_deref() == Some(info.version.as_str()) {
                            return;
                        }
                        app.offer_update(info);
                    }
                }
            }));
        });
    }

    fn offer_update(self: &Rc<Self>, info: updater::UpdateInfo) {
        let text = s::update_available(&info.version, VERSION, info.notes.as_deref());
        let Some(i) = dialogs::choose(&self.frame, s::UPDATE_TITLE, &text, &[s::UPDATE_INSTALL_NOW, s::UPDATE_LATER, s::UPDATE_SKIP], 0, None) else {
            say(s::UPDATE_LATER_SAID);
            return;
        };
        if i == 2 {
            {
                let mut st = self.settings.borrow_mut();
                st.skipped_version = Some(info.version.clone());
                storage::save_app_settings(&st);
            }
            say(&s::update_skipped(&info.version));
            return;
        }
        if i != 0 {
            say(s::UPDATE_LATER_SAID);
            return;
        }
        if !updater::is_https(&info.installer_url) {
            dialogs::problem(&self.frame, &s::update_download_failed(s::UPDATE_NEEDS_HTTPS));
            return;
        }
        CHECKING.with(|c| c.set(true));
        say(s::UPDATE_DOWNLOADING);
        std::thread::spawn(move || {
            let file = crate::net::get(&info.installer_url, &agent(), 200 * 1024 * 1024).and_then(|data| {
                if !updater::fingerprint_matches(&data, &info.sha256) {
                    return Err(s::UPDATE_FINGERPRINT_WRONG.to_owned());
                }
                let folder = std::env::temp_dir().join("Money Grove update");
                std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
                let file = folder.join(format!("Money Grove Setup {}.exe", info.version));
                std::fs::write(&file, &data).map_err(|e| e.to_string())?;
                Ok(file)
            });
            wxdragon::call_after(Box::new(move || {
                CHECKING.with(|c| c.set(false));
                let Some(app) = crate::running() else { return };
                let file = match file {
                    Ok(f) => f,
                    Err(why) => {
                        // The fingerprint message stands on its own; anything else gets the plain words around it.
                        let said = if why == s::UPDATE_FINGERPRINT_WRONG { why } else { s::update_download_failed(&why) };
                        dialogs::problem(&app.frame, &said);
                        return;
                    }
                };
                app.install_update(&file, &info.version);
            }));
        });
    }

    /// Saves and backs up the budget, then hands over to the installer, which waits for Money Grove to
    /// close, installs, and opens it again.
    fn install_update(self: &Rc<Self>, file: &std::path::Path, version: &str) {
        let problem = {
            let mut session = self.session.borrow_mut();
            match session.as_mut() {
                Some(sess) => {
                    if sess.save_with_backup() { None } else { sess.last_error.clone() }
                }
                None => None,
            }
        };
        if let Some(p) = problem {
            dialogs::problem(&self.frame, &p);
            return;
        }
        storage::save_app_settings(&self.settings.borrow());
        dialogs::info(&self.frame, &s::update_ready(version));
        match std::process::Command::new(file).args(["/S", "/UPDATE"]).spawn() {
            Ok(_) => {
                self.frame.close(true);
            }
            Err(e) => dialogs::problem(&self.frame, &s::update_install_failed(&e.to_string())),
        }
    }
}
