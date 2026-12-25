"""Oaths, seals and stamps: the act the whole game is about, on a desk and in the sky."""
import numpy as np

from kit import (SR, add, air, back, band, bump, db, dice, drive, ends, fall, halls, high, land, line, longer, low, mix, moving, note, office, pan, peak, pings, ring, room, salon, scatter,
                 secs, studio, tape, tone, warm, wide, within)
from matter import SHEET, bell, bounces, coin, crackle, crease, flap, glassy, pulse, rub, spread, struck, thump, whoosh, wooden

from . import fx


# ---------------------------------------------------------------- Wax


@fx('seal', -29.0, 3, 'a word is given: a small seal in the corner of the picture. Dry, and never explained')
def seal(d, k):
    """A signet touches wax: two tiny dry ticks"""
    x = np.zeros(secs(0.14))
    f = [1450, 1510, 1395][k]
    add(x, struck(0.05, *spread(d, 12, 1200, 6000, -3, 0.012, 0.004), 0.12, d), 0, 0.6)
    add(x, struck(0.09, [f, f * 2.31, f * 3.9, 330], [0.9, 0.5, 0.2, 0.5], [0.022, 0.012, 0.007, 0.03], 0.35, d, 0.2), 0.028, 1.0)
    return ends(within(x, studio(), -24, tail=0.08), 0, 0.03)


def crack(sec, d, big=1.0):
    """Something brittle gives way: a few long cracks run, then crumbs."""
    n = secs(sec)
    out = np.zeros(n)
    t = 0.0
    for i in range(int(3 + 3 * big)):
        g = d.uniform(0.35, 1.0) if i else 1.0
        add(out, struck(0.09, *spread(d, 26, 700 / big, 11000, -1.5, 0.02 * big, 0.004), 0.07, d) * 4, t, g)
        run = 0.05 * big
        add(out, high(crackle(run * 1.5, d, lambda s: 2600 * np.exp(-s / run), 0.10, 1800, 11000, 0.0008, 0.003), 1200), t, g)
        t += d.uniform(0.018, 0.055) * big
    m = scatter(d, lambda s: 60 * np.exp(-s / (0.16 * big)), sec - 0.05) + 0.05
    out += pings(n, m, d.uniform(1400, 6500, len(m)), 0.16 * d.exponential(1, len(m)) * np.exp(-m / 0.25), 0.007, d)
    return out


@fx('seal_crack', -17.0, 3, 'a clause is broken: its seal bursts')
def seal_crack(d, k):
    """Old wax bursts, and the crumbs roll over the paper"""
    x = crack(0.62, d, 1.15)
    add(x, struck(0.16, [172, 286, 455], [1, 0.7, 0.4], [0.10, 0.07, 0.05], 1.4, d), 0, 1.6)
    x = warm(x * 0.9)
    return ends(within(wide(x, d, 0.4, 800), studio(), -18, tail=0.2), 0, 0.12)


@fx('tremble', -26.0, 1, 'a clause has just been broken and nobody has said so: a seal trembles for four seconds')
def tremble(d, k):
    """Wax trembles on paper, faster and faster"""
    x = np.zeros(secs(4.1))
    t = 0.05
    while t < 3.95:
        g = 0.35 + 0.65 * (t / 4) ** 1.5
        f = 1500 + 260 * t / 4 + d.normal(0, 60)
        add(x, struck(0.03, [f, f * 2.3, f * 4.1], [0.8, 0.5, 0.25], [0.014, 0.008, 0.005], 0.16, d, 0.3), t, g * d.uniform(0.6, 1))
        t += d.uniform(0.85, 1.15) * (0.105 - 0.055 * t / 4) * (1.9 if int(t * 1.6) % 3 == 0 and t < 3 else 1)
    n = len(x)
    x += tone(air(n, d), SHEET) * 0.020 * (0.4 + 0.6 * np.arange(n) / n) * (1 + follow_(x))
    return ends(within(wide(x, d, 0.4, 900), studio(), -20, tail=0.1), 0.02, 0.05)


def follow_(x):
    from kit import follow

    e = follow(x, 0.001, 0.03)
    return e / (e.max() + 1e-9) * 6


# ---------------------------------------------------------------- Stamps


def stamp_down(d, sec=0.5, heavy=1.0, rubber=1.0, ink=1.0):
    """A rubber stamp on paper on a table: the arm, the rubber, the table, and the paper that sticks for a moment."""
    out = np.zeros(secs(sec))
    add(out, thump(0.22, 210 / heavy, 84 / heavy, 0.12 * heavy, 0.016, 0.7, d), 0, 0.85)
    add(out, wooden(0.35, d, np.array([112, 163, 241, 338, 497, 690]) / heavy ** 0.5, 0.15 * heavy, 2.6, -2.2), 0, 1.15)
    add(out, tone(air(secs(0.09), d), {150: -12, 500: 0, 1800: 0, 4500: -2, 9000: -8, 16000: -22}) * fall(secs(0.09), 0.055, 0.0012), 0, 2.0 * rubber)
    add(out, struck(0.12, [610, 880, 1430, 2350, 3900], [0.7, 0.6, 0.5, 0.35, 0.22], [0.05, 0.035, 0.025, 0.016, 0.01], 0.5, d, 0.3), 0, 1.7)
    # It is lifted again, and the ink lets go.
    add(out, high(crackle(0.09, d, lambda s: 1100 * np.exp(-0.5 * ((s - 0.035) / 0.016) ** 2), 0.05, 1500, 7000, 0.001, 0.004), 1200), 0.15 * heavy, 0.55 * ink)
    return out


@fx('stamp', -16.0, 4, 'the desk: BREACH, in red')
def stamp(d, k):
    """A heavy rubber stamp on paper on a desk"""
    return ends(within(warm(stamp_down(d, 0.46, 1.0) * 1.3), office(), -17, tail=0.2), 0, 0.08)


@fx('stamp_kept', -19.0, 3, 'the desk: KEPT, in green')
def stamp_kept(d, k):
    """The other stamp: smaller, of wood, and it likes doing this"""
    x = stamp_down(d, 0.4, 0.72, 0.7, 0.6)
    add(x, wooden(0.2, d, [392, 588, 990], 0.10, 0.9, -1.5), 0, 0.9)
    return ends(within(x, office(), -17, tail=0.2), 0, 0.08)


@fx('bounce', -22.0, 3, 'the desk: the stamp bounces off a clause that was kept')
def bounce(d, k):
    """Rubber jumps back from the paper, twice"""
    x = np.zeros(secs(0.5))
    for i, (at, g) in enumerate(((0, 1), (0.13, 0.42), (0.21, 0.16))):
        n = secs(0.14)
        s = np.arange(n) / SR
        f = [235, 262, 290][i] * (1 + 0.35 * np.exp(-s / 0.012)) * (1 + 0.05 * np.sin(2 * np.pi * 27 * s))
        boing = np.sin(2 * np.pi * np.cumsum(f) / SR) + 0.35 * np.sin(4 * np.pi * np.cumsum(f) / SR)
        add(x, low(boing * fall(n, 0.10, 0.002), 1600) + 0.35 * tone(air(n, d), SHEET) * fall(n, 0.02), at, g)
        add(x, wooden(0.16, d, [163, 241, 338], 0.09, 2.6), at, 0.7 * g)
    return ends(within(x, office(), -18, tail=0.15), 0, 0.06)


@fx('stamp_sky', -9.5, 1, 'a clause has been called rightly: ten metres of red rubber come down out of the sky')
def stamp_sky(d, k):
    """Air is pushed down first; then a stamp the size of a house, the ground, and the dust"""
    fall_ = 0.42
    sec = 4.2
    out = np.zeros((2, secs(sec)))
    # The sky leans on one's ears.
    press = whoosh(fall_ + 0.03, d, [(0, 90), (0.25, 170), (fall_, 420)], 0.8, 1.2, 0.97, 3.0)
    add(out, wide(press, d, 0.5, 150), 0, 1.6)
    add(out, wide(whoosh(fall_ + 0.02, d, [(0, 700), (fall_, 3400)], 1.2, 0, 0.97, 4.0), d, 0.7), 0, 0.7)
    n = secs(sec - fall_)
    t = np.arange(n) / SR
    hit = np.zeros((2, n))
    # The blow: something that sinks below hearing, and the ground that answers in pieces.
    sub = np.sin(2 * np.pi * np.cumsum(27 + 60 * np.exp(-t / 0.055) + 14 * np.exp(-t / 0.4)) / SR) * fall(n, 1.7, 0.003)
    add(hit, warm(sub * 3.2, 1.0, 0.35), 0, 0.95)
    add(hit, wide(wooden(1.2, d, [47, 71, 98, 141, 187, 252, 340, 466, 640, 870], 0.7, 2.6, 0.4, 0.3, 40), d, 0.4, 120), 0, 3.6)
    add(hit, wide(tone(air(secs(0.6), d), {60: -8, 250: 0, 1500: 0, 5000: -5, 14000: -16}) * fall(secs(0.6), 0.34, 0.001), d, 0.6, 200), 0, 3.0)
    # The slap of a sheet of rubber as large as a tennis court.
    for at in (0.0, 0.021, 0.047):
        add(hit, pan(struck(0.3, *spread(d, 40, 240, 5200, -2.5, 0.16, 0.03), 0.5, d), d.uniform(-0.6, 0.6)), at, 5.0 * np.exp(-at / 0.05))
    # Stones jump and come down again.
    for side in (-0.8, -0.35, 0.3, 0.8):
        at = scatter(d, lambda s: 34 * np.exp(-((s - 0.35) / 0.42) ** 2), 1.9) + 0.05
        add(hit, pan(pings(n, at, np.exp(d.uniform(np.log(240), np.log(2600), len(at))), 0.16 * d.exponential(1, len(at)), 0.035, d), side), 0, 1.0)
    dust = tone(air(n, d), {60: -14, 200: 0, 700: -4, 3000: -14, 9000: -26})
    add(hit, wide(dust * line(n, [(0, 0.6), (0.08, 0.35), (0.8, 0.16), (2.4, 0.03), (sec - fall_, 0)]), d, 0.7, 200), 0, 0.55)
    # Far away a very large thing has been signed: the bell of the oath, two octaves below its size.
    add(hit, pan(bell(sec - fall_, d, 146.83, ((0, 1),), 2.2, 0.32, clapper=0.2), 0), 0.0, 0.20)
    hit = warm(hit * 1.7) / 1.25
    add(out, within(hit, land(), -13, tail=0.05)[:, :n], fall_)
    return ends(out, 0.01, 1.4)


@fx('overruled', -23.0, 1, 'a clause has been called wrongly')
def overruled(d, k):
    """A very small stamp, a squeak, and somebody who clears a file away"""
    x = np.zeros(secs(0.85))
    add(x, stamp_down(d, 0.25, 0.42, 1.0, 0.4), 0, 0.8)
    n = secs(0.17)
    s = np.arange(n) / SR
    # The rubber turns on the paper; it did not want to.
    f = 760 - 330 * s / 0.17 + 45 * np.sin(2 * np.pi * 31 * s)
    sq = sum(np.sin(2 * np.pi * np.cumsum(f * m) / SR) / m ** 1.5 for m in (1, 2, 3, 4)) * bump(n, 0.06, 0.03, 1.8)
    add(x, band(sq, 400, 4000) * (1 + 0.4 * low(air(n, d), 300) * 8), 0.10, 0.36)
    # And a second, smaller one, as if to apologise.
    add(x, stamp_down(d, 0.2, 0.36, 0.6, 0.2), 0.33, 0.28)
    add(x, rub(0.22, d, bump(secs(0.22), 0.1, 0.05), 1500, 6000), 0.47, 0.35)
    return ends(within(x, studio(), -15, tail=0.2), 0, 0.1)


# ---------------------------------------------------------------- The call


@fx('call_open', -15.0, 1, 'F: time goes at a tenth, and the oath hangs in the air like a contract on a desk')
def call_open(d, k):
    """The world is slowed like a tape; sheets of paper stop in the air; one note of glass is held"""
    sec = 3.0
    n = secs(sec)
    out = np.zeros((2, n))
    # What was going on is braked: a low wheel runs down.
    t = np.arange(n) / SR
    down = np.exp(-t / 0.30)
    roar = air(secs(sec * 1.2), d)
    roar = tone(roar, {50: 0, 300: 2, 1200: -4, 5000: -14, 14000: -30})
    for side, s in ((-1, 0), (1, 5000)):
        x = tape(roar[s:], 0.06 + 1.5 * down) * line(n, [(0, 0), (0.02, 1), (0.5, 0.7), (1.4, 0.12), (sec, 0)])
        out[0 if side < 0 else 1] += x * 0.9
    wheel = np.sin(2 * np.pi * np.cumsum(38 + 190 * down) / SR) * line(n, [(0, 0), (0.03, 1), (0.6, 0.55), (1.5, 0.1), (sec, 0)])
    add(out, warm(wheel * 1.6), 0, 0.65)
    # Paper: a rustle that gets longer and longer until every crackle stands alone.
    paper = crackle(0.9, d, lambda s: 900 * np.exp(-((s - 0.12) / 0.16) ** 2) + 160, 0.13, 1400, 8000, 0.0015, 0.006) + tone(air(secs(0.9), d), SHEET) * bump(secs(0.9), 0.12, 0.08, 1.8) * 0.5
    for side in (-0.5, 0.5):
        x = tape(np.roll(paper, int(d.integers(0, 2500))), np.maximum(0.055, 1.05 * np.exp(-t / 0.26)))
        add(out, pan(high(x, 260) * line(n, [(0, 0.7), (0.4, 1), (2.0, 0.9), (sec, 0)]), side), 0.05, 1.1)
    # It hangs. A and E, and nothing below them.
    for key, g, p, late in ((81, 0.30, -0.3, 0.30), (88, 0.20, 0.35, 0.42), (93, 0.09, 0.0, 0.55), (69, 0.17, 0.1, 0.34)):
        f = note(key)
        e = line(n, [(0, 0), (late, 0), (late + 0.45, 1), (sec - 0.9, 0.8), (sec, 0)])
        add(out, pan((np.sin(2 * np.pi * f * t) + 0.4 * np.sin(2 * np.pi * f * 1.0016 * t + 1)) * e * (1 + 0.12 * np.sin(2 * np.pi * 3.1 * t + key)), p), 0, g)
    return ends(within(out, salon(), -11, tail=0.2), 0, 0.9)


@fx('call_close', -20.0, 1, 'time goes on again as it did before')
def call_close(d, k):
    """The tape runs up to its speed, and the paper falls"""
    n = secs(0.8)
    t = np.arange(n) / SR
    roar = tone(air(secs(1.2), d), {50: 0, 300: 2, 1500: -4, 5000: -12, 14000: -28})
    up = 0.1 + 1.0 * np.clip(t / 0.42, 0, 1) ** 2.2
    x = tape(roar, up) * line(n, [(0, 0), (0.36, 0.8), (0.44, 1), (0.58, 0.12), (0.8, 0)])
    out = wide(x, d, 0.5, 200)
    add(out, flap(0.2, d, 1.6), 0.40, 0.8)
    add(out, pan(flap(0.2, d, 1.2), -0.4), 0.47, 0.5)
    add(out, thump(0.3, 88, 52, 0.18, 0.03), 0.42, 0.5)
    return ends(out, 0.01, 0.12)


@fx('breach', -12.5, 1, 'BREACH goes through the picture: cracks of light run over the body, it stands open')
def breach(d, k):
    """The crack in the sky, for a moment, in somebody: glass, then light from behind it"""
    sec = 2.9
    n = secs(sec)
    out = np.zeros((2, n))
    for i, at in enumerate((0.0, 0.035, 0.085, 0.15, 0.24)):
        add(out, pan(crack(0.6, d, 1.3), [-0.2, 0.5, -0.6, 0.3, 0][i]), at, [1.0, 0.7, 0.6, 0.45, 0.4][i] * 0.8)
    shards = scatter(d, lambda s: 46 * np.exp(-s / 0.35), 1.6) + 0.02
    for q in range(3):
        s = shards[q::3]
        add(out, pan(pings(n, s, np.exp(d.uniform(np.log(2300), np.log(9500), len(s))), 0.22 * d.exponential(1, len(s)) * np.exp(-s / 0.7), 0.16, d), (-0.7, 0.1, 0.75)[q]))
    add(out, thump(0.9, 120, 41, 0.6, 0.05, 0.9, d), 0, 1.5)
    # Behind it is another sky, and it sounds like a choir of glasses: open fifths on D, without saying which.
    t = np.arange(n) / SR
    for key, g, p in ((50, 0.32, 0), (57, 0.30, -0.4), (62, 0.24, 0.4), (69, 0.18, -0.2), (76, 0.11, 0.5), (81, 0.07, -0.6), (88, 0.05, 0.2)):
        f = note(key)
        e = line(n, [(0, 0), (0.05, 0), (0.30, 1), (1.2, 0.6), (sec, 0)])
        add(out, pan(sum(np.sin(2 * np.pi * f * m * t * (1 + 0.0009 * s) + d.uniform(0, 6)) * w for m, w in ((1, 1), (2, 0.35), (3, 0.12)) for s in (-1, 1)) * e, p), 0, g * 0.55)
    light = whoosh(0.9, d, [(0, 500), (0.35, 6500), (0.9, 2600)], 0.9, 0, 0.3, 1.5)
    add(out, wide(light, d, 0.8), 0.02, 0.8)
    out = warm(out * 1.2)
    return ends(within(out, salon(), -12, tail=0.3), 0, 0.9)


@fx('entry', -10.5, 2, 'the first strike into a breach: one great blow with a picture of its own')
def entry(d, k):
    """Nothing for a blink; then steel goes all the way in"""
    sec = 2.3
    out = np.zeros((2, secs(sec)))
    suck = back(whoosh(0.13, d, [(0, 5200), (0.13, 500)], 0.9, 0.4, 0.2, 1.4))
    add(out, wide(suck, d, 0.6), 0, 0.5)
    at = 0.13
    n = secs(sec - at)
    t = np.arange(n) / SR
    sub = np.sin(2 * np.pi * np.cumsum(33 + 95 * np.exp(-t / 0.035)) / SR) * fall(n, 1.0, 0.002)
    add(out, warm(sub * 2), at, 1.2)
    add(out, wide(tone(air(secs(0.4), d), {90: 0, 500: 1, 2500: -1, 8000: -5, 16000: -18}) * fall(secs(0.4), 0.20, 0.0008), d, 0.4, 300), at, 1.5)
    add(out, wide(wooden(0.4, d, [92, 147, 233, 371, 580], 0.18, 2.5, -1.5), d, 0.3), at, 1.8)
    from .answers import A, E, blade
    steel = blade(1.6, d, [(A * 4, 0.18, 0.7), (E * 4, 0.24, 0.8), (E * 8, 0.12, 0.4)], 0.8, 60, 2600, 15000, 0.0, 0.07, 1.0)
    add(out, wide(steel, d, 0.5, 900), at + 0.008, 0.75)
    add(out, wide(whoosh(0.7, d, [(0, 5200), (0.12, 1800), (0.7, 240)], 0.8, 0.6, 0.06, 1.8), d, 0.7), at + 0.01, 0.9)
    s = scatter(d, lambda q: 70 * np.exp(-q / 0.4), 1.6)
    add(out, wide(pings(n, s, d.uniform(3200, 12000, len(s)), 0.07 * d.exponential(1, len(s)), 0.03, d), d, 0.8), at + 0.03)
    return ends(within(warm(out * 1.5), land(), -14, tail=0.2), 0, 0.9)


@fx('clause', -24.0, 2, 'a clause comes to light: ink runs back into a black bar')
def clause(d, k):
    """A pen writes by itself, very fast, and the paper is glad"""
    x = np.zeros((2, secs(1.5)))
    n = secs(0.62)
    t = np.arange(n) / SR
    v = np.clip(np.abs(np.sin(2 * np.pi * np.cumsum(6.5 + 3 * np.sin(2 * np.pi * 1.3 * t)) / SR)), 0.08, 1) * bump(n, 0.3, 0.17)
    add(x, pan(rub(0.62, d, v, 2300, 9500, 300), -0.2), 0, 1.0)
    add(x, pan(flap(0.18, d, 0.8), 0.2), 0.60, 0.25)
    for i, key in enumerate((69, 76)):
        add(x, pan(glassy(1.0, d, note(key + 12), 0.9, 0.3, 0.7), 0.1), 0.58 + 0.06 * i, 0.11)
    return ends(within(x, studio(), -14, tail=0.2), 0, 0.4)
