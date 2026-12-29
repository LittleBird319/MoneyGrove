//! Settings, in tabs, as in the C# Money Grove. Control+Tab and Control+Shift+Tab move between the tabs.
//! Nothing changes until Save; the budget's settings are then one step that Control+Z undoes. The tabs
//! for things this preview doesn't have yet (voices, pictures, the data folder) come with those features.

use moneygrove_core::{
    baskets,
    model::{budget_styles, opening_speech, BudgetSettings, OPEN_TO_HOME},
    s,
    storage::{self, AppSettings, STARTUP_LAST, STARTUP_NOTHING, voice_modes},
};
use wxdragon::prelude::*;

use crate::{dialogs::start_at, speech::say, App};

const OPENING_MODES: [&str; 3] = [opening_speech::COMBINATION, opening_speech::ALL_TOTAL, opening_speech::MAIN_ACCOUNT];

/// A tab's rows: labels and fields, two columns.
struct Page {
    panel: Panel,
    grid: FlexGridSizer,
}

impl Page {
    fn new(tabs: &Notebook, title: &str) -> Self {
        let panel = Panel::builder(tabs).build();
        let grid = FlexGridSizer::builder(0, 2).with_hgap(10).with_vgap(6).build();
        grid.add_growable_col(1, 1);
        tabs.add_page(&panel, title, false, None);
        Self { panel, grid }
    }

    fn row<W: WxWidget>(&self, label: &str, field: &W, help: &str) {
        let l = StaticText::builder(&self.panel).with_label(label).build();
        l.move_before_in_tab_order(field);
        crate::winsys::label_before(l.get_handle(), field.get_handle());
        field.set_tooltip(help);
        self.grid.add(&l, 0, SizerFlag::AlignCenterVertical, 0);
        self.grid.add(field, 1, SizerFlag::Expand, 0);
    }

    fn wide<W: WxWidget>(&self, control: &W, help: &str) {
        control.set_tooltip(help);
        self.grid.add(control, 0, SizerFlag::Expand, 0);
        self.grid.add_spacer(0);
    }

    fn choice(&self, items: Vec<String>, selected: usize) -> Choice {
        let c = Choice::builder(&self.panel).with_choices(items).build();
        c.set_selection(selected as u32);
        c
    }

    fn check(&self, label: &str, on: bool) -> CheckBox {
        let c = CheckBox::builder(&self.panel).with_label(label).build();
        c.set_value(on);
        c
    }

    fn finish(self) {
        let outer = BoxSizer::builder(Orientation::Vertical).build();
        outer.add_sizer(&self.grid, 1, SizerFlag::Expand | SizerFlag::All, 10);
        self.panel.set_sizer_and_fit(outer, true);
    }
}

fn pick(c: &Choice) -> usize {
    c.get_selection().map_or(0, |i| i as usize)
}

impl App {
    /// Control Shift S.
    pub fn open_settings(&self) {
        let b = self.budget_copy();
        let dialog = Dialog::builder(&self.frame, s::SETTINGS_TITLE).build();
        let outer = BoxSizer::builder(Orientation::Vertical).build();
        if b.is_none() {
            let t = StaticText::builder(&dialog).with_label(s::SETTINGS_NO_BUDGET).build();
            t.wrap(520);
            outer.add(&t, 0, SizerFlag::All, 10);
        }
        let tabs = Notebook::builder(&dialog).build();
        let app = self.settings.borrow().clone();

        // The budget's own settings: Accounts and Budget tabs.
        struct BudgetTabs {
            opening: Choice,
            main_account: Choice,
            open_to: Choice,
            note_entered_by: CheckBox,
            look_ahead: Choice,
            count_income: CheckBox,
            style: Choice,
            cover_from: Choice,
            fill_way: Choice,
            past_whats_in: Choice,
            ripe_first: CheckBox,
            remind: Choice,
            yearly_goal: CheckBox,
            holidays: CheckBox,
            growth: Choice,
            open: Vec<String>,
            baskets: Vec<String>,
        }
        let budget_tabs = b.as_ref().map(|b| {
            let st = &b.settings;
            let open: Vec<(String, String)> = b.open_accounts().map(|a| (a.id.clone(), a.name.clone())).collect();
            let p = Page::new(&tabs, s::TAB_ACCOUNTS);
            let opening = p.choice(
                vec![s::OPENING_COMBINATION.into(), s::OPENING_ALL_TOTAL.into(), s::OPENING_MAIN.into()],
                OPENING_MODES.iter().position(|m| Some(*m) == st.opening_speech.as_deref()).unwrap_or(0),
            );
            p.row(s::SET_OPENING, &opening, s::SET_OPENING_HELP);
            let main_account = p.choice(open.iter().map(|a| a.1.clone()).collect(), open.iter().position(|a| Some(&a.0) == st.main_account_id.as_ref()).unwrap_or(0));
            p.row(s::SET_MAIN_ACCOUNT, &main_account, s::SET_MAIN_ACCOUNT_HELP);
            let mut to = vec![s::OPEN_TO_AUTOMATIC.to_owned(), s::OPEN_TO_HOME_CHOICE.to_owned()];
            to.extend(open.iter().map(|a| a.1.clone()));
            let to_i = match st.open_to.as_deref() {
                Some(OPEN_TO_HOME) => 1,
                Some(id) => open.iter().position(|a| a.0 == id).map_or(0, |i| i + 2),
                None => 0,
            };
            let open_to = p.choice(to, to_i);
            p.row(s::SET_OPEN_TO, &open_to, s::SET_OPEN_TO_HELP);
            let note_entered_by = p.check(s::SET_NOTE_ENTERED_BY, st.note_entered_by);
            p.wide(&note_entered_by, s::SET_NOTE_ENTERED_BY_HELP);
            let look_ahead = p.choice((2..=7).map(s::days_choice).collect(), (st.look_ahead_days - 2).clamp(0, 5) as usize);
            p.row(s::SET_LOOK_AHEAD, &look_ahead, s::SET_LOOK_AHEAD_HELP);
            let count_income = p.check(s::SET_COUNT_INCOME, st.count_expected_income);
            p.wide(&count_income, s::SET_COUNT_INCOME_HELP);
            p.finish();

            let p = Page::new(&tabs, s::TAB_BUDGET);
            let style = p.choice(s::STYLE_CHOICES.iter().map(|x| (*x).to_owned()).collect(), s::STYLE_VALUES.iter().position(|v| *v == baskets::style(b)).unwrap_or(0));
            p.row(s::SET_STYLE, &style, s::HELP_STYLE);
            let names: Vec<String> = baskets::all(b).iter().filter(|c| !c.income).map(|c| c.name.clone()).collect();
            let mut cover = names.clone();
            cover.push(s::DONT_COVER_CHOICE.to_owned());
            let ci = names.iter().position(|n| baskets::names_equal(n, st.cover_from.as_deref().unwrap_or("")));
            let cover_from = p.choice(cover, if st.no_auto_cover { names.len() } else { ci.unwrap_or(names.len()) });
            p.row(s::SET_COVER, &cover_from, s::SET_COVER_HELP);
            let fill_way = p.choice(s::FILL_WAY_CHOICES.iter().map(|x| (*x).to_owned()).collect(), usize::from(st.fill_right_away));
            p.row(s::SET_FILL_WAY, &fill_way, s::SET_FILL_WAY_HELP);
            let past_whats_in = p.choice(s::PAST_WHATS_IN_CHOICES.iter().map(|x| (*x).to_owned()).collect(), usize::from(st.short_when_unripe));
            p.row(s::SET_PAST_WHATS_IN, &past_whats_in, s::SET_PAST_WHATS_IN_HELP);
            let ripe_first = p.check(s::SET_RIPE_FIRST, !st.no_ripe_first);
            p.wide(&ripe_first, s::SET_RIPE_FIRST_HELP);
            let remind = p.choice((0..=30).map(|d: i32| d.to_string()).collect(), st.default_remind_days.clamp(0, 30) as usize);
            p.row(s::SET_REMIND, &remind, s::SET_REMIND_HELP);
            let yearly_goal = p.check(s::SET_YEARLY_GOAL, !st.no_yearly_bill_goal_offer);
            p.wide(&yearly_goal, s::SET_YEARLY_GOAL_HELP);
            let holidays = p.check(s::SET_HOLIDAYS, st.uses_bank_holidays());
            p.wide(&holidays, s::SET_HOLIDAYS_HELP);
            let growth = p.choice(vec![s::SET_GROWTH_MILESTONES.into(), s::SET_GROWTH_FROM_START.into()], usize::from(st.tree_growth.as_deref() == Some("growth")));
            p.row(s::SET_GROWTH, &growth, s::HELP_GROWTH_STYLE);
            p.finish();
            BudgetTabs {
                opening,
                main_account,
                open_to,
                note_entered_by,
                look_ahead,
                count_income,
                style,
                cover_from,
                fill_way,
                past_whats_in,
                ripe_first,
                remind,
                yearly_goal,
                holidays,
                growth,
                open: open.into_iter().map(|a| a.0).collect(),
                baskets: names,
            }
        });

        // Money Grove's own settings.
        let p = Page::new(&tabs, s::TAB_STARTING);
        let startup = p.check(&crate::dialogs::bare(s::MENU_OPEN_AT_STARTUP), app.startup.as_deref() == Some(STARTUP_LAST));
        p.wide(&startup, s::HELP_OPEN_AT_STARTUP);
        let your_name = TextCtrl::builder(&p.panel).with_value(app.your_name.as_deref().unwrap_or("")).build();
        p.row(s::SET_YOUR_NAME, &your_name, s::SET_YOUR_NAME_HELP);
        p.finish();
        let p = Page::new(&tabs, s::TAB_SOUNDS);
        let sounds_on = p.check(&crate::dialogs::bare(s::MENU_SOUNDS_ON), !app.sounds_muted);
        p.wide(&sounds_on, s::HELP_SOUNDS_ON);
        let alt = p.check(&crate::dialogs::bare(s::MENU_ALT_SOUNDS), app.alt_sounds);
        p.wide(&alt, s::HELP_ALT_SOUNDS);
        let words = p.choice(
            s::SOUND_WORDS_CHOICES.iter().map(|x| (*x).to_owned()).collect(),
            s::SOUND_WORDS_VALUES.iter().position(|v| *v == app.sound_words.as_deref().unwrap_or(s::SOUND_WORDS_ALL)).unwrap_or(0),
        );
        p.row(s::SET_SOUND_WORDS, &words, s::SET_SOUND_WORDS_HELP);
        // Speech: the screen reader, or Money Grove's own voice, and which voice.
        let modes = voice_modes::ALL;
        let voice_mode = p.choice(
            s::VOICE_MODE_CHOICES.iter().map(|x| (*x).to_owned()).collect(),
            modes.iter().position(|m| *m == app.voice_mode.as_deref().unwrap_or("")).unwrap_or(0),
        );
        p.row(s::SET_VOICE_MODE, &voice_mode, s::SET_VOICE_MODE_HELP);
        let voices = crate::own_voice::voice_names();
        let voice_items: Vec<String> = std::iter::once(s::WINDOWS_DEFAULT_VOICE.to_owned()).chain(voices.iter().cloned()).collect();
        let at = |name: &Option<String>| name.as_ref().and_then(|n| voices.iter().position(|v| v == n)).map_or(0, |i| i + 1);
        let voice_name = p.choice(voice_items.clone(), at(&app.voice_name));
        p.row(s::SET_VOICE_NAME, &voice_name, if voices.is_empty() { s::NO_VOICES_HELP } else { s::SET_VOICE_NAME_HELP });
        let backup_voice = p.choice(voice_items, at(&app.backup_voice_name));
        p.row(s::SET_BACKUP_VOICE, &backup_voice, s::SET_BACKUP_VOICE_HELP);
        let voice_rate = p.choice((-10..=10).map(s::rate_choice).collect(), (app.voice_rate.clamp(-10, 10) + 10) as usize);
        p.row(s::SET_VOICE_RATE, &voice_rate, s::SET_VOICE_RATE_HELP);
        let voice_volume = p.choice((1..=10).map(|i| s::volume_choice(i * 10)).collect(), (app.voice_volume / 10 - 1).clamp(0, 9) as usize);
        p.row(s::SET_VOICE_VOLUME, &voice_volume, s::SET_VOICE_VOLUME_HELP);
        let try_voice = Button::builder(&p.panel).with_label(s::TRY_VOICE_BUTTON).build();
        p.wide(&try_voice, s::TRY_VOICE_HELP);
        let voice_from = {
            let voices = voices.clone();
            move |st: &mut AppSettings| {
                st.voice_mode = Some(modes[pick(&voice_mode).min(2)].to_owned());
                st.voice_name = pick(&voice_name).checked_sub(1).and_then(|i| voices.get(i).cloned());
                st.backup_voice_name = pick(&backup_voice).checked_sub(1).and_then(|i| voices.get(i).cloned());
                st.voice_rate = pick(&voice_rate) as i32 - 10;
                st.voice_volume = (pick(&voice_volume) as i32 + 1) * 10;
            }
        };
        {
            let (voice_from, before) = (voice_from.clone(), app.clone());
            try_voice.on_click(move |_| {
                // Heard in the voice chosen, then everything goes back until Save.
                let mut probe = before.clone();
                voice_from(&mut probe);
                probe.voice_mode = Some(voice_modes::OWN.to_owned());
                let was = crate::own_voice::active();
                crate::own_voice::apply_quietly(&probe);
                crate::own_voice::speak(s::TRY_VOICE_SAMPLE, true, true);
                crate::own_voice::restore_after_try(&before, was);
            });
        }
        p.finish();

        // Greys out what doesn't apply, as the choices change.
        if let Some(t) = &budget_tabs {
            let (opening, main_account, style, cover_from, fill_way, past_whats_in, ripe_first) = (t.opening, t.main_account, t.style, t.cover_from, t.fill_way, t.past_whats_in, t.ripe_first);
            let (has_open, has_baskets) = (!t.open.is_empty(), !t.baskets.is_empty());
            let update = move || {
                main_account.enable(pick(&opening) == 2 && has_open);
                let is_baskets = s::STYLE_VALUES[pick(&style).min(s::STYLE_VALUES.len() - 1)] == budget_styles::BASKETS;
                cover_from.enable(is_baskets && has_baskets);
                fill_way.enable(is_baskets);
                past_whats_in.enable(is_baskets && pick(&fill_way) == 0);
                ripe_first.enable(is_baskets);
            };
            update();
            let u = update.clone();
            opening.on_selection_changed(move |_| u());
            let u = update.clone();
            style.on_selection_changed(move |_| u());
            fill_way.on_selection_changed(move |_| update());
        }

        outer.add(&tabs, 1, SizerFlag::Expand | SizerFlag::All, 10);
        let (save, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, s::SAVE_BUTTON);
        wx_utils::add_ok_cancel_footer(outer, save, cancel);
        dialog.set_sizer_and_fit(outer, true);
        dialog.centre();
        start_at(&tabs);
        let saved = dialog.show_modal() == ID_OK;
        if !saved {
            dialog.destroy();
            return;
        }

        // Money Grove's own settings.
        {
            let mut st = self.settings.borrow_mut();
            st.startup = Some(if startup.is_checked() { STARTUP_LAST } else { STARTUP_NOTHING }.to_owned());
            let name = your_name.get_value().trim().to_owned();
            st.your_name = (!name.is_empty()).then_some(name);
            st.sounds_muted = !sounds_on.is_checked();
            st.alt_sounds = alt.is_checked();
            st.sound_words = Some(s::SOUND_WORDS_VALUES[pick(&words).min(s::SOUND_WORDS_VALUES.len() - 1)].to_owned());
            voice_from(&mut st);
            crate::sounds_ui::apply(&st);
            crate::own_voice::apply(&st);
            storage::save_app_settings(&st);
        }

        // The budget's: one undoable step, only if something changed.
        let mut budget_changed = false;
        if let (Some(b), Some(t)) = (&b, &budget_tabs) {
            let mut new = b.settings.clone();
            let apply = |x: &mut BudgetSettings| {
                let mut mode = OPENING_MODES[pick(&t.opening).min(2)];
                if mode == opening_speech::MAIN_ACCOUNT && t.open.is_empty() {
                    mode = opening_speech::COMBINATION;
                }
                x.opening_speech = Some(mode.to_owned());
                if mode == opening_speech::MAIN_ACCOUNT {
                    x.main_account_id = Some(t.open[pick(&t.main_account).min(t.open.len() - 1)].clone());
                }
                let oi = pick(&t.open_to);
                x.open_to = match oi {
                    0 => None,
                    1 => Some(OPEN_TO_HOME.to_owned()),
                    i => t.open.get(i - 2).cloned(),
                };
                x.note_entered_by = t.note_entered_by.is_checked();
                x.look_ahead_days = pick(&t.look_ahead) as i32 + 2;
                x.count_expected_income = t.count_income.is_checked();
                if t.cover_from.is_enabled() {
                    let i = pick(&t.cover_from);
                    if i < t.baskets.len() {
                        x.cover_from = Some(t.baskets[i].clone());
                        x.no_auto_cover = false;
                    } else {
                        x.no_auto_cover = true;
                    }
                }
                x.default_remind_days = pick(&t.remind) as i32;
                x.no_yearly_bill_goal_offer = !t.yearly_goal.is_checked();
                x.tree_growth = (pick(&t.growth) == 1).then(|| "growth".to_owned());
                x.bank_holidays = Some(t.holidays.is_checked());
                x.fill_right_away = pick(&t.fill_way) == 1;
                x.short_when_unripe = pick(&t.past_whats_in) == 1;
                x.no_ripe_first = !t.ripe_first.is_checked();
            };
            apply(&mut new);
            // "Not yet chosen" holidays read as their default, so only a real change counts.
            let mut old = b.settings.clone();
            old.bank_holidays = Some(old.uses_bank_holidays());
            if format!("{new:?}") != format!("{old:?}") {
                budget_changed = true;
                self.change(s::UNDO_SETTINGS, None, move |b| b.settings = new);
            }
            let chosen = s::STYLE_VALUES[pick(&t.style).min(s::STYLE_VALUES.len() - 1)];
            if chosen != baskets::style(b) {
                self.set_my_style(chosen);
            }
        }
        dialog.destroy();
        self.update_checks();
        self.refresh();
        say(if budget_changed { s::SETTINGS_SAVED_UNDO } else { s::SETTINGS_SAVED });
    }
}
