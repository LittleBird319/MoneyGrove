#!/usr/bin/env python3
"""Money Grove - makes the sound files.

Every sound is synthesized here, so there are no outside recordings to license.
Rules from the design: under about a second, never looping, soft, mostly low to middle pitch,
and each sound clearly different from the others. The alternate set tells sounds apart by
rhythm and length instead of pitch, for people with hearing difficulties.
Run:  python3 make_sounds.py  (writes the .wav files next to this script)
"""
import os
import wave
import numpy as np

RATE = 44100
OUT = os.path.dirname(os.path.abspath(__file__))
rng = np.random.default_rng(7)


def t_of(seconds):
    return np.arange(int(RATE * seconds)) / RATE


def env(n, attack=0.005, release=0.05, decay=None):
    """Attack/release envelope; optional exponential decay (time constant in seconds)."""
    e = np.ones(n)
    a = max(1, int(attack * RATE))
    r = max(1, int(release * RATE))
    e[:a] = np.linspace(0, 1, a)
    e[-r:] *= np.linspace(1, 0, r)
    if decay:
        e *= np.exp(-np.arange(n) / (decay * RATE))
    return e


def tone(freq, seconds, partials=((1, 1.0),), decay=None, attack=0.005, release=0.04):
    t = t_of(seconds)
    s = sum(a * np.sin(2 * np.pi * freq * m * t) for m, a in partials)
    return s * env(len(t), attack, release, decay)


def bell(freq, seconds, decay=0.25):
    # A soft bell: a few inharmonic partials that fade at different rates.
    t = t_of(seconds)
    s = (1.0 * np.sin(2 * np.pi * freq * t) * np.exp(-t / decay)
         + 0.35 * np.sin(2 * np.pi * freq * 2.0 * t) * np.exp(-t / (decay * 0.6))
         + 0.15 * np.sin(2 * np.pi * freq * 2.76 * t) * np.exp(-t / (decay * 0.4))
         + 0.06 * np.sin(2 * np.pi * freq * 5.4 * t) * np.exp(-t / (decay * 0.25)))
    return s * env(len(t), 0.003, 0.03)


def sweep(f0, f1, seconds, shape=1.0):
    t = t_of(seconds)
    k = (t / seconds) ** shape
    f = f0 + (f1 - f0) * k
    phase = 2 * np.pi * np.cumsum(f) / RATE
    return np.sin(phase)


def chirp(f0, f1, seconds, vib=0.0):
    t = t_of(seconds)
    k = t / seconds
    f = f0 + (f1 - f0) * np.sin(k * np.pi / 2) + vib * np.sin(2 * np.pi * 38 * t) * 120
    phase = 2 * np.pi * np.cumsum(f) / RATE
    s = np.sin(phase) + 0.15 * np.sin(2 * phase)
    return s * np.sin(np.pi * k) ** 1.5


def noise_burst(seconds, lowpass_hz, decay=None):
    n = int(RATE * seconds)
    x = rng.standard_normal(n)
    # one-pole low-pass, run twice for a softer edge
    a = np.exp(-2 * np.pi * lowpass_hz / RATE)
    for _ in range(2):
        y = np.empty(n)
        prev = 0.0
        for i in range(n):
            prev = (1 - a) * x[i] + a * prev
            y[i] = prev
        x = y
    return x / (np.max(np.abs(x)) + 1e-9) * env(n, 0.002, 0.02, decay)


def pluck(freq, seconds, damping=0.996):
    # Karplus-Strong plucked string.
    n = int(RATE * seconds)
    period = int(RATE / freq)
    buf = rng.uniform(-1, 1, period)
    out = np.empty(n)
    for i in range(n):
        out[i] = buf[i % period]
        buf[i % period] = damping * 0.5 * (buf[i % period] + buf[(i + 1) % period])
    return out * env(n, 0.001, 0.05)


def silence(seconds):
    return np.zeros(int(RATE * seconds))


def place(total_seconds, *parts):
    """Mix parts at given start times: parts are (start_seconds, samples)."""
    out = np.zeros(int(RATE * total_seconds))
    for start, s in parts:
        i = int(start * RATE)
        j = min(len(out), i + len(s))
        out[i:j] += s[: j - i]
    return out


def save(name, samples, peak=0.32):
    samples = np.asarray(samples, dtype=float)
    m = np.max(np.abs(samples))
    if m > 0:
        samples = samples / m * peak
    # gentle fade at the very ends so nothing clicks
    f = min(len(samples) // 10, int(0.004 * RATE))
    if f > 0:
        samples[:f] *= np.linspace(0, 1, f)
        samples[-f:] *= np.linspace(1, 0, f)
    data = (samples * 32767).astype("<i2").tobytes()
    with wave.open(os.path.join(OUT, name + ".wav"), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(data)
    print(f"{name}.wav  {len(samples) / RATE:.2f} s")


# ------------------------------------------------------------------ standard set

def tweet(f0, f1, seconds, trill_hz=0.0, trill_depth=0.0, curve=0.5):
    """One bird note: a fast glide with an optional trill (quick wobble in pitch)."""
    t = t_of(seconds)
    k = t / seconds
    f = f0 + (f1 - f0) * k ** curve + trill_depth * np.sin(2 * np.pi * trill_hz * t)
    phase = 2 * np.pi * np.cumsum(f) / RATE
    s = np.sin(phase) + 0.08 * np.sin(2 * phase)
    return s * np.sin(np.pi * k) ** 0.8


def startup():
    # A short bird song greeting: two quick "tweets", a little trill, and a falling note to finish.
    return place(0.86,
                 (0.00, tweet(2300, 3300, 0.06) * 0.9),
                 (0.09, tweet(2400, 3400, 0.06) * 0.9),
                 (0.20, tweet(2600, 2700, 0.26, trill_hz=26, trill_depth=320)),
                 (0.52, tweet(3200, 2200, 0.16, curve=1.0) * 0.9),
                 (0.71, tweet(2500, 3000, 0.07) * 0.7))


def money_in():
    # Bright, quick rising chime in a major key: C, E, G, C.
    return place(0.62,
                 (0.00, bell(523.25, 0.5, 0.18)),
                 (0.07, bell(659.25, 0.5, 0.18)),
                 (0.14, bell(783.99, 0.5, 0.20)),
                 (0.21, bell(1046.5, 0.40, 0.22) * 0.8))


def money_out():
    # A soft cash register: the drawer's little mechanical clack, then a gentle "ching".
    clack = noise_burst(0.05, 2500, decay=0.012)
    clack2 = noise_burst(0.05, 1800, decay=0.015)
    ching = bell(1318.5, 0.45, 0.16) * 0.7 + bell(1975.5, 0.45, 0.10) * 0.35
    return place(0.62, (0.00, clack * 0.7), (0.07, clack2 * 0.5), (0.13, ching))


def transfer():
    # One note up, one note down, close together.
    up = tone(493.9, 0.16, ((1, 1), (2, 0.25)), decay=0.12) * 0.9
    hi = tone(659.3, 0.16, ((1, 1), (2, 0.25)), decay=0.12)
    down = tone(493.9, 0.22, ((1, 1), (2, 0.25)), decay=0.14) * 0.9
    return place(0.52, (0.00, up), (0.13, hi), (0.26, down))


def bill_due():
    # A single soft bell that plays once.
    return bell(880.0, 0.95, 0.30)


def overdraw():
    # A low, calm two-tone: clearly different from the bill bell, nothing alarming.
    a = tone(329.6, 0.30, ((1, 1), (2, 0.2), (3, 0.05)), attack=0.03, release=0.10)
    b = tone(261.6, 0.38, ((1, 1), (2, 0.2), (3, 0.05)), attack=0.03, release=0.16)
    return place(0.74, (0.00, a), (0.33, b))


def cleared():
    # A soft water drop: a quick rising "plink" and a tiny second ripple.
    drop = sweep(500, 1350, 0.07, shape=0.6) * env(int(0.07 * RATE), 0.002, 0.03, decay=0.03)
    ripple = sweep(900, 1500, 0.05, shape=0.6) * env(int(0.05 * RATE), 0.002, 0.03, decay=0.02)
    return place(0.24, (0.00, drop), (0.10, ripple * 0.35))


def goal_reached():
    # A short, warm rising flourish.
    soft = ((1, 1), (2, 0.3), (3, 0.08))
    return place(0.95,
                 (0.00, tone(261.6, 0.5, soft, decay=0.35) * 0.7),
                 (0.10, tone(329.6, 0.5, soft, decay=0.35) * 0.7),
                 (0.20, tone(392.0, 0.5, soft, decay=0.35) * 0.75),
                 (0.30, bell(523.25, 0.65, 0.30)))


def fruit_pluck():
    return pluck(392.0, 0.35)


def leaf_rustle():
    n = int(0.6 * RATE)
    x = noise_burst(0.6, 3500)
    # flutter: a few soft swells
    t = np.arange(n) / RATE
    swell = 0.55 + 0.45 * np.abs(np.sin(2 * np.pi * 7 * t + 0.6 * np.sin(2 * np.pi * 2.3 * t)))
    return x * swell * np.sin(np.pi * t / 0.6) ** 0.8 * 0.6


def bird_chirp():
    return tweet(2400, 3300, 0.09)


def saved():
    # The bird settling into its nest: a soft, low rustle of twigs, then one small, low chirp.
    # Shorter, lower and drier than the leaf rustle (which flutters), so the two aren't mistaken.
    twigs = noise_burst(0.16, 1400, decay=0.06)
    t = np.arange(len(twigs)) / RATE
    twigs = twigs * (0.6 + 0.4 * np.abs(np.sin(2 * np.pi * 18 * t)))
    settle = tweet(1900, 2300, 0.07) * 0.55
    return place(0.42, (0.00, twigs * 0.8), (0.24, settle))


def save_failed():
    # A gentle "something is not right": the bird's soft, questioning call, falling then lifting a little,
    # twice, over a low wooden knock. Calm, not an alarm, and unlike the overdraw tones or the bill bell.
    knock = tone(196.0, 0.12, ((1, 1), (2, 0.5), (3, 0.2)), attack=0.003, release=0.05, decay=0.05)

    def call():
        return tweet(2100, 1500, 0.14, curve=1.0) * 0.8

    def lift():
        return tweet(1500, 1750, 0.07) * 0.6

    return place(0.92, (0.00, knock), (0.10, call()), (0.25, lift()), (0.48, call()), (0.63, lift()))


# ------------------------------------------------------------------ alternate set (rhythm, not pitch)

def tap(freq=480, seconds=0.07):
    return tone(freq, seconds, ((1, 1), (2, 0.35), (3, 0.1)), attack=0.004, release=0.03)


def long_tone(freq, seconds):
    return tone(freq, seconds, ((1, 1), (2, 0.3), (3, 0.08)), attack=0.02, release=0.08)


def alt_startup():
    # A short, clear pattern of low chirps: long, short, short.
    c = lambda d: chirp(650, 900, d)
    return place(0.80, (0.00, c(0.22)), (0.34, c(0.10)), (0.52, c(0.10)))


def alt_money_in():
    # Three short taps.
    return place(0.50, (0.00, tap()), (0.15, tap()), (0.30, tap()))


def alt_money_out():
    # One long low tone.
    return long_tone(250, 0.65)


def alt_transfer():
    # A short sound followed by a long one.
    return place(0.70, (0.00, tap(400, 0.10)), (0.22, long_tone(400, 0.45)))


def alt_bill_due():
    # Two even, medium taps, like a gentle knock.
    return place(0.50, (0.00, tap(560, 0.12)), (0.26, tap(560, 0.12)))


def alt_overdraw():
    # Two long low tones.
    return place(0.95, (0.00, long_tone(220, 0.38)), (0.50, long_tone(220, 0.40)))


def alt_cleared():
    # One short, soft knock.
    return tap(350, 0.09)


def alt_goal():
    # Short, short, short, long.
    return place(0.95, (0.00, tap(500)), (0.14, tap(500)), (0.28, tap(500)), (0.44, long_tone(500, 0.45)))


def alt_pluck():
    return pluck(300, 0.40, 0.997)


def alt_leaf():
    return leaf_rustle() * 0.9


def alt_chirp():
    return chirp(700, 900, 0.16)


def alt_saved():
    # One long tone, then one short: settling in.
    return place(0.58, (0.00, long_tone(440, 0.30)), (0.40, tap(440, 0.09)))


def alt_save_failed():
    # Short, long, short: a pattern no other sound uses.
    return place(0.90, (0.00, tap(330, 0.10)), (0.22, long_tone(330, 0.36)), (0.70, tap(330, 0.10)))


def bill_added():
    # Pinning a note: a soft paper tap, then two gentle bells going down (money that will go out).
    paper = noise_burst(0.04, 1500, decay=0.012)
    return place(0.62, (0.00, paper * 0.6), (0.06, bell(784.0, 0.40, 0.16) * 0.8), (0.20, bell(587.3, 0.42, 0.20) * 0.8))


def income_added():
    # The same soft paper tap, then two gentle bells going up (money that will come in).
    paper = noise_burst(0.04, 1500, decay=0.012)
    return place(0.62, (0.00, paper * 0.6), (0.06, bell(587.3, 0.40, 0.16) * 0.8), (0.20, bell(784.0, 0.42, 0.20) * 0.8))


def alt_bill_added():
    # One tap, a pause, then two more (income added is the other way round).
    return place(0.62, (0.00, tap(330, 0.10)), (0.30, tap(330, 0.08)), (0.44, tap(330, 0.08)))


def alt_income_added():
    # Two taps, a pause, then one more.
    return place(0.62, (0.00, tap(440, 0.08)), (0.14, tap(440, 0.08)), (0.44, tap(440, 0.10)))


def voice_backup():
    # The connection drops: a soft glide down, and a smaller, quieter one after it, like something drifting away.
    a = sweep(760, 430, 0.26, shape=1.0) * env(int(0.26 * RATE), 0.01, 0.08)
    b = sweep(560, 360, 0.18, shape=1.0) * env(int(0.18 * RATE), 0.01, 0.07)
    return place(0.62, (0.00, a * 0.9), (0.32, b * 0.55))


def voice_back():
    # The connection returns: a soft glide up, then a small bright bell.
    a = sweep(430, 760, 0.24, shape=1.0) * env(int(0.24 * RATE), 0.01, 0.08)
    return place(0.62, (0.00, a * 0.9), (0.26, bell(1046.5, 0.34, 0.14) * 0.6))


def alt_voice_backup():
    # Long, long, short: low.
    return place(0.95, (0.00, long_tone(300, 0.28)), (0.36, long_tone(300, 0.28)), (0.74, tap(300, 0.09)))


def alt_voice_back():
    # Short, long, long: the other way round.
    return place(0.95, (0.00, tap(420, 0.09)), (0.20, long_tone(420, 0.28)), (0.58, long_tone(420, 0.28)))


if __name__ == "__main__":
    standard = {
        "startup": startup, "money-in": money_in, "money-out": money_out, "transfer": transfer,
        "bill-due": bill_due, "overdraw": overdraw, "cleared": cleared, "goal-reached": goal_reached,
        "fruit-pluck": fruit_pluck, "leaf-rustle": leaf_rustle, "bird-chirp": bird_chirp,
    }
    alternate = {
        "startup": alt_startup, "money-in": alt_money_in, "money-out": alt_money_out, "transfer": alt_transfer,
        "bill-due": alt_bill_due, "overdraw": alt_overdraw, "cleared": alt_cleared, "goal-reached": alt_goal,
        "fruit-pluck": alt_pluck, "leaf-rustle": alt_leaf, "bird-chirp": alt_chirp,
    }
    # Sounds that hold steady sound louder than ones that fade, so they get a lower peak.
    softer = {"overdraw": 0.22, "startup": 0.24, "leaf-rustle": 0.26, "bird-chirp": 0.24, "saved": 0.24, "save-failed": 0.26}
    for name, f in standard.items():
        save(name, f(), peak=softer.get(name, 0.32))
    alt_softer = {"overdraw": 0.26, "money-out": 0.28, "transfer": 0.30, "goal-reached": 0.32, "save-failed": 0.30, "saved": 0.30}
    for name, f in alternate.items():
        save("alt-" + name, f(), peak=alt_softer.get(name, 0.36))
    # Added in version 2.1. Made last, so the random noise they use doesn't change any sound made before them.
    save("saved", saved(), peak=softer["saved"])
    save("save-failed", save_failed(), peak=softer["save-failed"])
    save("alt-saved", alt_saved(), peak=alt_softer["saved"])
    save("alt-save-failed", alt_save_failed(), peak=alt_softer["save-failed"])
    # Added in version 3.3, also last for the same reason.
    save("bill-added", bill_added(), peak=0.30)
    save("income-added", income_added(), peak=0.30)
    save("alt-bill-added", alt_bill_added(), peak=0.36)
    save("alt-income-added", alt_income_added(), peak=0.36)
    # Added in version 4.3, also last.
    save("voice-backup", voice_backup(), peak=0.28)
    save("voice-back", voice_back(), peak=0.28)
    save("alt-voice-backup", alt_voice_backup(), peak=0.32)
    save("alt-voice-back", alt_voice_back(), peak=0.32)
