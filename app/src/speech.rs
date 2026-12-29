//! Money Grove talking: through the screen reader (JAWS, NVDA) or a Windows voice, using prism. What's
//! said also goes on the status line, so it can be read again.

use std::cell::RefCell;

use prismer::{Backend, Prism};
use regex::Regex;

thread_local! {
    // Only used from the UI thread; JAWS's COM object belongs to the thread that made it.
    static BACKEND: Option<Backend<'static>> = Prism::new().ok().and_then(|prism| {
        let prism: &'static Prism = Box::leak(Box::new(prism));
        prism.create_best().ok()
    });
    static STATUS: RefCell<Option<Box<dyn Fn(&str)>>> = RefCell::new(None);
    static SAY_AS: RefCell<Vec<(Regex, String)>> = const { RefCell::new(Vec::new()) };
}

pub fn init(status: impl Fn(&str) + 'static) {
    BACKEND.with(|_| {});
    STATUS.with(|s| *s.borrow_mut() = Some(Box::new(status)));
}

/// How some words should be said, from Settings: lines like "Siobhan=Shivawn".
pub fn set_say_as(lines: &[String]) {
    let pairs = lines
        .iter()
        .filter_map(|l| l.split_once('='))
        .map(|(a, b)| (a.trim(), b.trim()))
        .filter(|(a, b)| !a.is_empty() && !b.is_empty())
        .filter_map(|(a, b)| Regex::new(&format!(r"(?i)\b{}\b", regex::escape(a))).ok().map(|r| (r, b.to_owned())))
        .collect();
    SAY_AS.with(|s| *s.borrow_mut() = pairs);
}

pub fn spoken(text: &str) -> String {
    SAY_AS.with(|s| s.borrow().iter().fold(text.to_owned(), |t, (r, with)| r.replace_all(&t, with.as_str()).into_owned()))
}

/// Says it, cutting off whatever was being said.
pub fn say(text: &str) {
    say_with(text, true);
}

/// Says it after whatever is being said now.
pub fn say_after(text: &str) {
    say_with(text, false);
}

/// Puts it on the status line only.
pub fn show(text: &str) {
    STATUS.with(|s| {
        if let Some(show) = s.borrow().as_ref() {
            show(text);
        }
    });
}

fn say_with(text: &str, interrupt: bool) {
    let extra = take_after_next();
    let text = match (text.trim().is_empty(), extra.is_empty()) {
        (true, true) => return,
        (true, false) => extra,
        (false, true) => text.to_owned(),
        (false, false) => format!("{} {extra}", text.trim()),
    };
    show(&text);
    if crate::own_voice::active() {
        crate::own_voice::speak(&text, interrupt, true);
        return;
    }
    let text = spoken(&text);
    BACKEND.with(|b| {
        if let Some(b) = b {
            let _ = b.output(&text, interrupt);
        }
    });
}

pub fn stop() {
    crate::own_voice::stop();
    BACKEND.with(|b| {
        if let Some(b) = b {
            let _ = b.stop();
        }
    });
}

thread_local! {
    /// Words (and a sound) to add after the next thing said: a goal reached, a tree grown.
    static AFTER_NEXT: RefCell<Vec<(Option<crate::sounds::Sound>, String)>> = const { RefCell::new(Vec::new()) };
}

/// A sound to play before the next message, with words to add after it. A sound already waiting isn't
/// queued twice. If nothing is said once the command is done, it's said on its own.
pub fn after_next(sound: Option<crate::sounds::Sound>, text: &str) {
    AFTER_NEXT.with(|q| {
        let mut q = q.borrow_mut();
        let sound = sound.filter(|s| !q.iter().any(|(x, _)| *x == Some(*s)));
        q.push((sound, text.to_owned()));
    });
}

/// What's waiting to be added: its sounds play now, and its words are returned.
fn take_after_next() -> String {
    let queued = AFTER_NEXT.with(|q| std::mem::take(&mut *q.borrow_mut()));
    if let Some(s) = queued.iter().find_map(|(s, _)| *s) {
        crate::sounds::play(s);
    }
    queued.iter().map(|(_, t)| t.as_str()).filter(|t| !t.trim().is_empty()).collect::<Vec<_>>().join(" ")
}

/// Says what's waiting, if anything (at the end of a command that said nothing else).
pub fn flush_after_next() {
    if AFTER_NEXT.with(|q| !q.borrow().is_empty()) {
        say("");
    }
}
