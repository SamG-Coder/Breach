"""What one hears when nothing happens: beds of a good half minute whose end the page lays over their beginning."""
import numpy as np

from kit import (SR, TAU, add, air, band, bump, cabin, db, dice, ends, fall, follow, high, land, line, low, moving, note, office, pan, peak, pings, ring, room, scatter, secs, throat, tone, wide,
                 within)
from matter import SHEET, bounces, crackle, flap, glassy, rub, spread, struck, thump, whoosh, wooden

LONG = 27.0
ALL = {}


def bed(name, level, use, sec=LONG):
    def keep(make):
        ALL[name] = (make, level, use, sec)
        return make

    return keep


# ---------------------------------------------------------------- People, far away

#: First three resonances of what a mouth does with a, e, i, o, u and the sleepy one in between.
VOWELS = np.array([(760, 1230, 2560), (560, 1780, 2480), (330, 2180, 2900), (520, 920, 2480), (360, 800, 2300), (520, 1420, 2450), (640, 1650, 2500), (430, 1980, 2650)], float)


def murmur(sec, d, f0, pace=4.6, busy=0.6, size=1.0, lively=1.0):
    """Somebody talks, and it is none of our business: syllables, sentences and pauses, but no words."""
    n = secs(sec)
    rows = n // 32 + 2
    t = np.arange(rows) * 32 / SR
    form = np.zeros((rows, 16))
    loud, f = np.zeros(rows), np.zeros(rows)
    where = VOWELS[5].copy()
    track = np.tile(where, (rows, 1))
    breath = np.zeros(rows)
    at = d.uniform(0, 2.5)
    while at < sec:
        long = d.uniform(0.7, 3.4) * (0.6 + busy)
        start = at
        base = f0 * d.uniform(0.92, 1.12)
        while at < min(sec, start + long):
            s = d.lognormal(np.log(1 / pace), 0.28)
            q = (at - start) / long
            v = VOWELS[int(d.integers(len(VOWELS)))] / size
            i, j = np.searchsorted(t, (at, at + s))
            if j - i < 3:
                break
            u = np.linspace(0, 1, j - i)
            # A consonant at the beginning closes the mouth a little, or altogether.
            shut = d.choice([0.0, 0.15, 0.4, 0.7], p=[0.3, 0.25, 0.25, 0.2])
            e = np.interp(u, [0, 0.16, 0.45, 0.85, 1], [shut, 1, 0.9, 0.5, shut * 0.8 + 0.1])
            accent = d.uniform(0.5, 1.0) if d.random() < 0.7 else 1.25
            loud[i:j] = e * accent * (1 - 0.35 * q)
            k = np.interp(u, [0, 0.45, 1], [0, 1, 1])[:, None]
            track[i:j] = where + (v - where) * k
            where = v
            f[i:j] = base * 2 ** (lively * (0.28 * (0.5 - q) + 0.10 * (accent - 0.8) * np.sin(np.pi * u) + d.normal(0, 0.02)))
            if d.random() < 0.25:
                m = min(j, i + int(0.07 * SR / 32))
                breath[i:m] = d.uniform(1.5, 4.0)
            at += s
        at += d.exponential(1.1) * (1.5 - busy) + 0.25
    smooth = lambda x, w: np.convolve(x, np.hanning(w) / np.hanning(w).sum(), 'same')
    for c in range(3):
        form[:, c] = smooth(track[:, c], 41)
    form[:, 3], form[:, 4] = 3500 / size, 4400 / size
    form[:, 5:10] = [90, 110, 170, 260, 340]
    form[:, 10:15] = [1, 0.75, 0.42, 0.22, 0.12]
    form[:, 15] = 0.10 + smooth(breath, 31)
    x = np.arange(n) / SR
    voiced = np.interp(x, t, smooth(np.where(f > 0, f, f0), 31))
    return throat(n, voiced, np.interp(x, t, smooth(loud, 31)), form, 0.62, int(d.integers(1, 1 << 30)))


def people(sec, d, count, far, busy=0.6, pace=4.6):
    """Many of them around one. `far`: (nearest, farthest) in metres."""
    out = np.zeros((2, secs(sec)))
    for i in range(count):
        her = d.random() < 0.5
        f0 = d.uniform(165, 235) if her else d.uniform(88, 140)
        r = np.exp(d.uniform(np.log(far[0]), np.log(far[1])))
        x = murmur(sec, d, f0, pace * d.uniform(0.85, 1.15), busy, 0.86 if her else 1.0)
        x = low(x / (np.sqrt((x ** 2).mean()) + 1e-9), 7000 / (1 + r / 16), 1)
        add(out, pan(x, d.uniform(-1, 1)), 0, 1 / (1 + r))
    return out


# ---------------------------------------------------------------- The beds


@bed('office', -31.0, 'the office on the 14th floor')
def the_office(d, sec):
    """Air from the ceiling, two people who type, five who talk behind glass, somebody's drawer"""
    n = secs(sec)
    x = wide(tone(air(n, d), {45: -6, 110: 0, 260: -3, 700: -10, 1800: -17, 5000: -27, 12000: -42}), d, 0.6, 120) * 0.9
    t = np.arange(n) / SR
    x += pan(sum(np.sin(TAU * 100 * m * t + m) * a for m, a in ((1, 0.5), (2, 0.4), (3, 0.2), (6, 0.1))), 0.1) * 0.006
    talk = low(people(sec, d, 5, (7, 16), 0.42, 4.3), 1500, 2)
    x += within(talk, office(), 3, -6)[:, :n] * 0.33
    keys_ = np.zeros((2, n))
    for p, g, speed in ((-0.55, 1.0, 6.3), (0.7, 0.55, 7.4)):
        at = d.uniform(0, 2)
        while at < sec - 0.2:
            for _ in range(int(d.integers(4, 34))):
                f = d.uniform(1500, 2300)
                y = struck(0.06, [f, f * 1.8, f * 2.9, 330 + 60 * d.random()], [0.6, 0.4, 0.2, 0.7], [0.009, 0.006, 0.004, 0.02], 0.35, d, 0.4)
                add(keys_, pan(y, p), at, g * d.uniform(0.4, 1.0))
                add(keys_, pan(y, p), at + d.uniform(0.06, 0.09), g * 0.25)
                at += max(0.06, d.lognormal(np.log(1 / speed), 0.35))
                if at > sec - 0.2:
                    break
            add(keys_, pan(struck(0.08, [900, 1700, 260], [0.6, 0.4, 0.9], [0.012, 0.008, 0.03], 0.5, d, 0.4), p), min(at, sec - 0.1), g)
            at += d.exponential(1.7) + 0.4
    x += within(keys_, office(), -7, tail=0.1)[:, :n] * 0.5
    for i in range(5):
        add(x, pan(within(rub(0.3, d, bump(secs(0.3), 0.12, 0.06), 1500, 6000) * 0.05, office(), -4)[0], d.uniform(-1, 1)), d.uniform(1, sec - 2), 1.0)
    return x


@bed('tram', -27.0, 'inside the tram')
def the_tram(d, sec):
    """Eleven tonnes on two rails; every joint is counted; a motor under somebody's seat"""
    n = secs(sec)
    t = np.arange(n) / SR
    slow = np.interp(t, np.linspace(0, sec, 9), d.uniform(0.75, 1.1, 9))
    x = wide(tone(air(n, d), {28: -4, 60: 0, 130: 1, 300: -3, 800: -12, 2200: -22, 7000: -38}), d, 0.5, 110) * slow * (0.8 + 0.25 * np.sin(TAU * 1.9 * t) * np.interp(t, np.linspace(0, sec, 14), d.random(14)))
    motor = np.zeros(n)
    f = 92 * np.interp(t, np.linspace(0, sec, 7), d.uniform(0.9, 1.12, 7))
    ph = np.cumsum(f) / SR
    for m, a in ((1, 0.5), (2, 0.8), (3, 0.35), (4, 0.4), (6, 0.25), (8, 0.18), (12, 0.12), (17, 0.06)):
        motor += np.sin(TAU * ph * m + m * m) * a
    x += pan(motor, -0.2) * 0.035
    at = 0.35
    while at < sec - 1.4:
        for off, g, p in ((0, 1.0, -0.2), (0.205, 0.8, -0.2), (0.86, 0.55, 0.35), (1.065, 0.45, 0.35)):
            y = thump(0.25, 118, 62, 0.10, 0.02, 0.8, d) + 0.8 * struck(0.25, [190, 311, 520, 880, 1460], [0.8, 0.6, 0.45, 0.25, 0.12], [0.06, 0.045, 0.03, 0.02, 0.012], 1.4, d, 0.4)
            add(x, pan(y, p), at + off + d.normal(0, 0.004), 0.42 * g * d.uniform(0.8, 1.1))
        at += 1.83 / slow[int(at * SR)] * d.normal(1, 0.015)
    # Handles on their straps, a window that does not quite shut.
    m = scatter(d, 9, sec)
    x += wide(pings(n, m, d.uniform(900, 4200, len(m)), 0.05 * d.exponential(1, len(m)), 0.02, d), d, 0.8)
    x += wide(tone(air(n, d), {200: -18, 700: -4, 1500: 0, 3000: -6, 8000: -22}), d, 0.7) * 0.035 * slow
    return within(x, cabin(), -12, tail=0.1)[:, :n]


@bed('city', -29.0, 'the street, the stop, the roof: a city in the wet')
def the_city(d, sec):
    """Wet tyres, two streets away; a gutter; now and then something large thinks about turning"""
    n = secs(sec)
    x = wide(tone(air(n, d), {35: 0, 80: 0, 200: -5, 600: -11, 1600: -17, 5000: -28, 12000: -44}), d, 0.7, 90) * 0.9
    at = -3.0
    while at < sec:
        long = d.uniform(3.2, 6.0)
        m = secs(long)
        e = bump(m, long * 0.45, long * 0.14, 1.3)
        hiss = moving(air(m, d), 700 + 1900 * e, 0.8, 'band') * e + 0.5 * tone(air(m, d), {60: 0, 160: 0, 500: -10}) * e
        p = np.linspace(-0.9, 0.9, m) * d.choice([-1, 1])
        add(x, np.stack([hiss * np.sqrt(0.5 - p / 2), hiss * np.sqrt(0.5 + p / 2)]), at, d.uniform(0.10, 0.28))
        at += d.uniform(1.3, 4.0)
    drops = scatter(d, 26, sec)
    x += wide(pings(n, drops, np.exp(d.uniform(np.log(700), np.log(4200), len(drops))), 0.03 * d.exponential(1, len(drops)), 0.012, d), d, 0.9)
    x += wide(tone(air(n, d), {400: -26, 1500: -8, 4500: 0, 9000: -3, 15000: -14}), d, 0.9) * 0.022
    return within(x, land(), -14, tail=0.2)[:, :n]


@bed('sea', -29.0, 'World\'s End: the land stops')
def the_sea(d, sec):
    """A long way down, the sea takes its time"""
    n = secs(sec)
    t = np.arange(n) / SR
    x = wide(tone(air(n, d), {25: -3, 55: 0, 140: -3, 400: -12, 1200: -24, 5000: -42}), d, 0.6, 100) * (0.7 + 0.3 * np.sin(TAU * t / 11.3)) * 0.9
    at = -5.0
    while at < sec:
        for c, late in ((0, 0.0), (1, d.uniform(-0.5, 0.5))):
            m = secs(9.0)
            rise = d.uniform(1.6, 2.4)
            e = line(m, [(0, 0), (rise, 1.0), (rise + 0.7, 0.62), (rise + 3.0, 0.22), (9.0, 0)]) ** 1.3
            bright = 260 + 3300 * np.interp(np.arange(m) / SR, [0, rise - 0.2, rise + 0.25, rise + 2.5, 9], [0.02, 0.12, 1, 0.45, 0.02])
            y = moving(air(m, d), bright, 0.6, 'low') * e
            foam = high(air(m, d), 2600) * line(m, [(0, 0), (rise + 0.2, 0), (rise + 0.9, 1), (rise + 3.6, 0.3), (9.0, 0)]) * (0.6 + 0.8 * low(np.abs(air(m, d)), 50) * 3.0) * 0.10
            i = at + late
            row = np.zeros(n)
            add(row, y + foam, i)
            x[c] += row * 0.85
        at += d.uniform(5.6, 8.2)
    return x


@bed('glass', -29.0, 'rain, heard from inside: office, tram, flat, noodle bar')
def rain_on_glass(d, sec):
    """Drops on a pane, each with its own idea of a note; behind them the rain of everybody else"""
    n = secs(sec)
    t = np.arange(n) / SR
    gust = np.interp(t, np.linspace(0, sec, 12), d.uniform(0.6, 1.15, 12))
    x = wide(tone(air(n, d), {60: -10, 200: -3, 600: 0, 1500: -5, 4000: -13, 9000: -24, 15000: -40}), d, 0.7, 200) * gust * 0.16
    top = 330.0
    m = scatter(d, top, sec)
    m = m[d.random(len(m)) < np.interp(m, np.linspace(0, sec, 12), gust[(np.linspace(0, sec - 0.01, 12) * SR).astype(int)]) / 1.2]
    for c in range(3):
        q = m[c::3]
        f = np.exp(d.normal(np.log(1500), 0.55, len(q)))
        a = 0.035 * np.minimum(6, d.pareto(2.0, len(q)) + 0.2)
        x += pan(pings(n, q, f, a, np.exp(d.uniform(np.log(0.004), np.log(0.016), len(q))), d) + 0.5 * pings(n, q, f * 2.63, a, 0.004, d), (-0.75, 0.05, 0.7)[c])
    # A few large ones from the ledge, on tin.
    for at in scatter(d, 0.9, sec - 0.5):
        f = d.uniform(420, 820)
        add(x, pan(struck(0.2, [f, f * 2.3, f * 3.7], [0.7, 0.3, 0.2], [0.05, 0.025, 0.012], 0.6, d), d.uniform(-0.8, 0.8)), at, 0.16)
    return within(x, office(), -16, tail=0.1)[:, :n]


@bed('queue', -30.0, 'the head of the Avenue by day: rope, folding chairs, soup')
def the_queue(d, sec):
    """Nine people who have been waiting for a long time and have begun to like each other"""
    n = secs(sec)
    x = within(people(sec, d, 9, (3, 11), 0.62, 4.9), land(), -15, tail=0.2)[:, :n] * 0.8
    x += wide(tone(air(n, d), {60: 0, 200: -2, 700: -10, 2500: -20, 8000: -34}), d, 0.7, 120) * 0.05
    from effects.folk import chair_fold, soup

    for i, at in enumerate((2.4, 9.1, 15.8, 21.6)):
        add(x, pan(chair_fold(d, i % 2)[0], d.uniform(-0.8, 0.8)), at, 0.05)
    for at in (5.6, 18.2):
        add(x, soup(d, 0), at, 0.05)
    for at in scatter(d, 1.3, sec - 1):
        add(x, pan(thump(0.2, 120, 70, 0.06, 0.02, 0.8, d), d.uniform(-1, 1)), at, 0.05 * d.random())
    return x


@bed('crowd', -25.0, 'Friday: along the whole Avenue strangers with lanterns')
def the_crowd(d, sec):
    """Hundreds, who whisper, because one does; wire handles, small glass doors, boots on old stone"""
    n = secs(sec)
    x = people(sec, d, 46, (5, 40), 0.75, 4.4) * 0.55
    # Most of it is breath: whispering has no pitch.
    whisper = np.zeros((2, n))
    for c in range(2):
        y = air(n, d)
        e = np.interp(np.arange(n) / SR, np.arange(0, sec, 0.11), np.clip(d.normal(0.5, 0.35, len(np.arange(0, sec, 0.11))), 0, 1.4))
        whisper[c] = tone(y, {200: -20, 700: -4, 1700: 0, 3200: -3, 6000: -9, 12000: -22}) * e
    x += whisper * 0.055
    m = scatter(d, 13, sec)
    for c in range(4):
        q = m[c::4]
        f = d.uniform(1700, 3900, len(q))
        x += pan(pings(n, q, f, 0.05 * d.exponential(1, len(q)), 0.10, d) + 0.6 * pings(n, q, f * 1.52, 0.05 * d.exponential(1, len(q)), 0.06, d), (-0.9, -0.3, 0.35, 0.9)[c])
    for at in scatter(d, 7, sec - 0.3):
        add(x, pan(thump(0.2, 115, 66, 0.07, 0.02, 0.9, d), d.uniform(-1, 1)), at, 0.10 * d.random())
    # So many small flames together are almost warm.
    x += wide(moving(air(n, d), 240 + 60 * low(air(n, d), 3) * 20, 0.7, 'low'), d, 0.8, 120) * 0.10
    return within(x, land(), -13, tail=0.2)[:, :n]


@bed('held', -30.0, 'while a call hangs in the air: the world at a tenth', 9.0)
def held(d, sec):
    """The inside of a moment: paper that does not fall, a clock with a second as long as a breath"""
    n = secs(sec)
    t = np.arange(n) / SR
    x = np.zeros((2, n))
    for key, g, p, r in ((69, 0.16, 0.1, 0.23), (76, 0.14, -0.35, 0.31), (81, 0.10, 0.35, 0.19), (88, 0.05, -0.1, 0.41), (45, 0.30, 0, 0.13)):
        f = note(key)
        x += pan((np.sin(TAU * f * t) + 0.5 * np.sin(TAU * f * 1.0012 * t + 2)) * (0.75 + 0.25 * np.sin(TAU * r * t + key)), p) * g
    q = scatter(d, 13, sec)
    paper = pings(n, q, d.uniform(500, 2600, len(q)), 0.06 * d.exponential(1, len(q)), 0.05, d)
    x += wide(paper, d, 0.9)
    x += wide(tone(air(n, d), {40: 0, 120: 0, 350: -8, 1200: -22}), d, 0.6, 100) * (0.6 + 0.4 * np.sin(TAU * t / 4.5)) * 0.25
    return x
