//! Money Grove's own voice. When the screen reader misbehaves (or isn't there), Money Grove can speak for
//! itself with a Windows voice: everything it would say, and everything a screen reader would read in its
//! windows (the window that opens, the field you move to and its value, the row you arrow to, what you type,
//! the menus). As in the C# Money Grove.
//!
//! Speak with (Settings, Sounds): the screen reader (the default), Money Grove's own voice, or its own voice
//! whenever no screen reader is running. Control Alt V switches between the screen reader and the own voice
//! from anywhere, even in the middle of a form. Control stops the voice; Control Alt F says where you are.
//!
//! The voice is a Windows voice: the classic voices and the newer ones Narrator uses (through prism). What's
//! on screen is read with Windows' own messages to its controls, since wxWidgets uses real Windows controls.

use std::cell::{Cell, RefCell};
use std::time::Instant;

use moneygrove_core::{
    s,
    storage::{AppSettings, voice_modes},
};
use prismer::{Backend, BackendId, Prism};

use crate::sounds::{self, Sound};

type Hwnd = *mut std::ffi::c_void;

struct Engines {
    sapi: Option<Backend<'static>>,
    one_core: Option<Backend<'static>>,
}

/// A voice: which engine, and its number there.
#[derive(Clone)]
struct VoiceRef {
    name: String,
    one_core: bool,
    index: usize,
}

thread_local! {
    static ENGINES: Engines = {
        let prism: Option<&'static Prism> = Prism::new().ok().map(|p| &*Box::leak(Box::new(p)));
        let make = |id: BackendId| prism.and_then(|p| p.create(id).ok()).filter(|b| b.initialize().is_ok());
        Engines { sapi: make(BackendId::SAPI), one_core: make(BackendId::ONE_CORE) }
    };
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static SCREEN_READER: Cell<bool> = const { Cell::new(true) };
    static MODE: RefCell<String> = const { RefCell::new(String::new()) };
    static WANTED: RefCell<String> = const { RefCell::new(String::new()) };
    static BACKUP: RefCell<String> = const { RefCell::new(String::new()) };
    static RATE: Cell<i32> = const { Cell::new(0) };
    static VOLUME: Cell<i32> = const { Cell::new(100) };
    /// The voice speaking now ("" is Windows' default).
    static CURRENT: RefCell<Option<String>> = const { RefCell::new(None) };
    static USING_BACKUP: Cell<bool> = const { Cell::new(false) };
    static WANTED_FAILED: Cell<Option<Instant>> = const { Cell::new(None) };
    static MESSAGE_AT: Cell<Option<Instant>> = const { Cell::new(None) };
    static NAMES: RefCell<std::collections::HashMap<usize, String>> = RefCell::new(std::collections::HashMap::new());
    static CHECKS: RefCell<Vec<(usize, wxdragon::widgets::CheckListBox)>> = const { RefCell::new(Vec::new()) };
    static TIMER: RefCell<Option<wxdragon::timer::Timer<wxdragon::widgets::Panel>>> = const { RefCell::new(None) };
}

static NET_UP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static NET_CHANGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static NET_CHECKING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Is Money Grove speaking for itself right now?
pub fn active() -> bool {
    ACTIVE.with(Cell::get)
}

/// The voices on this computer: the classic ones, then the newer ones (as Narrator has them).
fn voices() -> Vec<VoiceRef> {
    let mut list: Vec<VoiceRef> = Vec::new();
    ENGINES.with(|e| {
        for (engine, one_core) in [(&e.sapi, false), (&e.one_core, true)] {
            let Some(b) = engine else { continue };
            let _ = b.refresh_voices();
            for i in 0..b.voice_count().unwrap_or(0) {
                if let Ok(name) = b.voice_name(i)
                    && !list.iter().any(|v| v.name == name)
                {
                    list.push(VoiceRef { name, one_core, index: i });
                }
            }
        }
    });
    list
}

/// The names of the voices on this computer.
pub fn voice_names() -> Vec<String> {
    voices().into_iter().map(|v| v.name).collect()
}

/// Voices that need the internet say so in their names: "Microsoft Aria Online", and the high-definition
/// natural voices ("Microsoft Ava (Natural HD)"), which are spoken on Microsoft's servers.
fn is_online(name: &str) -> bool {
    let n = name.to_lowercase();
    n.contains("online") || n.contains("natural hd") || n.contains("(hd)")
}

/// The voice that actually speaks for a name: that voice when it's on this computer; for the backup, the
/// backup if it's here, or else the first voice that isn't the chosen one (Windows' own voices come first).
fn real_voice(all: &[VoiceRef], target: &str, wanted: &str) -> Option<VoiceRef> {
    all.iter()
        .find(|v| !target.is_empty() && v.name == target)
        .or_else(|| (target != wanted || target.is_empty()).then(|| all.iter().find(|v| v.name != wanted)).flatten())
        .cloned()
}

/// Which voice to speak with: the chosen one, unless it's missing, needs the internet while it's down, or
/// failed in the last minute; then the backup ("" is Windows' default voice).
pub fn pick(wanted: &str, wanted_exists: bool, net_up: bool, failed_recently: bool, backup: &str) -> String {
    if wanted.is_empty() {
        return String::new();
    }
    let ok = wanted_exists && !failed_recently && (!is_online(wanted) || net_up);
    if ok { wanted.to_owned() } else { backup.to_owned() }
}

/// Uses the settings: which voice, how fast (-10 to 10) and how loud (0 to 100), and which way to speak.
pub fn apply(app: &AppSettings) {
    WANTED.with(|w| *w.borrow_mut() = app.voice_name.clone().unwrap_or_default());
    BACKUP.with(|w| *w.borrow_mut() = app.backup_voice_name.clone().unwrap_or_default());
    RATE.with(|r| r.set(app.voice_rate.clamp(-10, 10)));
    VOLUME.with(|v| v.set(app.voice_volume.clamp(0, 100)));
    MODE.with(|m| *m.borrow_mut() = app.voice_mode.clone().unwrap_or_default());
    WANTED_FAILED.with(|f| f.set(None));
    USING_BACKUP.with(|u| u.set(false));
    CURRENT.with(|c| *c.borrow_mut() = None);
    let was = active();
    ACTIVE.with(|a| a.set(decide()));
    choose(false);
    if is_online(&WANTED.with(|w| w.borrow().clone())) {
        start_net_check();
    }
    if active() && !was {
        forget();
        speak(s::OWN_VOICE_ON, true, true);
    }
}

/// The voice settings alone, without switching the own voice on or off (for trying a voice).
pub fn apply_quietly(app: &AppSettings) {
    WANTED.with(|w| *w.borrow_mut() = app.voice_name.clone().unwrap_or_default());
    BACKUP.with(|w| *w.borrow_mut() = app.backup_voice_name.clone().unwrap_or_default());
    RATE.with(|r| r.set(app.voice_rate.clamp(-10, 10)));
    VOLUME.with(|v| v.set(app.voice_volume.clamp(0, 100)));
    WANTED_FAILED.with(|f| f.set(None));
    CURRENT.with(|c| *c.borrow_mut() = None);
    choose(false);
}

thread_local! {
    /// Words just given to the chosen voice, and when, until it's heard starting to say them.
    static PENDING: RefCell<Option<(Instant, String)>> = const { RefCell::new(None) };
    /// The saved voice, to go back to once a voice being tried has finished speaking.
    static RESTORE: RefCell<Option<AppSettings>> = const { RefCell::new(None) };
}

/// After trying a voice: the saved voice again, once the sample has been said.
pub fn restore_after_try(app: &AppSettings, _was_active: bool) {
    RESTORE.with(|r| *r.borrow_mut() = Some(app.clone()));
}

fn decide() -> bool {
    let mode = MODE.with(|m| m.borrow().clone());
    mode == voice_modes::OWN || (mode == voice_modes::AUTO && !SCREEN_READER.with(Cell::get))
}

/// The engine for the voice speaking now.
fn with_engine<R>(f: impl FnOnce(&Backend<'static>) -> R) -> Option<R> {
    let name = CURRENT.with(|c| c.borrow().clone()).unwrap_or_default();
    let one_core = !name.is_empty() && voices().iter().any(|v| v.name == name && v.one_core);
    ENGINES.with(|e| {
        let engine = if one_core { e.one_core.as_ref() } else { e.sapi.as_ref().or(e.one_core.as_ref()) };
        engine.map(f)
    })
}

/// Sets the voice to the one that should speak now; says so once when it changes to or from the backup.
/// True when the notice was started (so what follows doesn't cut it off).
fn choose(announce: bool) -> bool {
    let wanted = WANTED.with(|w| w.borrow().clone());
    let backup_name = BACKUP.with(|w| w.borrow().clone());
    let all = voices();
    let exists = wanted.is_empty() || all.iter().any(|v| v.name == wanted);
    let failed = WANTED_FAILED.with(Cell::get).is_some_and(|t| t.elapsed().as_secs() < 60);
    let net_up = NET_UP.load(std::sync::atomic::Ordering::Relaxed);
    let target = pick(&wanted, exists, net_up, failed, &backup_name);
    let backup = !wanted.is_empty() && target != wanted;
    // A backup that isn't on this computer (or none chosen) still means a different voice from the one that
    // isn't working: otherwise the engine would go on using the chosen voice and stay silent.
    let chosen = real_voice(&all, &target, &wanted);
    let target = chosen.as_ref().map(|v| v.name.clone()).unwrap_or(target);
    if CURRENT.with(|c| c.borrow().as_deref() != Some(target.as_str())) {
        CURRENT.with(|c| *c.borrow_mut() = Some(target.clone()));
        let rate = (RATE.with(Cell::get) + 10) as f32 / 20.0;
        let volume = VOLUME.with(Cell::get) as f32 / 100.0;
        ENGINES.with(|e| {
            for (engine, one_core) in [(&e.sapi, false), (&e.one_core, true)] {
                let Some(b) = engine else { continue };
                let _ = b.set_rate(rate);
                let _ = b.set_volume(volume);
                if let Some(v) = chosen.as_ref().filter(|v| v.one_core == one_core) {
                    let _ = b.set_voice(v.index);
                }
            }
        });
    }
    let mut said = false;
    if announce && backup != USING_BACKUP.with(Cell::get) {
        // A sound first, so the change is noticed even if the words are cut off by Control or typing.
        sounds::play(if backup { Sound::VoiceBackup } else { Sound::VoiceBack });
        let notice = if backup { s::using_backup_voice(&wanted, !net_up && is_online(&wanted)) } else { s::voice_is_back(&wanted) };
        said = with_engine(|b| b.speak(&notice, true).is_ok()).unwrap_or(false);
    }
    USING_BACKUP.with(|u| u.set(backup));
    said
}

/// For an online voice: checks every half minute whether the internet can be reached.
fn start_net_check() {
    if NET_CHECKING.swap(true, std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    std::thread::spawn(|| {
        use std::net::ToSocketAddrs;
        loop {
            let up = ("speech.platform.bing.com", 443)
                .to_socket_addrs()
                .ok()
                .and_then(|mut a| a.next())
                .is_some_and(|addr| std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(3)).is_ok());
            if NET_UP.swap(up, std::sync::atomic::Ordering::Relaxed) != up {
                NET_CHANGED.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            std::thread::sleep(std::time::Duration::from_secs(30));
        }
    });
}

fn is_speaking() -> bool {
    with_engine(|b| b.is_speaking().unwrap_or(false)).unwrap_or(false)
}

/// Says something. A message (something Money Grove tells you) cuts off whatever was being said when
/// `interrupt` is true. Reading the screen (a field, a row) waits for a message that has only just started,
/// so moving focus right after saving doesn't cut off "Saved".
pub fn speak(text: &str, interrupt: bool, message: bool) {
    if text.trim().is_empty() {
        return;
    }
    let mut interrupt = interrupt;
    if message {
        MESSAGE_AT.with(|m| m.set(Some(Instant::now())));
    } else if interrupt && MESSAGE_AT.with(Cell::get).is_some_and(|t| t.elapsed().as_millis() < 2500) && is_speaking() {
        interrupt = false;
    }
    if choose(true) {
        interrupt = false; // the notice about the backup voice was just started: don't cut it off
    }
    let text = crate::speech::spoken(text);
    let ok = with_engine(|b| b.speak(&text, interrupt).is_ok()).unwrap_or(false);
    // Some voices (an online voice with no internet) take the words and then say nothing: watched in tick.
    let wanted = WANTED.with(|w| w.borrow().clone());
    if ok && !wanted.is_empty() && CURRENT.with(|c| c.borrow().as_deref() == Some(wanted.as_str())) {
        PENDING.with(|p| *p.borrow_mut() = Some((Instant::now(), text.clone())));
    }
    if !ok {
        // The voice couldn't speak: try again with the backup voice, and give the chosen one a minute's rest.
        let wanted = WANTED.with(|w| w.borrow().clone());
        if !wanted.is_empty() && CURRENT.with(|c| c.borrow().as_deref() == Some(wanted.as_str())) {
            WANTED_FAILED.with(|f| f.set(Some(Instant::now())));
            choose(true);
            let _ = with_engine(|b| b.speak(&text, false));
        }
    }
}

pub fn stop() {
    let _ = with_engine(|b| b.stop());
}

/// Control Alt V: switch between the screen reader and Money Grove's own voice.
pub fn toggle() {
    let Some(app) = crate::running() else { return };
    let turn_on = !active();
    {
        let mut st = app.settings.borrow_mut();
        st.voice_mode = Some(if turn_on { voice_modes::OWN } else { voice_modes::SCREEN_READER }.to_owned());
        moneygrove_core::storage::save_app_settings(&st);
        MODE.with(|m| *m.borrow_mut() = st.voice_mode.clone().unwrap_or_default());
    }
    ACTIVE.with(|a| a.set(turn_on));
    if turn_on {
        forget();
        apply(&app.settings.borrow());
        ACTIVE.with(|a| a.set(true));
        speak(s::OWN_VOICE_ON, true, true);
        wxdragon::call_after(Box::new(say_focus));
    } else {
        stop();
        crate::speech::say(s::OWN_VOICE_OFF);
    }
}

/// Is a screen reader running? (JAWS, NVDA or Narrator, or anything that tells Windows it's one.)
#[cfg(windows)]
fn screen_reader_running() -> bool {
    #[repr(C)]
    struct Entry {
        size: u32,
        usage: u32,
        pid: u32,
        heap: usize,
        module: u32,
        threads: u32,
        parent: u32,
        priority: i32,
        flags: u32,
        exe: [u16; 260],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Hwnd;
        fn Process32FirstW(snap: Hwnd, e: *mut Entry) -> i32;
        fn Process32NextW(snap: Hwnd, e: *mut Entry) -> i32;
        fn CloseHandle(h: Hwnd) -> i32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SystemParametersInfoW(action: u32, param: u32, value: *mut std::ffi::c_void, ini: u32) -> i32;
    }
    // SAFETY: plain Windows calls with buffers sized as they ask.
    unsafe {
        let mut on: i32 = 0;
        if SystemParametersInfoW(0x0046, 0, &mut on as *mut i32 as *mut std::ffi::c_void, 0) != 0 && on != 0 {
            return true;
        }
        let snap = CreateToolhelp32Snapshot(2, 0);
        if snap.is_null() || snap as isize == -1 {
            return false;
        }
        let mut e: Entry = std::mem::zeroed();
        e.size = std::mem::size_of::<Entry>() as u32;
        let mut found = false;
        let mut more = Process32FirstW(snap, &mut e) != 0;
        while more {
            let end = e.exe.iter().position(|&c| c == 0).unwrap_or(260);
            let name = String::from_utf16_lossy(&e.exe[..end]).to_lowercase();
            if matches!(name.as_str(), "jfw.exe" | "nvda.exe" | "narrator.exe") {
                found = true;
                break;
            }
            more = Process32NextW(snap, &mut e) != 0;
        }
        CloseHandle(snap);
        found
    }
}

#[cfg(not(windows))]
fn screen_reader_running() -> bool {
    true
}

/// Remembers a name given to a control for screen readers, so the own voice says it too.
pub fn remember_name(hwnd: Hwnd, name: &str) {
    NAMES.with(|n| n.borrow_mut().insert(hwnd as usize, name.to_owned()));
}

/// A list with check boxes: the own voice asks it whether each row is checked.
pub fn watch_checks(list: &wxdragon::widgets::CheckListBox) {
    use wxdragon::prelude::WxWidget;
    let h = list.get_handle() as usize;
    CHECKS.with(|c| {
        let mut c = c.borrow_mut();
        c.retain(|(x, _)| *x != h);
        c.push((h, *list));
    });
}

// ---------------------------------------------------------------------- reading what's on screen

#[derive(Default)]
struct Seen {
    form: usize,
    title: String,
    focus: usize,
    value: Option<String>,
    group: Option<String>,
    menu_item: Option<String>,
    in_menu: bool,
    ticks: u32,
}

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::new(Seen::default());
}

fn forget() {
    SEEN.with(|s| {
        let ticks = s.borrow().ticks;
        *s.borrow_mut() = Seen { ticks, ..Seen::default() };
    });
}

/// Starts watching: every 80 milliseconds, what has focus; and the keys, for Control Alt V and typing.
pub fn start(app: &crate::App) {
    SCREEN_READER.with(|r| r.set(screen_reader_running()));
    apply(&app.settings.borrow());
    let timer = wxdragon::timer::Timer::new(&app.panel);
    timer.on_tick(|_| tick());
    timer.start(80, false);
    TIMER.with(|t| *t.borrow_mut() = Some(timer));
    win::install_key_hook();
}

fn tick() {
    let ticks = SEEN.with(|s| {
        let mut s = s.borrow_mut();
        s.ticks = s.ticks.wrapping_add(1);
        s.ticks
    });
    // Every couple of seconds, in "when no screen reader" mode: has one started or stopped?
    if ticks % 25 == 0 && MODE.with(|m| m.borrow().as_str() == voice_modes::AUTO) {
        let running = screen_reader_running();
        if running != SCREEN_READER.with(Cell::get) {
            SCREEN_READER.with(|r| r.set(running));
            let was = active();
            ACTIVE.with(|a| a.set(decide()));
            if active() && !was {
                forget();
                speak(s::SCREEN_READER_GONE, true, true);
            } else if !active() && was {
                stop();
                crate::speech::say(s::SCREEN_READER_BACK);
            }
        }
    }
    // Words given to the chosen voice that it never started saying: it isn't working, so the backup says them.
    if let Some((at, text)) = PENDING.with(|p| p.borrow().clone()) {
        if is_speaking() {
            PENDING.with(|p| *p.borrow_mut() = None);
        } else if at.elapsed().as_millis() > 2000 {
            PENDING.with(|p| *p.borrow_mut() = None);
            WANTED_FAILED.with(|f| f.set(Some(Instant::now())));
            choose(true);
            let _ = with_engine(|b| b.speak(&text, false));
        }
    }
    if RESTORE.with(|r| r.borrow().is_some()) && !is_speaking() {
        if let Some(st) = RESTORE.with(|r| r.borrow_mut().take()) {
            apply_quietly(&st);
        }
    }
    if !active() {
        return;
    }
    if NET_CHANGED.swap(false, std::sync::atomic::Ordering::Relaxed) {
        // The moment it changes: switch and say so straight away, not only the next time something is spoken.
        choose(true);
    }
    win::watch();
}

/// Control Alt F: says where you are again.
pub fn say_focus() {
    if let Some(text) = win::where_am_i() {
        speak(&text, true, false);
    }
}

fn strip_app(title: &str) -> String {
    title.strip_suffix(" - Money Grove").unwrap_or(title).to_owned()
}

fn no_amp(s: &str) -> String {
    s.replace("&&", "\u{1}").replace('&', "").replace('\u{1}', "&")
}

#[cfg(windows)]
mod win {
    use super::*;

    const GWL_STYLE: i32 = -16;
    const GW_HWNDNEXT: u32 = 2;
    const GW_HWNDPREV: u32 = 3;
    const GW_CHILD: u32 = 5;
    const GA_ROOT: u32 = 2;
    const GA_PARENT: u32 = 1;
    const BM_GETCHECK: u32 = 0x00F0;
    const CB_GETCOUNT: u32 = 0x0146;
    const CB_GETCURSEL: u32 = 0x0147;
    const CB_GETLBTEXT: u32 = 0x0148;
    const CB_GETLBTEXTLEN: u32 = 0x0149;
    const LB_GETCURSEL: u32 = 0x0188;
    const LB_GETTEXT: u32 = 0x0189;
    const LB_GETTEXTLEN: u32 = 0x018A;
    const LB_GETCOUNT: u32 = 0x018B;
    const EM_GETSEL: u32 = 0x00B0;
    const EM_LINEFROMCHAR: u32 = 0x00C9;
    const EM_GETLINE: u32 = 0x00C4;
    const EM_LINEINDEX: u32 = 0x00BB;
    const LVM_GETITEMCOUNT: u32 = 0x1004;
    const LVM_GETNEXTITEM: u32 = 0x100C;
    const LVM_GETITEMSTATE: u32 = 0x102C;
    const LVM_GETITEMTEXTW: u32 = 0x1073;
    const LVM_GETHEADER: u32 = 0x101F;
    const LVM_GETEXTENDEDLISTVIEWSTYLE: u32 = 0x1037;
    const HDM_GETITEMCOUNT: u32 = 0x1200;
    const TCM_GETITEMCOUNT: u32 = 0x1304;
    const TCM_GETCURSEL: u32 = 0x130B;
    const TCM_GETITEMW: u32 = 0x133C;
    const MN_GETHMENU: u32 = 0x01E1;
    const MIIM_STATE: u32 = 0x1;
    const MIIM_SUBMENU: u32 = 0x4;
    const MIIM_STRING: u32 = 0x40;
    const MIIM_FTYPE: u32 = 0x100;
    const MFS_HILITE: u32 = 0x80;
    const MFS_CHECKED: u32 = 0x8;
    const MFS_DISABLED: u32 = 0x3;
    const MFT_SEPARATOR: u32 = 0x800;

    #[repr(C)]
    struct LvItem {
        mask: u32,
        item: i32,
        sub_item: i32,
        state: u32,
        state_mask: u32,
        text: *mut u16,
        text_max: i32,
        image: i32,
        param: isize,
        indent: i32,
        group_id: i32,
        columns: u32,
        col_fmt: *mut i32,
        group: i32,
    }

    #[repr(C)]
    struct TcItem {
        mask: u32,
        state: u32,
        state_mask: u32,
        text: *mut u16,
        text_max: i32,
        image: i32,
        param: isize,
    }

    #[repr(C)]
    struct MenuItemInfo {
        size: u32,
        mask: u32,
        ftype: u32,
        state: u32,
        id: u32,
        submenu: Hwnd,
        checked: Hwnd,
        unchecked: Hwnd,
        data: usize,
        type_data: *mut u16,
        cch: u32,
        item_bmp: Hwnd,
    }

    #[repr(C)]
    struct GuiThreadInfo {
        size: u32,
        flags: u32,
        active: Hwnd,
        focus: Hwnd,
        capture: Hwnd,
        menu_owner: Hwnd,
        move_size: Hwnd,
        caret: Hwnd,
        caret_rect: [i32; 4],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Msg {
        hwnd: Hwnd,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt: [i32; 2],
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetFocus() -> Hwnd;
        fn GetForegroundWindow() -> Hwnd;
        fn GetAncestor(h: Hwnd, flags: u32) -> Hwnd;
        fn GetWindow(h: Hwnd, cmd: u32) -> Hwnd;
        fn GetClassNameW(h: Hwnd, buf: *mut u16, max: i32) -> i32;
        fn GetWindowTextW(h: Hwnd, buf: *mut u16, max: i32) -> i32;
        fn GetWindowTextLengthW(h: Hwnd) -> i32;
        fn GetWindowLongW(h: Hwnd, index: i32) -> i32;
        fn IsWindowVisible(h: Hwnd) -> i32;
        fn IsWindowEnabled(h: Hwnd) -> i32;
        fn IsWindow(h: Hwnd) -> i32;
        fn SendMessageW(h: Hwnd, msg: u32, w: usize, l: isize) -> isize;
        fn GetWindowThreadProcessId(h: Hwnd, pid: *mut u32) -> u32;
        fn GetGUIThreadInfo(thread: u32, info: *mut GuiThreadInfo) -> i32;
        fn GetMenu(h: Hwnd) -> Hwnd;
        fn GetMenuItemCount(m: Hwnd) -> i32;
        fn GetMenuItemInfoW(m: Hwnd, item: u32, by_position: i32, info: *mut MenuItemInfo) -> i32;
        fn EnumThreadWindows(thread: u32, f: unsafe extern "system" fn(Hwnd, isize) -> i32, l: isize) -> i32;
        fn SetWindowsHookExW(id: i32, f: unsafe extern "system" fn(i32, usize, isize) -> isize, module: Hwnd, thread: u32) -> Hwnd;
        fn CallNextHookEx(hook: Hwnd, code: i32, w: usize, l: isize) -> isize;
        fn GetKeyState(key: i32) -> i16;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
        fn GetCurrentProcessId() -> u32;
    }

    fn text_of(h: Hwnd) -> String {
        // SAFETY: a window handle of this process; the buffer is sized from its length.
        unsafe {
            let n = GetWindowTextLengthW(h);
            if n <= 0 {
                return String::new();
            }
            let mut buf = vec![0u16; n as usize + 1];
            let got = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32);
            String::from_utf16_lossy(&buf[..got.max(0) as usize])
        }
    }

    fn class_of(h: Hwnd) -> String {
        let mut buf = [0u16; 64];
        // SAFETY: as above.
        let n = unsafe { GetClassNameW(h, buf.as_mut_ptr(), 64) };
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }

    fn style(h: Hwnd) -> u32 {
        // SAFETY: as above.
        unsafe { GetWindowLongW(h, GWL_STYLE) as u32 }
    }

    fn send(h: Hwnd, msg: u32, w: usize, l: isize) -> isize {
        // SAFETY: messages to this process's own controls, with buffers they fill as documented.
        unsafe { SendMessageW(h, msg, w, l) }
    }

    fn ours(h: Hwnd) -> bool {
        let mut pid = 0;
        // SAFETY: as above.
        unsafe { !h.is_null() && GetWindowThreadProcessId(h, &mut pid) != 0 && pid == GetCurrentProcessId() }
    }

    #[derive(PartialEq)]
    enum Kind {
        Check,
        Radio,
        Group,
        Push,
        Combo,
        ListBox,
        ListView,
        Tab,
        Edit,
        Static,
        Other,
    }

    fn kind(h: Hwnd) -> Kind {
        let c = class_of(h).to_lowercase();
        let st = style(h);
        match c.as_str() {
            "button" => match st & 0xF {
                2 | 3 | 5 | 6 => Kind::Check,
                4 | 9 => Kind::Radio,
                7 => Kind::Group,
                _ => Kind::Push,
            },
            "combobox" => Kind::Combo,
            "listbox" => Kind::ListBox,
            "syslistview32" => Kind::ListView,
            "systabcontrol32" => Kind::Tab,
            "static" => Kind::Static,
            c if c == "edit" || c.starts_with("richedit") => Kind::Edit,
            _ => Kind::Other,
        }
    }

    fn is_field(h: Hwnd) -> bool {
        matches!(kind(h), Kind::Combo | Kind::ListBox | Kind::ListView | Kind::Tab | Kind::Edit)
    }

    fn sibling(h: Hwnd, dir: u32) -> Hwnd {
        let mut x = h;
        loop {
            // SAFETY: as above.
            x = unsafe { GetWindow(x, dir) };
            if x.is_null() || unsafe { IsWindowVisible(x) } != 0 {
                return x;
            }
        }
    }

    /// The name a screen reader would say: one given to it, a button's own words, or the label just before it.
    fn name_of(h: Hwnd) -> String {
        if let Some(n) = NAMES.with(|n| n.borrow().get(&(h as usize)).cloned()) {
            return n;
        }
        match kind(h) {
            Kind::Check | Kind::Radio | Kind::Push => return no_amp(&text_of(h)),
            _ => {}
        }
        let prev = sibling(h, GW_HWNDPREV);
        if !prev.is_null() && kind(prev) == Kind::Static {
            return no_amp(&text_of(prev)).trim_end_matches(':').trim().to_owned();
        }
        String::new()
    }

    fn group_of(h: Hwnd) -> Option<String> {
        if kind(h) != Kind::Radio {
            return None;
        }
        let mut x = h;
        loop {
            x = sibling(x, GW_HWNDPREV);
            if x.is_null() {
                return None;
            }
            match kind(x) {
                Kind::Group => return Some(no_amp(&text_of(x))),
                Kind::Radio => continue,
                _ => return None,
            }
        }
    }

    fn radio_position(h: Hwnd) -> String {
        let mut first = h;
        loop {
            let p = sibling(first, GW_HWNDPREV);
            if p.is_null() || kind(p) != Kind::Radio {
                break;
            }
            first = p;
        }
        let (mut i, mut n, mut x) = (0, 0, first);
        while !x.is_null() && kind(x) == Kind::Radio {
            n += 1;
            if x == h {
                i = n;
            }
            x = sibling(x, GW_HWNDNEXT);
        }
        s::of(i, n)
    }

    fn checked(h: Hwnd) -> bool {
        send(h, BM_GETCHECK, 0, 0) == 1
    }

    fn combo_text(h: Hwnd) -> String {
        let i = send(h, CB_GETCURSEL, 0, 0);
        let n = send(h, CB_GETCOUNT, 0, 0);
        if i >= 0 {
            let len = send(h, CB_GETLBTEXTLEN, i as usize, 0).max(0) as usize;
            let mut buf = vec![0u16; len + 1];
            send(h, CB_GETLBTEXT, i as usize, buf.as_mut_ptr() as isize);
            return format!("{}, {}", String::from_utf16_lossy(&buf[..len]), s::of(i as i32 + 1, n as i32));
        }
        let t = text_of(h);
        if t.is_empty() { s::BLANK.into() } else { t }
    }

    fn listbox_text(h: Hwnd) -> String {
        let i = send(h, LB_GETCURSEL, 0, 0);
        let n = send(h, LB_GETCOUNT, 0, 0);
        if i < 0 {
            return s::NOTHING_SELECTED.into();
        }
        let len = send(h, LB_GETTEXTLEN, i as usize, 0).max(0) as usize;
        let mut buf = vec![0u16; len + 1];
        send(h, LB_GETTEXT, i as usize, buf.as_mut_ptr() as isize);
        let mut said = String::from_utf16_lossy(&buf[..len]);
        if let Some(list) = CHECKS.with(|c| c.borrow().iter().find(|(x, _)| *x == h as usize).map(|(_, l)| *l)) {
            said += &format!(", {}", if list.is_checked(i as u32) { s::STATE_CHECKED } else { s::STATE_NOT_CHECKED });
        }
        format!("{said}, {}", s::of(i as i32 + 1, n as i32))
    }

    fn listview_row(h: Hwnd) -> (Option<i32>, String) {
        let n = send(h, LVM_GETITEMCOUNT, 0, 0) as i32;
        if n == 0 {
            return (None, s::LIST_EMPTY.into());
        }
        let mut i = send(h, LVM_GETNEXTITEM, usize::MAX, 0x1) as i32; // focused
        if i < 0 {
            i = send(h, LVM_GETNEXTITEM, usize::MAX, 0x2) as i32; // selected
        }
        if i < 0 {
            return (None, format!("{}, {}", s::NOTHING_SELECTED, s::items_count(n)));
        }
        let header = send(h, LVM_GETHEADER, 0, 0) as Hwnd;
        let cols = if header.is_null() { 1 } else { (send(header, HDM_GETITEMCOUNT, 0, 0) as i32).max(1) };
        let mut cells = Vec::new();
        for c in 0..cols {
            let mut buf = vec![0u16; 1024];
            let mut item = LvItem {
                mask: 0,
                item: i,
                sub_item: c,
                state: 0,
                state_mask: 0,
                text: buf.as_mut_ptr(),
                text_max: 1024,
                image: 0,
                param: 0,
                indent: 0,
                group_id: 0,
                columns: 0,
                col_fmt: std::ptr::null_mut(),
                group: 0,
            };
            let len = send(h, LVM_GETITEMTEXTW, i as usize, &mut item as *mut LvItem as isize).max(0) as usize;
            let t = String::from_utf16_lossy(&buf[..len.min(1024)]);
            if !t.trim().is_empty() {
                cells.push(t.trim().to_owned());
            }
        }
        let mut said = cells.join(", ");
        // List views with check boxes.
        if send(h, LVM_GETEXTENDEDLISTVIEWSTYLE, 0, 0) & 0x4 != 0 {
            let st = send(h, LVM_GETITEMSTATE, i as usize, 0xF000) as u32;
            said += &format!(", {}", if (st >> 12) == 2 { s::STATE_CHECKED } else { s::STATE_NOT_CHECKED });
        }
        said += &format!(", {}", s::of(i + 1, n));
        (Some(i), said)
    }

    fn tab_text(h: Hwnd) -> String {
        let i = send(h, TCM_GETCURSEL, 0, 0) as i32;
        let n = send(h, TCM_GETITEMCOUNT, 0, 0) as i32;
        if i < 0 {
            return String::new();
        }
        let mut buf = vec![0u16; 256];
        let mut item = TcItem { mask: 1, state: 0, state_mask: 0, text: buf.as_mut_ptr(), text_max: 256, image: 0, param: 0 };
        send(h, TCM_GETITEMW, i as usize, &mut item as *mut TcItem as isize);
        let end = buf.iter().position(|&c| c == 0).unwrap_or(0);
        format!("{}, {}", no_amp(&String::from_utf16_lossy(&buf[..end])), s::of(i + 1, n))
    }

    fn caret(h: Hwnd) -> usize {
        let mut start: u32 = 0;
        send(h, EM_GETSEL, &mut start as *mut u32 as usize, 0);
        start as usize
    }

    fn line_at(h: Hwnd) -> String {
        let line = send(h, EM_LINEFROMCHAR, usize::MAX, 0);
        let mut buf = vec![0u16; 2048];
        buf[0] = 2048;
        let n = send(h, EM_GETLINE, line as usize, buf.as_mut_ptr() as isize).max(0) as usize;
        let t = String::from_utf16_lossy(&buf[..n.min(2048)]);
        if t.trim().is_empty() { s::BLANK.into() } else { t }
    }

    fn is_password(h: Hwnd) -> bool {
        kind(h) == Kind::Edit && style(h) & 0x20 != 0
    }

    /// What a control is, as a screen reader would say it: name, kind, value, state.
    fn describe(h: Hwnd) -> String {
        let name = name_of(h);
        let (role, mut value): (&str, String) = match kind(h) {
            Kind::Check => (s::ROLE_CHECK, if checked(h) { s::STATE_CHECKED } else { s::STATE_NOT_CHECKED }.into()),
            Kind::Radio => (s::ROLE_RADIO, format!("{}, {}", if checked(h) { s::STATE_CHECKED } else { s::STATE_NOT_CHECKED }, radio_position(h))),
            Kind::Push => (s::ROLE_BUTTON, String::new()),
            Kind::Combo => (s::ROLE_COMBO, combo_text(h)),
            Kind::ListBox => (s::ROLE_LIST, listbox_text(h)),
            Kind::ListView => (s::ROLE_LIST, listview_row(h).1),
            Kind::Tab => (s::ROLE_TAB, tab_text(h)),
            Kind::Edit => {
                let st = style(h);
                let read_only = st & 0x800 != 0;
                let v = if is_password(h) {
                    s::PASSWORD_FIELD.into()
                } else if st & 0x4 != 0 && read_only {
                    line_at(h)
                } else {
                    let t = text_of(h);
                    if t.is_empty() { s::BLANK.into() } else { t }
                };
                (if read_only { s::ROLE_READ_ONLY } else { s::ROLE_EDIT }, v)
            }
            _ => ("", text_of(h)),
        };
        // SAFETY: as above.
        if unsafe { IsWindowEnabled(h) } == 0 {
            value = if value.is_empty() { s::STATE_UNAVAILABLE.into() } else { format!("{value}, {}", s::STATE_UNAVAILABLE) };
        }
        [name, role.to_owned(), value].into_iter().filter(|p| !p.trim().is_empty()).collect::<Vec<_>>().join(", ")
    }

    /// What, in the same control, tells a change apart (the row, the choice, the check box state).
    fn value_of(h: Hwnd) -> String {
        match kind(h) {
            Kind::Check | Kind::Radio => checked(h).to_string(),
            Kind::Combo => format!("{}|{}", send(h, CB_GETCURSEL, 0, 0), text_of(h)),
            Kind::ListBox => {
                let i = send(h, LB_GETCURSEL, 0, 0);
                let c = CHECKS.with(|c| c.borrow().iter().find(|(x, _)| *x == h as usize).map(|(_, l)| l.is_checked(i.max(0) as u32))).unwrap_or(false);
                format!("{i}|{c}")
            }
            Kind::ListView => {
                let (i, said) = listview_row(h);
                format!("{i:?}|{said}")
            }
            Kind::Tab => send(h, TCM_GETCURSEL, 0, 0).to_string(),
            Kind::Edit => text_of(h),
            _ => String::new(),
        }
    }

    fn change_said(h: Hwnd) -> String {
        match kind(h) {
            Kind::Check | Kind::Radio => if checked(h) { s::STATE_CHECKED } else { s::STATE_NOT_CHECKED }.into(),
            Kind::Combo => combo_text(h),
            Kind::ListBox => listbox_text(h),
            Kind::ListView => listview_row(h).1,
            Kind::Tab => describe(h),
            _ => String::new(),
        }
    }

    /// The control with focus, as it's spoken of: a combo box's own edit box counts as the combo box.
    fn focused() -> Hwnd {
        // SAFETY: as above.
        let f = unsafe { GetFocus() };
        if f.is_null() {
            return f;
        }
        let parent = unsafe { GetAncestor(f, GA_PARENT) };
        if !parent.is_null() && kind(parent) == Kind::Combo { parent } else { f }
    }

    /// A window's title, and the words at its top (its question, or its message): the lines of text that
    /// aren't a field's label.
    fn form_text(form: Hwnd, main: bool) -> String {
        let mut parts = vec![strip_app(&text_of(form))];
        if !main {
            // SAFETY: as above.
            let mut x = unsafe { GetWindow(form, GW_CHILD) };
            while !x.is_null() {
                if unsafe { IsWindowVisible(x) } != 0 && kind(x) == Kind::Static {
                    let next = sibling(x, GW_HWNDNEXT);
                    if next.is_null() || !is_field(next) {
                        parts.push(no_amp(&text_of(x)));
                    }
                }
                x = unsafe { GetWindow(x, GW_HWNDNEXT) };
            }
        }
        parts.into_iter().filter(|p| !p.trim().is_empty()).collect::<Vec<_>>().join(". ")
    }

    fn menu_item_said(menu: Hwnd, pos: u32, in_popup: bool) -> Option<String> {
        let mut buf = vec![0u16; 256];
        let mut info = MenuItemInfo {
            size: std::mem::size_of::<MenuItemInfo>() as u32,
            mask: MIIM_STATE | MIIM_STRING | MIIM_SUBMENU | MIIM_FTYPE,
            ftype: 0,
            state: 0,
            id: 0,
            submenu: std::ptr::null_mut(),
            checked: std::ptr::null_mut(),
            unchecked: std::ptr::null_mut(),
            data: 0,
            type_data: buf.as_mut_ptr(),
            cch: 256,
            item_bmp: std::ptr::null_mut(),
        };
        // SAFETY: a menu of this process; the buffer's size is given.
        if unsafe { GetMenuItemInfoW(menu, pos, 1, &mut info) } == 0 || info.state & MFS_HILITE == 0 || info.ftype & MFT_SEPARATOR != 0 {
            return None;
        }
        let text = String::from_utf16_lossy(&buf[..(info.cch as usize).min(255)]);
        let (label, keys) = text.split_once('\t').unwrap_or((&text, ""));
        let mut said = no_amp(label);
        if info.state & MFS_CHECKED != 0 {
            said += ", checked";
        }
        if in_popup && !info.submenu.is_null() {
            said += ", submenu";
        }
        if !keys.trim().is_empty() {
            said += &format!(", {}", keys.trim());
        }
        if info.state & MFS_DISABLED != 0 {
            said += ", unavailable";
        }
        Some(said)
    }

    unsafe extern "system" fn collect_popups(h: Hwnd, l: isize) -> i32 {
        // SAFETY: `l` is the Vec passed by menu_selected, alive for the whole enumeration.
        let list = unsafe { &mut *(l as *mut Vec<Hwnd>) };
        if unsafe { IsWindowVisible(h) } != 0 && class_of(h) == "#32768" {
            list.push(h);
        }
        1
    }

    /// The menu item you're on, if a menu is open.
    fn menu_selected(form: Hwnd) -> Option<String> {
        let mut gui: GuiThreadInfo = unsafe { std::mem::zeroed() };
        gui.size = std::mem::size_of::<GuiThreadInfo>() as u32;
        // SAFETY: as above.
        unsafe {
            if GetGUIThreadInfo(GetCurrentThreadId(), &mut gui) == 0 || gui.flags & 0x4 == 0 {
                return None;
            }
            let mut popups: Vec<Hwnd> = Vec::new();
            EnumThreadWindows(GetCurrentThreadId(), collect_popups, &mut popups as *mut Vec<Hwnd> as isize);
            // The newest popup (a submenu) first.
            for p in popups.iter() {
                let menu = SendMessageW(*p, MN_GETHMENU, 0, 0) as Hwnd;
                if menu.is_null() {
                    continue;
                }
                for i in 0..GetMenuItemCount(menu).max(0) as u32 {
                    if let Some(said) = menu_item_said(menu, i, true) {
                        return Some(said);
                    }
                }
            }
            let bar = GetMenu(form);
            if !bar.is_null() {
                for i in 0..GetMenuItemCount(bar).max(0) as u32 {
                    if let Some(said) = menu_item_said(bar, i, false) {
                        return Some(said);
                    }
                }
            }
        }
        None
    }

    pub fn watch() {
        // SAFETY: as above.
        let fg = unsafe { GetForegroundWindow() };
        let focus = focused();
        let form = if !focus.is_null() { unsafe { GetAncestor(focus, GA_ROOT) } } else { fg };
        if !ours(form) {
            return;
        }
        let main = crate::running().is_some_and(|a| {
            use wxdragon::prelude::WxWidget;
            a.frame.get_handle() == form
        });
        // Menus: the item you're on.
        if let Some(item) = menu_selected(form) {
            let new = SEEN.with(|s| s.borrow().menu_item.as_deref() != Some(item.as_str()));
            if new {
                speak(&item, true, false);
            }
            SEEN.with(|s| {
                let mut s = s.borrow_mut();
                s.menu_item = Some(item);
                s.in_menu = true;
            });
            return;
        }
        SEEN.with(|s| {
            let mut s = s.borrow_mut();
            if s.in_menu {
                // The menu closed: say where you are again.
                s.in_menu = false;
                s.menu_item = None;
                s.focus = 0;
            }
        });
        let mut title: Option<String> = None;
        let (old_form, old_title) = SEEN.with(|s| (s.borrow().form, s.borrow().title.clone()));
        let now_title = text_of(form);
        if form as usize != old_form {
            SEEN.with(|s| {
                let mut s = s.borrow_mut();
                s.form = form as usize;
                s.title = now_title.clone();
                s.focus = 0;
                s.group = None;
            });
            speak(&form_text(form, main), true, false);
        } else if now_title != old_title {
            // The same window showing another screen (Home, an account, Bills): say which, with the focus.
            SEEN.with(|s| s.borrow_mut().title = now_title.clone());
            title = Some(strip_app(&now_title));
        }
        if focus.is_null() || unsafe { IsWindow(focus) } == 0 {
            if let Some(t) = title {
                speak(&t, true, false);
            }
            return;
        }
        if title.is_some() {
            SEEN.with(|s| s.borrow_mut().focus = 0);
        }
        let (old_focus, old_value, old_group) = SEEN.with(|s| {
            let s = s.borrow();
            (s.focus, s.value.clone(), s.group.clone())
        });
        if focus as usize != old_focus {
            let first = old_focus == 0 && old_value.is_none();
            let group = group_of(focus);
            let mut said = describe(focus);
            if let Some(g) = &group
                && Some(g) != old_group.as_ref()
            {
                said = format!("{g}. {said}");
            }
            if let Some(t) = &title {
                said = format!("{t}. {said}");
            }
            SEEN.with(|s| {
                let mut s = s.borrow_mut();
                s.focus = focus as usize;
                s.value = Some(value_of(focus));
                s.group = group;
            });
            speak(&said, !first, false);
            return;
        }
        // Same control: has what's in it changed (the row, the choice, the check box)?
        let v = value_of(focus);
        if Some(&v) != old_value.as_ref() {
            SEEN.with(|s| s.borrow_mut().value = Some(v));
            if kind(focus) != Kind::Edit {
                speak(&change_said(focus), true, false);
            }
        }
    }

    pub fn where_am_i() -> Option<String> {
        let focus = focused();
        // SAFETY: as above.
        let form = if !focus.is_null() { unsafe { GetAncestor(focus, GA_ROOT) } } else { unsafe { GetForegroundWindow() } };
        if !ours(form) {
            return None;
        }
        let mut said = strip_app(&text_of(form));
        if !focus.is_null() {
            said = format!("{said}. {}", describe(focus));
        }
        Some(said)
    }

    // ------------------------------------------------------------------ keys: switch, stop, echo

    thread_local! {
        static HOOK: Cell<usize> = const { Cell::new(0) };
    }

    pub fn install_key_hook() {
        // SAFETY: a message hook on this thread only, removed with the process.
        let h = unsafe { SetWindowsHookExW(3, on_message, std::ptr::null_mut(), GetCurrentThreadId()) };
        HOOK.with(|x| x.set(h as usize));
    }

    fn down(key: i32) -> bool {
        // SAFETY: plain Windows call.
        (unsafe { GetKeyState(key) }) < 0
    }

    unsafe extern "system" fn on_message(code: i32, w: usize, l: isize) -> isize {
        let hook = HOOK.with(Cell::get) as Hwnd;
        // Only messages being taken from the queue (not peeked at and left).
        if code >= 0 && w == 1 && l != 0 {
            // SAFETY: Windows passes the message it's about to hand to the window; it may be changed here.
            let m = unsafe { &mut *(l as *mut Msg) };
            if handle(m) {
                m.message = 0; // WM_NULL: the key was dealt with here
            }
        }
        // SAFETY: passes the message on to any other hook.
        unsafe { CallNextHookEx(hook, code, w, l) }
    }

    /// True when the key is used up here.
    fn handle(m: &Msg) -> bool {
        const WM_KEYDOWN: u32 = 0x100;
        const WM_SYSKEYDOWN: u32 = 0x104;
        const WM_CHAR: u32 = 0x102;
        match m.message {
            WM_CHAR => {
                if active() {
                    echo_char(m.wparam as u32, m.hwnd);
                }
                false
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let key = m.wparam as i32;
                let (ctrl, alt, shift) = (down(0x11), down(0x12), down(0x10));
                if ctrl && alt && !shift && key == 'V' as i32 {
                    toggle();
                    return true;
                }
                if !active() {
                    return false;
                }
                if ctrl && alt && !shift && key == 'F' as i32 {
                    say_focus();
                    return true;
                }
                if key == 0x11 {
                    stop();
                    return false;
                }
                if !ctrl && !alt && !shift {
                    let h = m.hwnd;
                    if !h.is_null() && kind(h) == Kind::Edit {
                        caret_key(key, h);
                    }
                }
                false
            }
            _ => false,
        }
    }

    fn echo_char(ch: u32, h: Hwnd) {
        if h.is_null() || ch < 32 {
            return; // Enter, Backspace and the like are said elsewhere (or not at all)
        }
        let parent = unsafe { GetAncestor(h, GA_PARENT) };
        let in_combo = !parent.is_null() && kind(parent) == Kind::Combo;
        if kind(h) != Kind::Edit && !in_combo {
            return;
        }
        let Some(c) = char::from_u32(ch) else { return };
        speak(&if is_password(h) { s::STAR_SAID.to_owned() } else { s::char_said(c) }, true, false);
        let top = (if in_combo { parent } else { h }) as usize;
        // The text changed: don't take it for a new value later.
        wxdragon::call_after(Box::new(move || {
            let top = top as Hwnd;
            SEEN.with(|s| s.borrow_mut().value = Some(value_of(top)));
        }));
    }

    /// Moving in a text box: the letter or line you land on; Backspace: the letter removed.
    fn caret_key(key: i32, h: Hwnd) {
        const VK_BACK: i32 = 0x08;
        if is_password(h) {
            if key == VK_BACK {
                speak(&s::deleted_said(s::STAR_SAID), true, false); // never say a password
            }
            return;
        }
        let text: Vec<char> = text_of(h).chars().collect();
        if key == VK_BACK {
            let at = caret(h);
            if at > 0 && at <= text.len() {
                speak(&s::deleted_said(&text[at - 1].to_string()), true, false);
            }
            return;
        }
        let multiline = style(h) & 0x4 != 0;
        let line_move = multiline && matches!(key, 0x26 | 0x28 | 0x21 | 0x22);
        let char_move = matches!(key, 0x25 | 0x27 | 0x24 | 0x23 | 0x2E);
        if !line_move && !char_move {
            return;
        }
        let hv = h as usize;
        // Once the key has moved the caret.
        wxdragon::call_after(Box::new(move || {
            let h = hv as Hwnd;
            if unsafe { IsWindow(h) } == 0 {
                return;
            }
            if line_move {
                speak(&line_at(h), true, false);
                return;
            }
            let text: Vec<char> = text_of(h).chars().collect();
            let at = caret(h);
            speak(&if at >= text.len() { s::BLANK.to_owned() } else { s::char_said(text[at]) }, true, false);
            SEEN.with(|s| s.borrow_mut().value = Some(value_of(h)));
        }));
        let _ = EM_LINEINDEX;
    }
}

#[cfg(not(windows))]
mod win {
    pub fn watch() {}
    pub fn where_am_i() -> Option<String> {
        None
    }
    pub fn install_key_hook() {}
}
