//! Money Grove's sounds, built into the program: the usual set and the alternate set, each with its own
//! volume and an on or off from Settings, as in the C# Money Grove.

use std::cell::{Cell, RefCell};

use wxdragon::sound::{Sound as WxSound, SoundFlags};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    Startup,
    MoneyIn,
    MoneyOut,
    Transfer,
    BillDue,
    Overdraw,
    Cleared,
    GoalReached,
    FruitPluck,
    LeafRustle,
    BirdChirp,
    Saved,
    SaveFailed,
    BillAdded,
    IncomeAdded,
    VoiceBackup,
    VoiceBack,
    BirdDrop,
    BirdFlight,
}

pub const ALL: [Sound; 19] = [Sound::Startup, Sound::MoneyIn, Sound::MoneyOut, Sound::Transfer, Sound::BillDue, Sound::Overdraw, Sound::Cleared, Sound::GoalReached, Sound::FruitPluck, Sound::LeafRustle, Sound::BirdChirp, Sound::Saved, Sound::SaveFailed, Sound::BillAdded, Sound::IncomeAdded, Sound::VoiceBackup, Sound::VoiceBack, Sound::BirdDrop, Sound::BirdFlight];

impl Sound {
    /// Its name in the settings file and the sound files: "money-in".
    pub fn file_name(self) -> &'static str {
        match self {
            Sound::Startup => "startup",
            Sound::MoneyIn => "money-in",
            Sound::MoneyOut => "money-out",
            Sound::Transfer => "transfer",
            Sound::BillDue => "bill-due",
            Sound::Overdraw => "overdraw",
            Sound::Cleared => "cleared",
            Sound::GoalReached => "goal-reached",
            Sound::FruitPluck => "fruit-pluck",
            Sound::LeafRustle => "leaf-rustle",
            Sound::BirdChirp => "bird-chirp",
            Sound::Saved => "saved",
            Sound::SaveFailed => "save-failed",
            Sound::BillAdded => "bill-added",
            Sound::IncomeAdded => "income-added",
            Sound::VoiceBackup => "voice-backup",
            Sound::VoiceBack => "voice-back",
            Sound::BirdDrop => "bird-drop",
            Sound::BirdFlight => "bird-flight",
        }
    }

    fn data(self, alt: bool) -> &'static [u8] {
        match (self, alt) {
            (Sound::Startup, false) => include_bytes!("../sounds/startup.wav"),
            (Sound::Startup, true) => include_bytes!("../sounds/alt-startup.wav"),
            (Sound::MoneyIn, false) => include_bytes!("../sounds/money-in.wav"),
            (Sound::MoneyIn, true) => include_bytes!("../sounds/alt-money-in.wav"),
            (Sound::MoneyOut, false) => include_bytes!("../sounds/money-out.wav"),
            (Sound::MoneyOut, true) => include_bytes!("../sounds/alt-money-out.wav"),
            (Sound::Transfer, false) => include_bytes!("../sounds/transfer.wav"),
            (Sound::Transfer, true) => include_bytes!("../sounds/alt-transfer.wav"),
            (Sound::BillDue, false) => include_bytes!("../sounds/bill-due.wav"),
            (Sound::BillDue, true) => include_bytes!("../sounds/alt-bill-due.wav"),
            (Sound::Overdraw, false) => include_bytes!("../sounds/overdraw.wav"),
            (Sound::Overdraw, true) => include_bytes!("../sounds/alt-overdraw.wav"),
            (Sound::Cleared, false) => include_bytes!("../sounds/cleared.wav"),
            (Sound::Cleared, true) => include_bytes!("../sounds/alt-cleared.wav"),
            (Sound::GoalReached, false) => include_bytes!("../sounds/goal-reached.wav"),
            (Sound::GoalReached, true) => include_bytes!("../sounds/alt-goal-reached.wav"),
            (Sound::FruitPluck, false) => include_bytes!("../sounds/fruit-pluck.wav"),
            (Sound::FruitPluck, true) => include_bytes!("../sounds/alt-fruit-pluck.wav"),
            (Sound::LeafRustle, false) => include_bytes!("../sounds/leaf-rustle.wav"),
            (Sound::LeafRustle, true) => include_bytes!("../sounds/alt-leaf-rustle.wav"),
            (Sound::BirdChirp, false) => include_bytes!("../sounds/bird-chirp.wav"),
            (Sound::BirdChirp, true) => include_bytes!("../sounds/alt-bird-chirp.wav"),
            (Sound::Saved, false) => include_bytes!("../sounds/saved.wav"),
            (Sound::Saved, true) => include_bytes!("../sounds/alt-saved.wav"),
            (Sound::SaveFailed, false) => include_bytes!("../sounds/save-failed.wav"),
            (Sound::SaveFailed, true) => include_bytes!("../sounds/alt-save-failed.wav"),
            (Sound::BillAdded, false) => include_bytes!("../sounds/bill-added.wav"),
            (Sound::BillAdded, true) => include_bytes!("../sounds/alt-bill-added.wav"),
            (Sound::IncomeAdded, false) => include_bytes!("../sounds/income-added.wav"),
            (Sound::IncomeAdded, true) => include_bytes!("../sounds/alt-income-added.wav"),
            (Sound::VoiceBackup, false) => include_bytes!("../sounds/voice-backup.wav"),
            (Sound::VoiceBackup, true) => include_bytes!("../sounds/alt-voice-backup.wav"),
            (Sound::VoiceBack, false) => include_bytes!("../sounds/voice-back.wav"),
            (Sound::VoiceBack, true) => include_bytes!("../sounds/alt-voice-back.wav"),
            (Sound::BirdDrop, false) => include_bytes!("../sounds/bird-drop.wav"),
            (Sound::BirdDrop, true) => include_bytes!("../sounds/alt-bird-drop.wav"),
            (Sound::BirdFlight, false) => include_bytes!("../sounds/bird-flight.wav"),
            (Sound::BirdFlight, true) => include_bytes!("../sounds/alt-bird-flight.wav"),
        }
    }
}

thread_local! {
    static MUTED: Cell<bool> = const { Cell::new(false) };
    static ALT: Cell<bool> = const { Cell::new(false) };
    /// Sounds turned off one by one in Settings, by file name.
    static OFF: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static VOLUMES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// Help, Sound check: what happened the last 20 times a sound was asked for.
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static LAST_PLAYED: RefCell<Vec<(Sound, std::time::Instant)>> = const { RefCell::new(Vec::new()) };
    /// Each sound is made once and kept: Windows plays it from this memory, so it must outlive the playing.
    static LOADED: RefCell<Vec<((usize, bool), WxSound)>> = const { RefCell::new(Vec::new()) };
}

pub fn set(muted: bool, alt: bool, off: &[String]) {
    MUTED.with(|m| m.set(muted));
    ALT.with(|a| a.set(alt));
    OFF.with(|o| *o.borrow_mut() = off.to_vec());
}

/// Each sound's volume, as the settings keep them ("money-in=150").
pub fn set_volumes(v: &[String]) {
    VOLUMES.with(|x| *x.borrow_mut() = v.to_vec());
}

pub fn alt() -> bool {
    ALT.with(Cell::get)
}

/// The volumes offered for each sound, in percent.
pub const VOLUMES_OFFERED: [i32; 8] = [10, 25, 50, 75, 100, 150, 200, 300];

pub fn volume_of(sound: Sound) -> i32 {
    VOLUMES.with(|v| {
        v.borrow()
            .iter()
            .find_map(|x| x.split_once('=').filter(|(n, _)| *n == sound.file_name()).and_then(|(_, p)| p.parse::<i32>().ok()))
            .map_or(100, |p| p.clamp(0, 400))
    })
}

fn log(sound: Sound, what: &str) {
    let line = format!("{}, {}: {what}", chrono::Local::now().format("%-I:%M:%S %p"), moneygrove_core::s::sound_name(sound.file_name()));
    LOG.with(|l| {
        let mut l = l.borrow_mut();
        l.push(line);
        if l.len() > 20 {
            l.remove(0);
        }
    });
}

/// The last sounds asked for, newest first.
pub fn log_lines() -> Vec<String> {
    LOG.with(|l| l.borrow().iter().rev().cloned().collect())
}

/// A copy of a wave file with its samples made louder or softer (16-bit only; others are left as they are).
pub fn with_volume(wav: &[u8], percent: i32) -> Vec<u8> {
    let mut copy = wav.to_vec();
    if percent == 100 || wav.len() < 44 || u16::from_le_bytes([wav[34], wav[35]]) != 16 {
        return copy;
    }
    let mut i = 12;
    while i + 8 <= copy.len() {
        let size = u32::from_le_bytes([copy[i + 4], copy[i + 5], copy[i + 6], copy[i + 7]]) as usize;
        if &copy[i..i + 4] == b"data" {
            let end = copy.len().min(i + 8 + size);
            let mut p = i + 8;
            while p + 1 < end {
                let v = (i16::from_le_bytes([copy[p], copy[p + 1]]) as i32 * percent / 100).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
                copy[p..p + 2].copy_from_slice(&v.to_le_bytes());
                p += 2;
            }
            return copy;
        }
        i += 8 + size + (size & 1);
    }
    copy
}

/// How long a sound lasts, in seconds, from its wave file.
fn seconds(wav: &[u8]) -> f64 {
    if wav.len() < 44 {
        return 0.0;
    }
    let per_sec = u32::from_le_bytes([wav[28], wav[29], wav[30], wav[31]]) as f64;
    if per_sec > 0.0 { (wav.len() - 44) as f64 / per_sec } else { 0.0 }
}

/// Plays a sound whatever the settings say, at a volume (for trying sounds out).
pub fn play_now(sound: Sound, alt: bool, volume: i32) {
    start(sound, alt, volume);
}

pub fn muted() -> bool {
    MUTED.with(Cell::get)
}

/// Whether this sound will be heard: sounds are on and this one isn't turned off.
pub fn is_on(sound: Sound) -> bool {
    !muted() && !OFF.with(|o| o.borrow().iter().any(|x| x.eq_ignore_ascii_case(sound.file_name())))
}

pub fn play(sound: Sound) {
    if muted() {
        log(sound, "not played: all sounds are off");
        return;
    }
    if !is_on(sound) {
        log(sound, "not played: this sound is switched off in Choose sounds");
        return;
    }
    // Only one of a sound for one moment: the same sound asked for again straight after it played is skipped.
    let now = std::time::Instant::now();
    if LAST_PLAYED.with(|l| l.borrow().iter().any(|(s, t)| *s == sound && now.duration_since(*t).as_millis() < 1500)) {
        log(sound, "not played again: it had just played");
        return;
    }
    LAST_PLAYED.with(|l| {
        let mut l = l.borrow_mut();
        l.retain(|(s, _)| *s != sound);
        l.push((sound, now));
    });
    start(sound, ALT.with(Cell::get), volume_of(sound));
}

fn start(sound: Sound, alt: bool, volume: i32) {
    let data = sound.data(alt);
    #[cfg(windows)]
    {
        let owned = (volume != 100).then(|| with_volume(data, volume));
        if mixer::play(data, owned) {
            log(sound, &format!("played on its own channel (the sound is {:.1} seconds)", seconds(data)));
            return;
        }
    }
    let _ = (volume, seconds(data));
    // Elsewhere, or if Windows wouldn't open a channel: the one-at-a-time player.
    let key = (sound as usize, alt);
    LOADED.with(|loaded| {
        let mut loaded = loaded.borrow_mut();
        if !loaded.iter().any(|(k, _)| *k == key) {
            loaded.push((key, WxSound::from_data(sound.data(key.1))));
        }
        if let Some((_, s)) = loaded.iter().find(|(k, _)| *k == key) {
            s.play(SoundFlags::Async);
        }
    });
    log(sound, "played");
}

/// Plays each sound on its own Windows audio channel, so sounds that start together (the water drop and
/// the fruit pluck) are mixed instead of the second one cutting the first off. The sounds are built into
/// the program, so their data lives as long as the program and can be played straight from it.
#[cfg(windows)]
mod mixer {
    use std::cell::RefCell;
    use windows_sys::Win32::Media::Audio::{
        waveOutClose, waveOutOpen, waveOutPrepareHeader, waveOutUnprepareHeader, waveOutWrite, CALLBACK_NULL, HWAVEOUT, WAVEFORMATEX, WAVEHDR, WAVE_MAPPER, WHDR_DONE,
    };

    struct Playing {
        out: HWAVEOUT,
        header: Box<WAVEHDR>,
        /// A louder or softer copy of the sound, kept until it has played.
        _owned: Option<Vec<u8>>,
    }

    thread_local! {
        static PLAYING: RefCell<Vec<Playing>> = const { RefCell::new(Vec::new()) };
    }

    /// At most this many at once; more is never needed, and it keeps a stuck channel from piling up.
    const MOST: usize = 8;

    /// The format and the sound data of a plain PCM wave file.
    fn parse(wav: &[u8]) -> Option<(WAVEFORMATEX, &[u8])> {
        if wav.len() < 12 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
            return None;
        }
        let (mut i, mut fmt, mut data) = (12usize, None, None);
        while i + 8 <= wav.len() {
            let id = &wav[i..i + 4];
            let n = u32::from_le_bytes(wav[i + 4..i + 8].try_into().ok()?) as usize;
            let body = wav.get(i + 8..(i + 8 + n).min(wav.len()))?;
            if id == b"fmt " && body.len() >= 16 {
                let u16at = |k: usize| u16::from_le_bytes([body[k], body[k + 1]]);
                let u32at = |k: usize| u32::from_le_bytes([body[k], body[k + 1], body[k + 2], body[k + 3]]);
                fmt = Some(WAVEFORMATEX {
                    wFormatTag: u16at(0),
                    nChannels: u16at(2),
                    nSamplesPerSec: u32at(4),
                    nAvgBytesPerSec: u32at(8),
                    nBlockAlign: u16at(12),
                    wBitsPerSample: u16at(14),
                    cbSize: 0,
                });
            } else if id == b"data" {
                data = Some(body);
            }
            i += 8 + n + (n & 1);
        }
        let fmt = fmt?;
        // Only plain PCM; anything else goes to the other player.
        (fmt.wFormatTag == 1).then_some(())?;
        Some((fmt, data?))
    }

    /// Closes the channels whose sound has finished.
    fn tidy(all: bool) {
        PLAYING.with(|p| {
            p.borrow_mut().retain_mut(|x| {
                let done = x.header.dwFlags & WHDR_DONE != 0;
                if !done && !all {
                    return true;
                }
                // SAFETY: the header was prepared on this channel and has finished playing (or the channel
                // is being dropped); unpreparing and closing is all that's left.
                unsafe {
                    if !done {
                        windows_sys::Win32::Media::Audio::waveOutReset(x.out);
                    }
                    waveOutUnprepareHeader(x.out, &mut *x.header, size_of::<WAVEHDR>() as u32);
                    waveOutClose(x.out);
                }
                false
            });
        });
    }

    /// Starts the sound on a channel of its own. False if Windows wouldn't play it this way.
    pub fn play(wav: &'static [u8], owned: Option<Vec<u8>>) -> bool {
        tidy(false);
        let source: &[u8] = owned.as_deref().unwrap_or(wav);
        let Some((fmt, data)) = parse(source) else { return false };
        let (ptr, len) = (data.as_ptr(), data.len());
        if PLAYING.with(|p| p.borrow().len()) >= MOST {
            tidy(true);
        }
        let mut out: HWAVEOUT = std::ptr::null_mut();
        // SAFETY: `fmt` is a complete WAVEFORMATEX for PCM; no callback is used.
        if unsafe { waveOutOpen(&mut out, WAVE_MAPPER, &fmt, 0, 0, CALLBACK_NULL) } != 0 || out.is_null() {
            return false;
        }
        let mut header = Box::new(WAVEHDR { lpData: ptr as *mut u8, dwBufferLength: len as u32, ..WAVEHDR::default() });
        // SAFETY: the data is 'static (built into the program) and the boxed header stays put until it's
        // unprepared in tidy(); Windows only reads the data.
        unsafe {
            if waveOutPrepareHeader(out, &mut *header, size_of::<WAVEHDR>() as u32) != 0 {
                waveOutClose(out);
                return false;
            }
            if waveOutWrite(out, &mut *header, size_of::<WAVEHDR>() as u32) != 0 {
                waveOutUnprepareHeader(out, &mut *header, size_of::<WAVEHDR>() as u32);
                waveOutClose(out);
                return false;
            }
        }
        // The copy's buffer doesn't move when the Vec does, so the header's pointer stays good.
        PLAYING.with(|p| p.borrow_mut().push(Playing { out, header, _owned: owned }));
        true
    }

    /// Lets every channel go, when the program closes.
    #[allow(dead_code)]
    pub fn close_all() {
        tidy(true);
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn reads_the_built_in_sounds() {
            for s in super::super::ALL {
                for alt in [false, true] {
                    assert!(super::parse(s.data(alt)).is_some(), "{}", s.file_name());
                }
            }
        }
    }
}
