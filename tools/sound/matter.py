"""The materials: steel, wood, glass, paper, cloth, wax, ink, air. An effect is a sentence made of these words."""
import numpy as np

from kit import (SR, TAU, add, air, band, bump, cents, db, drive, ends, fall, high, line, low, moving, peak, pings, ring, scatter, secs, tone, warm)

#: How the pitches of a bar that hangs free lie above its lowest one, and those of a tongue that is held at one end.
FREE = np.array([1, 2.756, 5.404, 8.933, 13.345, 18.64, 24.81, 31.87, 39.81, 48.63])
TONGUE = np.array([1, 6.267, 17.547, 34.386])

#: One bell in four sizes rings through this story: the tram's, the Toll Keeper's, the Registrar's, the alarm of a phone.
#: Above its note, how loud, how long (seconds, for the size whose note is A3).
BELL = np.array([
    (0.500, 0.55, 15.0), (1.000, 0.60, 8.5), (1.200, 0.80, 8.0), (1.500, 0.24, 4.2), (2.000, 1.00, 5.0), (2.514, 0.26, 2.2), (2.662, 0.30, 2.1),
    (3.011, 0.55, 2.6), (3.62, 0.16, 1.2), (4.166, 0.42, 1.7), (4.92, 0.12, 0.8), (5.433, 0.27, 1.05), (6.21, 0.10, 0.5), (6.796, 0.18, 0.7), (7.62, 0.07, 0.36),
    (8.215, 0.12, 0.5), (9.70, 0.08, 0.36), (11.3, 0.06, 0.28), (13.1, 0.05, 0.2), (15.6, 0.035, 0.15), (18.9, 0.03, 0.11)])


def pulse(ms, d=None, grit=0.0):
    """The push of one thing against another: the shorter, the brighter."""
    n = max(3, int(ms * SR / 1000))
    x = np.sin(np.pi * (np.arange(n) + 0.5) / n) ** 2
    if d is not None and grit:
        x = x * (1 + grit * d.standard_normal(n))
    return x / x.sum()


def struck(sec, f, a, t60, ms=1.0, d=None, grit=0.0):
    return drive(secs(sec), f, a, t60, pulse(ms, d, grit))


def spread(d, count, lo, hi, tilt, t_lo, t_hi, rough=0.7):
    """Many modes between two pitches, `tilt` decibels an octave weaker upwards, dying faster the higher they are."""
    f = np.sort(np.exp(d.uniform(np.log(lo), np.log(hi), count)))
    a = db(tilt * np.log2(f / lo)) * np.exp(rough * d.standard_normal(count)) * d.choice([-1, 1], count)
    t = t_lo * (f / lo) ** (np.log(t_hi / t_lo) / np.log(hi / lo)) * np.exp(0.3 * d.standard_normal(count))
    return f, a / np.sqrt(count), t


def thump(sec, f0, f1, t60, glide=0.04, click=0.0, d=None):
    """Something heavy lands: a low tone that sinks from `f0` to `f1`."""
    n = secs(sec)
    f = f1 + (f0 - f1) * np.exp(-np.arange(n) / SR / glide)
    x = np.sin(TAU * np.cumsum(f) / SR) * fall(n, t60, 0.002)
    if click and d is not None:
        x += low(air(n, d), 900) * fall(n, 0.03) * click
    return x


def whoosh(sec, d, points, q=1.6, body=0.0, rise=0.5, power=2.0):
    """Air that is pushed aside. `points`: the pitch it passes through, as (second, hertz); loudest at `rise` of the way."""
    n = secs(sec)
    x = moving(air(n, d), line(n, points, 'exp'), q, 'band') * 2
    t = np.arange(n) / n
    e = np.where(t < rise, t / rise, (1 - t) / (1 - rise)) ** power
    if body:
        x += low(air(n, d), 220, 2) * body * 3
    return x * e


def crackle(sec, d, rate, size=1.0, lo=1100, hi=9000, short=0.0012, long=0.006, heavy=1.7):
    """Paper gives way in tiny leaps: most of them hardly to be heard, a few that snap."""
    n = secs(sec)
    at = scatter(d, rate, sec)
    if not len(at):
        return np.zeros(n)
    k = size(at) if callable(size) else size
    a = np.minimum(d.pareto(heavy, len(at)) + 0.15, 4.5) * k * d.choice([-1, 1], len(at))
    f = np.exp(d.uniform(np.log(lo), np.log(hi), len(at)))
    t = np.exp(d.uniform(np.log(short), np.log(long), len(at)))
    return pings(n, at, f, a, t, d) + 0.6 * pings(n, at, f * d.uniform(1.4, 2.4, len(at)), a, t * 0.6, d) + 0.5 * pings(n, at, f * d.uniform(0.35, 0.6, len(at)), a, t * 1.5, d)


#: What a sheet of paper lets through.
SHEET = {90: -26, 250: -15, 600: -8, 1500: -2, 3500: 0, 6500: -2, 11000: -9, 18000: -26}


def rub(sec, d, speed, lo=1500, hi=7500, grain=140, rough=0.6):
    """Something drawn over something: `speed` (a curve) makes it louder and brighter. Paper has a grain, and one hears it."""
    n = secs(sec)
    v = speed if np.ndim(speed) else np.full(n, float(speed))
    x = moving(air(n, d), 400 + (hi - 400) * np.clip(v, 0, 1.2) ** 0.7, 0.6, 'low')
    x = high(x, lo * 0.6)
    g = low(np.abs(low(air(n, d), grain * 4)), grain)
    g = g / (g.mean() + 1e-9)
    return x * v ** 1.3 * (1 - rough + rough * g)


def flap(sec, d, big=1.0, stiff=1.0):
    """One beat of a sheet of paper: air first, then the sheet itself."""
    n = secs(sec)
    puff = low(air(n, d), 300 / big, 2) * bump(n, 0.022 * big, 0.010 * big, 1.8) * 4 * min(1, big) ** 1.2
    body = tone(air(n, d), SHEET) * bump(n, 0.028 * big, 0.007 * big, 2.2)
    snap = crackle(sec, d, lambda t: 900 * stiff * np.exp(-0.5 * ((t - 0.03 * big) / (0.012 * big)) ** 2), 0.12)
    return puff + body + snap


def crease(sec, d, bright=1.0, run=0.5):
    """A fold: the sheet slides, a nail runs along the edge, and it snaps flat."""
    n = secs(sec)
    t = np.arange(n) / SR
    slide = tone(air(n, d), SHEET) * bump(n, sec * 0.22, sec * 0.11) * 0.16
    v = np.clip((t / sec - 0.28) / run, 0, 1)
    v = np.sin(np.pi * v) ** 0.8 * (0.5 + 0.5 * v)
    nail = rub(sec, d, v * 0.9 * bright, 1800, 9000, 210, 0.75) * 0.9
    nail = peak(nail, 2600 * bright, 5, 1.4)
    end = sec * (0.28 + run)
    snap = struck(sec, *spread(d, 26, 900, 9000, -2.0, 0.018, 0.005), 0.12, d)
    out = slide + nail + crackle(sec, d, lambda s: 260 * bump_at(s, sec * 0.5, sec * 0.2), 0.09)
    add(out, snap, end - 0.004, 3.2)
    add(out, crackle(0.05, d, 900, 0.16), end - 0.004)
    return out


def bump_at(t, at, wide):
    return np.exp(-0.5 * ((t - at) / wide) ** 2)


def blade(sec, d, sing, ring_=1.0, count=46, lo=2100, hi=15000, tilt=-2.2, ms=0.09, bright=1.0, flat=0.0, grit=0.5):
    """Steel on steel. `sing`: the pitches one remembers, as (hertz, loudness, seconds); around them the clang."""
    k = cents(flat)
    f, a, t = spread(d, count, lo, hi, tilt, 0.85 * ring_, 0.20 * ring_)
    s = np.array(sing, float)
    # Every note is two that are almost the same, and so it shimmers.
    f2 = np.concatenate([f, s[:, 0], s[:, 0] * 1.0011]) * k
    a2 = np.concatenate([a * 1.9 * bright, s[:, 1], s[:, 1] * 0.3])
    t2 = np.concatenate([t, s[:, 2] * ring_, s[:, 2] * ring_ * 1.25])
    return struck(sec, f2, a2, t2, ms, d, grit)


def bell(sec, d, a3, strikes=((0.0, 1.0),), hard=0.35, short=1.0, warble=0.0009, clapper=1.0):
    """The one bell of this story, with its note at `a3` hertz. A small one rings shorter, and its hum is gone."""
    f, a, t = BELL.T
    size = (220 / a3) ** 0.75
    f = f * a3
    keep = f < 15000
    f, a, t = f[keep], a[keep].copy(), t[keep] * size * short
    a[0] *= min(1, size * 1.2)
    n = secs(sec)
    x = np.zeros(n)
    p = pulse(hard * size ** 0.5, d, 0.2)
    for at, g in strikes:
        i = secs(at) if at else 0
        m = min(len(p), n - i)
        x[i:i + m] += p[:m] * g
    out = drive(n, f, a, t, x) + 0.7 * drive(n, f * (1 + warble * (1 + 0.6 * np.sin(np.arange(len(f)) * 2.3))), a, t * 1.15, x)
    # The clapper itself, for an instant.
    cf, ca, ct = spread(d, 30, max(900, a3 * 5), 12000, -3, 0.10 * size ** 0.4, 0.02)
    return out + drive(n, cf, ca * 0.8 * clapper, ct, x)


def coin(sec, d, strikes, root=3650, long=0.55):
    """A coin: thin, round, and in love with its own voice."""
    f = root * np.array([1, 1.011, 1.725, 1.742, 2.33, 2.95, 3.02, 3.9])
    a = np.array([1, 0.6, 0.75, 0.5, 0.45, 0.35, 0.25, 0.2])
    t = long * np.array([1, 1.1, 0.75, 0.8, 0.5, 0.4, 0.42, 0.25])
    n = secs(sec)
    x = np.zeros(n)
    p = pulse(0.07, d, 0.4)
    for at, g in strikes:
        i = int(at * SR)
        m = min(len(p), n - i)
        if m > 0:
            x[i:i + m] += p[:m] * g
    stone = drive(n, *spread(d, 20, 700, 5200, -1, 0.02, 0.007), x)
    return drive(n, f, a, t, x) + stone * 0.8


def bounces(first, keep, count, start=0.0, gain=1.0, soft=0.72):
    """When and how hard something lands that jumps lower each time."""
    out, t, gap = [(start, gain)], start, first
    for _ in range(count):
        t += gap
        gain *= soft
        out.append((t, gain))
        gap *= keep
    return out


def wooden(sec, d, f, t60, ms=2.0, tilt=-3.0, grit=0.15, extra=14):
    """Boards: a few broad modes one can name and a crowd that one cannot."""
    f = np.asarray(f, float)
    a = db(tilt * np.log2(f / f[0])) * d.uniform(0.7, 1.2, len(f))
    t = t60 * (f / f[0]) ** -0.55
    g, b, u = spread(d, extra, f[-1] * 0.8, f[-1] * 5, -4, t[-1] * 0.8, t[-1] * 0.25)
    return struck(sec, np.concatenate([f, g]), np.concatenate([a, b * a[-1] * 2]), np.concatenate([t, u]), ms, d, grit)


def glassy(sec, d, f0, t60, hard=0.2, shine=1.0):
    """A small clear note: glass, or a tongue of steel in a very good mood."""
    f = f0 * np.array([1, 1.0009, 2.003, 2.76, 5.41, 6.27])
    a = np.array([1, 0.22, 0.16 * shine, 0.05 * shine, 0.07 * shine, 0.10 * shine])
    t = t60 * np.array([1, 1.15, 0.6, 0.35, 0.14, 0.10])
    return struck(sec, f, a, t, hard, d)
