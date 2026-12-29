//! Sounds menu: Choose sounds (each one on or off, at its own volume, with a Play button), the quick speech and
//! sounds settings (Control Alt S: each change works at once; Cancel puts everything back), and Help, Sound check.
//! As in the C# Money Grove.

use std::cell::Cell;
use std::rc::Rc;

use moneygrove_core::{
    s,
    storage::{self, AppSettings},
};
use wxdragon::prelude::*;

use crate::{
    App, VERSION,
    dialogs::{self, Rows, start_at},
    sounds::{self, Sound},
    speech::say,
};

/// The settings the sound player follows, put in place after any change.
pub fn apply(st: &AppSettings) {
    sounds::set(st.sounds_muted, st.alt_sounds, &st.sounds_off);
    sounds::set_volumes(&st.sound_volumes);
    moneygrove_core::pictures::set_spoken(!st.pictures_off && !st.pictures_silent);
}

/// The sounds that can be chosen: all of them.
const CHOOSABLE: [Sound; 19] = sounds::ALL;

/// Choose sounds. True when Save was pressed (and `st` changed).
fn choose_sounds_window(parent: &dyn WxWidget, st: &mut AppSettings) -> bool {
    let dialog = Dialog::builder(parent, s::SOUNDS_TITLE).build();
    let mut rows = Rows::new(dialog);
    rows.text(s::SOUNDS_INTRO);
    let alternate = CheckBox::builder(&dialog).with_label(s::ALT_SOUNDS_CHECK).build();
    alternate.set_value(st.alt_sounds);
    rows.wide(&alternate);
    let volume_names: Vec<String> = sounds::VOLUMES_OFFERED.iter().map(|v| s::volume_choice(*v)).collect();
    let mut boxes: Vec<(Sound, CheckBox, Choice)> = Vec::new();
    let panel_sizer = FlexGridSizer::builder(0, 3).with_hgap(12).with_vgap(4).build();
    for sound in CHOOSABLE {
        let name = s::sound_name(sound.file_name());
        let check = CheckBox::builder(&dialog).with_label(name).build();
        check.set_value(!st.sounds_off.iter().any(|x| x.eq_ignore_ascii_case(sound.file_name())));
        check.set_tooltip(s::SOUND_BOX_HELP);
        let play = Button::builder(&dialog).with_label(s::PLAY_BUTTON).build();
        let volume = Choice::builder(&dialog).with_choices(volume_names.clone()).build();
        volume.set_tooltip(s::SOUND_VOLUME_HELP);
        let current = st.volume_of(sound.file_name());
        let at = sounds::VOLUMES_OFFERED.iter().position(|v| *v == current).or_else(|| sounds::VOLUMES_OFFERED.iter().position(|v| *v == 100)).unwrap_or(4);
        volume.set_selection(at as u32);
        // The Play button and the volume are named for their sound, since the screen reader reads those names.
        crate::winsys::set_accessible_name(play.get_handle(), &s::play_sound(name));
        crate::winsys::set_accessible_name(volume.get_handle(), &s::sound_volume_name(name));
        play.on_click(move |_| {
            let v = sounds::VOLUMES_OFFERED[volume.get_selection().map_or(4, |i| i as usize).min(7)];
            sounds::play_now(sound, alternate.is_checked(), v);
        });
        // Changing the volume plays the sound at the new volume, to hear the difference.
        volume.on_selection_changed(move |_| {
            let v = sounds::VOLUMES_OFFERED[volume.get_selection().map_or(4, |i| i as usize).min(7)];
            sounds::play_now(sound, alternate.is_checked(), v);
        });
        panel_sizer.add(&check, 0, SizerFlag::AlignCenterVertical, 0);
        panel_sizer.add(&play, 0, SizerFlag::AlignCenterVertical, 0);
        panel_sizer.add(&volume, 0, SizerFlag::AlignCenterVertical, 0);
        boxes.push((sound, check, volume));
    }
    let labels = {
        let boxes: Vec<(Sound, CheckBox)> = boxes.iter().map(|(s, c, _)| (*s, *c)).collect();
        move |alt: bool| {
            for (sound, c) in &boxes {
                c.set_label(&format!("{}: {}", s::sound_name(sound.file_name()), s::sound_description(sound.file_name(), alt)));
            }
        }
    };
    labels(st.alt_sounds);
    {
        let labels = labels.clone();
        alternate.on_toggled(move |_| {
            labels(alternate.is_checked());
            dialog.layout();
            dialog.fit();
        });
    }
    rows.sizer_row(panel_sizer);
    let save = Button::builder(&dialog).with_id(ID_OK).with_label(s::SAVE_BUTTON).build();
    let cancel = Button::builder(&dialog).with_id(ID_CANCEL).with_label(s::CANCEL_BUTTON).build();
    save.set_default();
    dialog.set_escape_id(ID_CANCEL);
    rows.finish_buttons(&[save, cancel]);
    start_at(&alternate);
    let ok = dialog.show_modal() == ID_OK;
    if ok {
        st.alt_sounds = alternate.is_checked();
        st.sounds_off.clear();
        for (sound, check, volume) in &boxes {
            if !check.is_checked() {
                st.sounds_off.push(sound.file_name().to_owned());
            }
            st.set_volume(sound.file_name(), sounds::VOLUMES_OFFERED[volume.get_selection().map_or(4, |i| i as usize).min(7)]);
        }
    }
    dialog.destroy();
    ok
}

impl App {
    /// Sounds menu, Choose sounds.
    pub fn choose_sounds(&self) {
        let mut st = self.settings.borrow().clone();
        if !choose_sounds_window(&self.frame, &mut st) {
            return;
        }
        *self.settings.borrow_mut() = st;
        {
            let st = self.settings.borrow();
            apply(&st);
            storage::save_app_settings(&st);
        }
        self.update_checks();
        say(s::SOUNDS_SAVED);
    }

    /// Help, Sound check: what the sounds are set to, and what happened the last times one was asked for.
    pub fn sound_check(&self) {
        let st = self.settings.borrow().clone();
        let mut report = format!(
            "Money Grove {VERSION} sound check\nAll sounds: {}. Set: {}.\n",
            if st.sounds_muted { "off" } else { "on" },
            if st.alt_sounds { "alternate" } else { "standard" }
        );
        let off: Vec<&str> = sounds::ALL.iter().filter(|x| st.sounds_off.iter().any(|o| o.eq_ignore_ascii_case(x.file_name()))).map(|x| s::sound_name(x.file_name())).collect();
        report += &format!("Switched off in Choose sounds: {}.\n", if off.is_empty() { "none".to_owned() } else { off.join(", ") });
        report += &format!("Words with sounds: {}.\n\n", st.sound_words.as_deref().filter(|w| !w.is_empty()).unwrap_or("all"));
        let lines = sounds::log_lines();
        if lines.is_empty() {
            report += "No sounds have been asked for since Money Grove started.\n";
        } else {
            report += "Last sounds, newest first:\n";
            for l in lines {
                report += &l;
                report.push('\n');
            }
        }
        wxdragon::clipboard::Clipboard::get().set_text(&report);
        let text = format!("{}\n\n{report}", s::SOUND_CHECK_INTRO);
        dialogs::show_text(&self.frame, s::SOUND_CHECK_TITLE, &text);
    }

    /// Control Alt S: speech and sounds, each change working at once. Close keeps them; Cancel puts them back.
    pub fn quick_sounds(self: &Rc<Self>) {
        let before = self.settings.borrow().clone();
        let dialog = Dialog::builder(&self.frame, s::QUICK_SOUNDS_TITLE).build();
        let mut rows = Rows::new(dialog);
        rows.text(s::QUICK_SETTINGS_INTRO);
        let loading = Rc::new(Cell::new(true));
        let me = self.clone();
        let change = {
            let (me, loading) = (me.clone(), loading.clone());
            Rc::new(move |f: &dyn Fn(&mut AppSettings)| {
                if loading.get() {
                    return;
                }
                {
                    let mut st = me.settings.borrow_mut();
                    f(&mut st);
                    apply(&st);
                    storage::save_app_settings(&st);
                }
                me.update_checks();
            })
        };
        let boxed = |rows: &mut Rows, label: &str, help: &str, on: bool, set: Rc<dyn Fn(&mut AppSettings, bool)>| -> CheckBox {
            let b = CheckBox::builder(&dialog).with_label(label).build();
            b.set_value(on);
            b.set_tooltip(help);
            rows.wide(&b);
            let change = change.clone();
            b.on_toggled(move |_| {
                let v = b.is_checked();
                change(&|st| set(st, v));
            });
            b
        };
        let sounds_on = boxed(
            &mut rows,
            s::MENU_SOUNDS_ON,
            s::HELP_SOUNDS_ON,
            !before.sounds_muted,
            Rc::new(|st, v| {
                st.sounds_muted = !v;
                if v {
                    sounds::play_now(Sound::BirdChirp, st.alt_sounds, 100);
                }
            }),
        );
        let alt = boxed(
            &mut rows,
            s::MENU_ALT_SOUNDS,
            s::HELP_ALT_SOUNDS,
            before.alt_sounds,
            Rc::new(|st, v| {
                st.alt_sounds = v;
                // A taste of the set just chosen (silent if sounds are off).
                if !st.sounds_muted {
                    sounds::play_now(Sound::BirdChirp, v, 100);
                }
            }),
        );
        let choose = Button::builder(&dialog).with_label(s::SET_CHOOSE_SOUNDS).build();
        choose.set_tooltip(s::HELP_CHOOSE_SOUNDS);
        rows.wide(&choose);
        {
            let (me, loading) = (me.clone(), loading.clone());
            choose.on_click(move |_| {
                let mut st = me.settings.borrow().clone();
                if choose_sounds_window(&dialog, &mut st) {
                    *me.settings.borrow_mut() = st;
                    let st = me.settings.borrow();
                    apply(&st);
                    storage::save_app_settings(&st);
                    loading.set(true);
                    alt.set_value(st.alt_sounds);
                    loading.set(false);
                }
            });
        }
        let words = Choice::builder(&dialog).with_choices(s::SOUND_WORDS_CHOICES.iter().map(|c| (*c).to_owned()).collect()).build();
        words.set_tooltip(s::SET_SOUND_WORDS_HELP);
        let current = s::SOUND_WORDS_VALUES.iter().position(|v| Some(*v) == before.sound_words.as_deref()).unwrap_or(0);
        words.set_selection(current as u32);
        rows.row(s::SET_SOUND_WORDS, &words);
        {
            let change = change.clone();
            words.on_selection_changed(move |_| {
                let v = s::SOUND_WORDS_VALUES[words.get_selection().map_or(0, |i| i as usize).min(s::SOUND_WORDS_VALUES.len() - 1)];
                change(&|st| st.sound_words = Some(v.to_owned()));
            });
        }
        boxed(&mut rows, s::MENU_SPEAK_PICTURES, s::HELP_SPEAK_PICTURES, !before.pictures_silent, Rc::new(|st, v| st.pictures_silent = !v));
        boxed(&mut rows, s::MENU_AUTO_SUMMARY, s::HELP_AUTO_SUMMARY, before.report_summary_auto, Rc::new(|st, v| st.report_summary_auto = v));
        let close = Button::builder(&dialog).with_id(ID_OK).with_label(s::CLOSE_BUTTON).build();
        let cancel = Button::builder(&dialog).with_id(ID_CANCEL).with_label(s::CANCEL_BUTTON).build();
        close.set_default();
        dialog.set_escape_id(ID_CANCEL);
        rows.finish_buttons(&[close, cancel]);
        start_at(&sounds_on);
        loading.set(false);
        let kept = dialog.show_modal() == ID_OK;
        dialog.destroy();
        if !kept {
            // Everything this window can change goes back as it was.
            let mut st = self.settings.borrow_mut();
            st.sounds_muted = before.sounds_muted;
            st.alt_sounds = before.alt_sounds;
            st.sounds_off = before.sounds_off.clone();
            st.sound_volumes = before.sound_volumes.clone();
            st.sound_words = before.sound_words.clone();
            st.pictures_silent = before.pictures_silent;
            st.report_summary_auto = before.report_summary_auto;
            apply(&st);
            storage::save_app_settings(&st);
        }
        self.update_checks();
    }
}
