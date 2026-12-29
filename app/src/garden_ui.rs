//! The garden panel beside the list: the picture, the bird's trips, and the Pictures menu's commands.
//! The picture is drawn by the core (moneygrove_core::garden) and shown as a still image that never takes the
//! keyboard focus; W says everything in it.

use crate::{App, dialogs, sounds_ui, speech::say};
use moneygrove_core::{
    garden::{self, Fonts, Options, Scene, Trip},
    model::Txn,
    money, pictures, s, storage,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;
use tiny_skia::Pixmap;
use wxdragon::prelude::*;

pub struct Garden {
    pub host: ScrolledWindow,
    pic: StaticBitmap,
    timer: Timer<ScrolledWindow>,
    fonts: Option<Fonts>,
    state: RefCell<State>,
}

#[derive(Default)]
struct State {
    scene: Option<Scene>,
    /// The picture without the bird, drawn once for each change, and its scale.
    base: Option<Pixmap>,
    scale: f32,
    trip: Option<(Trip, Instant)>,
    trouble: bool,
    shown: bool,
    /// A sound for when the bird lands: the drop of water into the pond.
    on_landing: Option<crate::sounds::Sound>,
    width: i32,
}

/// The fonts the picture's words are drawn in, from Windows' own font folder.
fn load_fonts() -> Option<Fonts> {
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let f = |n: &str| format!("{dir}\\Fonts\\{n}");
    let (a, b, c, d) = (f("segoeui.ttf"), f("segoeuib.ttf"), f("arial.ttf"), f("arialbd.ttf"));
    Fonts::load(&[(&a, &b), (&c, &d)])
}

impl Garden {
    pub fn new(parent: &Panel) -> Self {
        let host = ScrolledWindow::builder(parent).build();
        host.set_scroll_rate(0, 20);
        // Never a stop for Tab or the screen reader: the picture is for looking at, and W says what's in it.
        host.set_can_focus(false);
        // It must start with a picture: a single dot the window color, replaced as soon as the garden is drawn.
        let blank = Bitmap::from_rgba(&[255, 255, 255, 0], 1, 1).expect("a one-dot picture");
        let pic = StaticBitmap::builder(&host).with_bitmap(Some(blank)).build();
        pic.set_can_focus(false);
        crate::winsys::set_accessible_name(pic.get_handle(), s::GARDEN_NAME);
        let timer = Timer::new(&host);
        host.show(false);
        Self { host, pic, timer, fonts: load_fonts(), state: RefCell::new(State::default()) }
    }

    pub fn wire(&self) {
        self.timer.on_tick(|_| {
            if let Some(app) = crate::running() {
                app.garden.tick(&app);
            }
        });
    }

    /// The bird's trip, or its hop home after a save, now under way.
    fn start_trip(&self, app: &App, trip: Trip) {
        let motion_off = app.settings.borrow().motion_off;
        let started = if motion_off { Instant::now().checked_sub(std::time::Duration::from_secs_f64(garden::TRIP_SECONDS)).unwrap_or_else(Instant::now) } else { Instant::now() };
        if !motion_off && !trip.nothing {
            crate::sounds::play(crate::sounds::Sound::BirdFlight);
        }
        self.state.borrow_mut().trip = Some((trip, started));
        self.timer.start(33, false);
        self.show_frame();
    }

    fn tick(&self, _app: &App) {
        let landed = self.state.borrow().trip.as_ref().is_some_and(|(_, t)| t.elapsed().as_secs_f64() >= garden::TRIP_SECONDS);
        if landed && let Some(sound) = self.state.borrow_mut().on_landing.take() {
            crate::sounds::play(sound);
        }
        let over = self.state.borrow().trip.as_ref().is_none_or(|(_, t)| t.elapsed().as_secs_f64() > garden::TRIP_SECONDS + garden::STAY_SECONDS);
        if over {
            self.timer.stop();
            self.state.borrow_mut().trip = None;
        }
        self.show_frame();
    }

    /// Puts the picture on screen: the drawn garden, with the bird where it is now.
    fn show_frame(&self) {
        let st = self.state.borrow();
        let (Some(scene), Some(base)) = (st.scene.as_ref(), st.base.as_ref()) else { return };
        let mut pm = base.clone();
        let k = st.scale;
        let bird_off = crate::running().is_some_and(|a| a.settings.borrow().bird_off);
        if !bird_off {
            match &st.trip {
                Some((trip, started)) => {
                    let secs = started.elapsed().as_secs_f64();
                    let t = (secs / garden::TRIP_SECONDS).min(1.0);
                    let at = scene.bird_at(Some(trip), t, st.trouble);
                    let flying = t < 1.0;
                    let carrying = (flying && !trip.nothing).then_some(trip.drop);
                    scene.draw_bird(&mut pm, k, at, if flying { garden::flap(secs) } else { 0.0 }, carrying);
                    if !flying && let (Some(label), Some(fonts)) = (trip.label.as_deref(), self.fonts.as_ref()) {
                        scene.draw_trip_label(&mut pm, fonts, k, label, at);
                    }
                }
                None => {
                    let at = scene.bird_at(None, 1.0, st.trouble);
                    scene.draw_bird(&mut pm, k, at, 0.0, None);
                }
            }
        }
        let data = garden::rgba(&pm);
        if let Some(bmp) = Bitmap::from_rgba(&data, pm.width(), pm.height()) {
            self.pic.set_bitmap(&bmp);
        }
    }

    /// How much bigger than the base size to draw: the text size, doubled for Larger pictures.
    fn wanted_scale(&self, app: &App) -> f32 {
        let dpi = self.host.from_dip_int(100) as f32 / 100.0;
        let points = app.frame.get_font().map(|f| f.get_point_size()).unwrap_or(9).max(1) as f32;
        let text = (dpi * points / 9.0).max(1.0);
        text * if app.settings.borrow().larger_pictures { 2.0 } else { 1.0 }
    }

    /// The panel's width: wide enough for two trees side by side, up to just under half the window.
    pub fn wanted_width(&self, app: &App) -> i32 {
        let window = app.frame.get_client_size().width;
        let want = (garden::WANTED_WIDTH * self.wanted_scale(app)).ceil() as i32 + 20;
        want.min((window as f32 * 0.48) as i32).max(160)
    }

    /// Shows or hides the panel and draws the garden again for the budget as it is now.
    pub fn update(&self, app: &App) {
        let st = app.settings.borrow();
        let show = !st.pictures_off && app.with_budget(|b| b.open_accounts().next().is_some()).unwrap_or(false);
        let numbers_only = st.tree_numbers_only;
        let bird_off = st.bird_off;
        let dark_choice = st.dark_mode.clone();
        drop(st);
        let was = self.state.borrow().shown;
        if was != show {
            self.host.show(show);
            self.state.borrow_mut().shown = show;
        }
        if !show {
            self.timer.stop();
            let mut s = self.state.borrow_mut();
            s.trip = None;
            s.scene = None;
            s.base = None;
            if was {
                app.relayout();
            }
            return;
        }
        let width = self.wanted_width(app);
        if self.state.borrow().width != width || !was {
            self.host.set_min_size(Size::new(width, -1));
            self.state.borrow_mut().width = width;
            app.relayout();
        }
        let k = self.wanted_scale(app);
        let colors = garden::colors_for(is_dark(dark_choice.as_deref()), high_contrast());
        let trouble = self.state.borrow().trouble;
        let opts = Options { colors, numbers_only, bird_off, save_trouble: trouble };
        // Laid out for the panel's inside width, less the scroll bar, at the base size.
        let inside = (self.host.get_client_size().width.max(width - 20) - 4).max(100) as f32 / k;
        let Some(scene) = app.with_budget(|b| garden::layout(b, &opts, inside)) else { return };
        let (w, h) = ((scene.width * k).ceil() as u32, (scene.height * k).ceil() as u32 + 10);
        let Some(mut base) = scene.render(k, w, h) else { return };
        if let Some(fonts) = self.fonts.as_ref() {
            scene.draw_labels(&mut base, fonts, k);
        }
        {
            let mut s = self.state.borrow_mut();
            s.scene = Some(scene);
            s.base = Some(base);
            s.scale = k;
        }
        self.show_frame();
        self.pic.set_size(Size::new(w as i32, h as i32));
        let (_, y) = self.host.get_view_start();
        self.host.set_scrollbars(wxdragon::widgets::scrolled_window::ScrollBarConfig {
            pixels_per_unit_x: 0,
            pixels_per_unit_y: 20,
            no_units_x: 0,
            no_units_y: (h as i32 + 19) / 20,
            x_pos: 0,
            y_pos: y,
            no_refresh: false,
        });
    }

    /// The last save worked or didn't: a twig comes loose from the nest until a save works again.
    pub fn set_trouble(&self, app: &App, trouble: bool) {
        if self.state.borrow().trouble == trouble {
            return;
        }
        self.state.borrow_mut().trouble = trouble;
        self.update(app);
    }

    /// Ctrl+S worked: the bird hops down into its nest, and "Saved" shows for a moment.
    pub fn settle(&self, app: &App) {
        if !self.ready(app) {
            return;
        }
        self.state.borrow_mut().on_landing = None;
        let trip = self.state.borrow().scene.as_ref().map(|s| s.settle());
        if let Some(trip) = trip {
            self.start_trip(app, trip);
        }
    }

    fn ready(&self, app: &App) -> bool {
        let st = app.settings.borrow();
        !st.bird_off && !st.pictures_off && self.state.borrow().shown && self.state.borrow().scene.is_some()
    }

    /// The bird's trip for a transaction: fruit to its basket, a drop between accounts, or fruit home to the
    /// account. Said after the next thing said, when pictures are spoken.
    pub fn bird_for(&self, app: &App, txn_id: &str) {
        if !self.ready(app) {
            return;
        }
        let Some((trip_args, said)) = app.with_budget(|b| {
            let t: &Txn = b.find_txn(Some(txn_id))?;
            let name = app.settings.borrow().bird_name.clone();
            let name = name.as_deref().filter(|n| !n.trim().is_empty());
            let acc = |id: &Option<String>| b.find_account(id.as_deref()).map(|a| a.name.clone()).unwrap_or_default();
            if t.is_transfer() {
                let partner = b.find_txn(t.link_id.as_deref())?;
                let (from, to) = if t.amount < rust_decimal::Decimal::ZERO { (t.account_id.clone(), partner.account_id.clone()) } else { (partner.account_id.clone(), t.account_id.clone()) };
                let said = s::bird_drop(name, &acc(&from), &acc(&to));
                Some(((Some(from), Some(to), None, true), said))
            } else if t.amount < rust_decimal::Decimal::ZERO {
                let basket = if t.category.trim().is_empty() { s::NO_CATEGORY.to_owned() } else { moneygrove_core::baskets::top_level(&t.category) };
                let said = s::bird_fruit_to(name, &basket);
                Some(((Some(t.account_id.clone()), None, Some(basket), false), said))
            } else {
                let said = s::bird_fruit_home(name, &acc(&t.account_id));
                Some(((None, Some(t.account_id.clone()), None, false), said))
            }
        })
        .flatten() else {
            return;
        };
        // Drawn again first, so the new transaction's fruit and baskets are where the bird goes.
        self.update(app);
        let (from, to, basket, drop) = trip_args;
        let trip = self.state.borrow().scene.as_ref().map(|s| s.trip(from.flatten().as_deref(), to.flatten().as_deref(), basket.as_deref(), drop));
        // The drop of water lands in the pond with its own sound when the bird gets there; the fruit's pluck
        // already plays when it's saved.
        self.state.borrow_mut().on_landing = drop.then_some(crate::sounds::Sound::BirdDrop);
        if let Some(trip) = trip {
            self.start_trip(app, trip);
        }
        if pictures::spoken() {
            crate::speech::after_next(None, &said);
        }
    }

    /// Everything in the picture, in words (W).
    pub fn describe(&self, app: &App) -> String {
        let st = app.settings.borrow();
        if st.pictures_off {
            return s::PICTURES_OFF_SAID.to_owned();
        }
        let trouble = self.state.borrow().trouble;
        let name = st.bird_name.clone();
        let bird_off = st.bird_off;
        drop(st);
        app.with_budget(|b| garden::describe(b, Some((bird_off, name.as_deref().filter(|n| !n.trim().is_empty()))), trouble)).unwrap_or_default()
    }
}

/// Whether to use dark colors: the choice in Dark colors, or what Windows is set to.
pub fn is_dark(choice: Option<&str>) -> bool {
    match choice.unwrap_or("") {
        "dark" => true,
        "light" => false,
        _ => wxdragon::appearance::is_system_dark_mode(),
    }
}

/// Windows high contrast, with its window and text colors, when it's on.
#[cfg(windows)]
pub fn high_contrast() -> Option<([u8; 3], [u8; 3])> {
    use windows_sys::Win32::Graphics::Gdi::{COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor};
    use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETHIGHCONTRAST, SystemParametersInfoW};
    let mut hc = HIGHCONTRASTW { cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32, dwFlags: 0, lpszDefaultScheme: std::ptr::null_mut() };
    let ok = unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, hc.cbSize, &mut hc as *mut _ as *mut _, 0) };
    if ok == 0 || hc.dwFlags & HCF_HIGHCONTRASTON == 0 {
        return None;
    }
    let rgb = |c: u32| [(c & 0xff) as u8, ((c >> 8) & 0xff) as u8, ((c >> 16) & 0xff) as u8];
    unsafe { Some((rgb(GetSysColor(COLOR_WINDOW)), rgb(GetSysColor(COLOR_WINDOWTEXT)))) }
}

#[cfg(not(windows))]
pub fn high_contrast() -> Option<([u8; 3], [u8; 3])> {
    None
}

impl App {
    pub fn update_garden(&self) {
        self.garden.update(self);
    }

    /// W: everything in the picture.
    pub fn describe_picture(&self) {
        say(&self.garden.describe(self));
    }

    fn save_picture_settings(&self) {
        let st = self.settings.borrow();
        sounds_ui::apply(&st);
        storage::save_app_settings(&st);
        drop(st);
        self.update_checks();
        self.update_garden();
    }

    fn toggle(&self, label: &str, get: fn(&storage::AppSettings) -> bool, set: fn(&mut storage::AppSettings, bool), shown_on: fn(bool) -> bool) {
        let now = {
            let mut st = self.settings.borrow_mut();
            let v = !get(&st);
            set(&mut st, v);
            v
        };
        self.save_picture_settings();
        say(&s::on_off(&dialogs::bare(label), shown_on(now)));
    }

    pub fn toggle_pictures(&self) {
        let off = {
            let mut st = self.settings.borrow_mut();
            st.pictures_off = !st.pictures_off;
            st.pictures_off
        };
        self.save_picture_settings();
        say(s::pictures_said(!off));
    }

    pub fn toggle_speak_pictures(&self) {
        self.toggle(s::MENU_SPEAK_PICTURES, |s| s.pictures_silent, |s, v| s.pictures_silent = v, |v| !v);
    }
    pub fn toggle_motion(&self) {
        self.toggle(s::MENU_MOTION, |s| s.motion_off, |s, v| s.motion_off = v, |v| !v);
    }
    pub fn toggle_bird(&self) {
        self.toggle(s::MENU_BIRD, |s| s.bird_off, |s, v| s.bird_off = v, |v| !v);
    }
    pub fn toggle_larger_pictures(&self) {
        self.toggle(s::MENU_LARGER_PICTURES, |s| s.larger_pictures, |s, v| s.larger_pictures = v, |v| v);
    }
    pub fn toggle_tree_numbers(&self) {
        self.toggle(s::MENU_TREE_NUMBERS, |s| s.tree_numbers_only, |s, v| s.tree_numbers_only = v, |v| v);
    }

    pub fn choose_dark_mode(&self) {
        let current = self.settings.borrow().dark_mode.clone().unwrap_or_default();
        let at = s::DARK_MODE_VALUES.iter().position(|v| *v == current).unwrap_or(0);
        let Some(i) = dialogs::choose(&self.frame, s::DARK_MODE_TITLE, s::DARK_MODE_QUESTION, &s::DARK_MODE_CHOICES, at, None) else { return };
        let mode = s::DARK_MODE_VALUES[i];
        self.settings.borrow_mut().dark_mode = (!mode.is_empty()).then(|| mode.to_owned());
        self.save_picture_settings();
        say(&s::dark_mode_said(mode, is_dark(Some(mode)), high_contrast().is_some()));
    }

    pub fn name_bird(&self) {
        let now = self.settings.borrow().bird_name.clone().unwrap_or_default();
        let Some(name) = dialogs::text(&self.frame, s::BIRD_NAME_TITLE, s::BIRD_NAME_LABEL, &now) else { return };
        let name = name.trim().to_owned();
        self.settings.borrow_mut().bird_name = (!name.is_empty()).then(|| name.clone());
        self.save_picture_settings();
        say(&s::bird_named(&name));
    }

    /// The account the tree commands work on: the account screen's, or the one chosen on Home.
    fn account_for_pictures(&self) -> Option<String> {
        self.context_account(false)
    }

    pub fn toggle_growing(&self) {
        let Some(id) = self.account_for_pictures() else {
            dialogs::info(&self.frame, s::CHOOSE_ACCOUNT_FOR_PICTURES);
            return;
        };
        let Some(on) = self.with_budget(|b| b.find_account(Some(&id)).map(|a| !a.growing)).flatten() else { return };
        let aid = id.clone();
        self.change(s::UNDO_SETTING, (self.area.get() == crate::Area::Home).then(|| id.clone()), move |b| {
            if let Some(a) = b.find_account_mut(&aid) {
                a.growing = on;
            }
        });
        if let Some(said) = self.with_budget(|b| b.find_account(Some(&id)).map(|a| s::growing_said(a, on))).flatten() {
            say(&said);
        }
    }

    pub fn toggle_growth_style(&self) {
        let style = self.with_budget(|b| if b.settings.tree_growth.as_deref() == Some("growth") { None } else { Some("growth".to_owned()) }).flatten();
        let on = style.is_some();
        self.change(s::UNDO_SETTING, None, move |b| b.settings.tree_growth = style);
        self.update_checks();
        say(&s::on_off(&dialogs::bare(s::MENU_GROWTH_STYLE), on));
    }

    pub fn edit_milestones(&self) {
        let Some(id) = self.account_for_pictures() else {
            dialogs::info(&self.frame, s::CHOOSE_ACCOUNT_FOR_PICTURES);
            return;
        };
        let Some((name, has_goal, m, intro)) = self
            .with_budget(|b| {
                let a = b.find_account(Some(&id))?;
                let has_goal = b.goals.iter().any(|g| g.account_id.as_deref() == Some(a.id.as_str()) && g.kind != moneygrove_core::model::goal_kinds::BILL && g.target > rust_decimal::Decimal::ZERO);
                Some((a.name.clone(), has_goal, pictures::milestones(b, a), s::milestones_intro(a)))
            })
            .flatten()
        else {
            return;
        };
        if has_goal {
            dialogs::info(&self.frame, &s::milestones_have_goal(&name));
            return;
        }
        let dialog = Dialog::builder(&self.frame, &s::milestones_title(&name)).build();
        let mut rows = dialogs::Rows::new(dialog);
        rows.text(&intro);
        let boxes: Vec<TextCtrl> = (0..3).map(|i| TextCtrl::builder(&dialog).with_value(&money::for_editing(m[i])).build()).collect();
        for (label, b) in [s::SPROUT_LABEL, s::SMALL_TREE_LABEL, s::FULL_TREE_LABEL].iter().zip(&boxes) {
            rows.row(label, b);
        }
        let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, "OK");
        rows.finish(ok, cancel);
        dialogs::start_at(&boxes[0]);
        let chosen = loop {
            if dialog.show_modal() != ID_OK {
                break None;
            }
            let mut v = [rust_decimal::Decimal::ZERO; 3];
            let mut bad = None;
            for i in 0..3 {
                match money::try_parse(&boxes[i].get_value()) {
                    Some(x) if x > rust_decimal::Decimal::ZERO => v[i] = x,
                    _ => {
                        bad = Some((i, s::NEED_AMOUNT));
                        break;
                    }
                }
            }
            if bad.is_none() && !(v[0] < v[1] && v[1] < v[2]) {
                bad = Some((1, s::MILESTONES_ORDER));
            }
            match bad {
                Some((i, why)) => {
                    dialogs::problem(&dialog, why);
                    boxes[i].set_focus();
                }
                None => break Some(v),
            }
        };
        dialog.destroy();
        let Some(v) = chosen else { return };
        let text = pictures::format_milestones(&v);
        self.change(s::UNDO_SETTING, None, move |b| {
            if let Some(a) = b.find_account_mut(&id) {
                a.tree_milestones = Some(text);
            }
        });
        say(s::MILESTONES_SAVED);
    }

    /// Ctrl+Alt+P: the picture choices in one small window; each change works straight away, Cancel puts them back.
    pub fn quick_pictures(self: &Rc<Self>) {
        let before = self.settings.borrow().clone();
        let dialog = Dialog::builder(&self.frame, s::QUICK_PICTURES_TITLE).build();
        let mut rows = dialogs::Rows::new(dialog);
        rows.text(s::QUICK_SETTINGS_INTRO);
        let me = self.clone();
        let change: Rc<dyn Fn(&dyn Fn(&mut storage::AppSettings))> = Rc::new(move |f| {
            f(&mut me.settings.borrow_mut());
            me.save_picture_settings();
        });
        let boxed = |rows: &mut dialogs::Rows, label: &str, help: &str, on: bool, set: fn(&mut storage::AppSettings, bool)| -> CheckBox {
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
        let first = boxed(&mut rows, s::MENU_SHOW_PICTURES, s::HELP_SHOW_PICTURES, !before.pictures_off, |st, v| st.pictures_off = !v);
        boxed(&mut rows, s::MENU_LARGER_PICTURES, s::HELP_LARGER_PICTURES, before.larger_pictures, |st, v| st.larger_pictures = v);
        let dark = Choice::builder(&dialog).build();
        for c in s::DARK_MODE_CHOICES {
            dark.append(c);
        }
        dark.set_selection(s::DARK_MODE_VALUES.iter().position(|v| *v == before.dark_mode.clone().unwrap_or_default()).unwrap_or(0) as u32);
        dark.set_tooltip(s::HELP_DARK_MODE);
        rows.row(s::SET_DARK, &dark);
        {
            let change = change.clone();
            dark.on_selection_changed(move |_| {
                let i = dark.get_selection().unwrap_or(0) as usize;
                let mode = s::DARK_MODE_VALUES[i.min(2)];
                change(&|st| st.dark_mode = (!mode.is_empty()).then(|| mode.to_owned()));
            });
        }
        boxed(&mut rows, s::MENU_MOTION, s::HELP_MOTION, !before.motion_off, |st, v| st.motion_off = !v);
        boxed(&mut rows, s::MENU_BIRD, s::HELP_BIRD, !before.bird_off, |st, v| st.bird_off = !v);
        let name = TextCtrl::builder(&dialog).with_value(before.bird_name.as_deref().unwrap_or("")).build();
        name.set_tooltip(s::HELP_BIRD_NAME);
        rows.row(s::SET_BIRD_NAME, &name);
        boxed(&mut rows, s::MENU_TREE_NUMBERS, s::HELP_TREE_NUMBERS, before.tree_numbers_only, |st, v| st.tree_numbers_only = v);
        boxed(&mut rows, s::MENU_SPEAK_PICTURES, s::HELP_SPEAK_PICTURES, !before.pictures_silent, |st, v| st.pictures_silent = !v);
        let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, "OK");
        rows.finish(ok, cancel);
        dialogs::start_at(&first);
        let kept = dialog.show_modal() == ID_OK;
        let typed = name.get_value().trim().to_owned();
        dialog.destroy();
        if kept {
            if typed != self.settings.borrow().bird_name.clone().unwrap_or_default() {
                change(&|st| st.bird_name = (!typed.is_empty()).then(|| typed.clone()));
            }
        } else {
            *self.settings.borrow_mut() = before;
            self.save_picture_settings();
        }
    }
}
