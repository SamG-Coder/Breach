"""What else the night needs: ink, coins, the clock face, the news, and the end of the world as scenery."""
import numpy as np

from kit import (SR, TAU, add, air, back, band, bump, church, db, ends, fall, high, land, line, low, moving, note, pan, peak, pings, ring, salon, scatter, secs, studio, tape, tone, warm,
                 wide, within)
from matter import BELL, SHEET, bell, bounces, coin, crackle, crease, flap, glassy, rub, spread, struck, thump, whoosh, wooden

from . import fx
from .answers import LADDER

# ---------------------------------------------------------------- Ink


@fx('blot', -22.0, 4, 'a Blot comes up out of the ground, or lets go of a jump')
def blot(d, k):
    """Ink thinks of a shape: a slow wet swallow and a bubble that wins"""
    x = np.zeros(secs(0.7))
    n = secs(0.5)
    t = np.arange(n) / SR
    f = [150, 135, 172, 160][k] * 2 ** (1.3 * (t / 0.4) ** 2)
    gulp = np.sin(TAU * np.cumsum(f) / SR) * bump(n, 0.16, 0.06, 1.5)
    add(x, low(warm(gulp * 2), 1500), 0, 0.8)
    wet = moving(air(n, d), 300 + 1500 * bump(n, 0.2, 0.06, 1.3), 2.2, 'band') * bump(n, 0.17, 0.06, 1.4) * (1 + low(air(n, d), 70) * 6)
    add(x, wet, 0, 0.9)
    for i in range(6):
        at = 0.05 + 0.34 * d.random()
        m = secs(0.06)
        s = np.arange(m) / SR
        q = d.uniform(380, 1250)
        add(x, np.sin(TAU * np.cumsum(q * (1 + 6 * s)) / SR) * fall(m, 0.04, 0.002), at, 0.30 * d.uniform(0.4, 1))
    return ends(within(x, land(), -21, tail=0.15), 0.003, 0.06)


@fx('wickling', -23.0, 4, 'a Wickling wants the light')
def wickling(d, k):
    """A giggle that has only a candle to do it with"""
    x = np.zeros(secs(0.75))
    t, f = 0.0, [1150, 1320, 980, 1230][k]
    for i in range([5, 4, 6, 5][k]):
        m = secs(0.11)
        s = np.arange(m) / SR
        q = f * (1 + 0.16 * np.sin(np.pi * s / 0.11)) * [1, 1.12, 0.94, 1.19, 1.0, 0.9][i]
        y = (np.sin(TAU * np.cumsum(q) / SR) + 0.35 * np.sin(2 * TAU * np.cumsum(q) / SR)) * bump(m, 0.04, 0.018, 1.4)
        y += moving(air(m, d), q * 2, 3, 'band') * bump(m, 0.045, 0.02, 1.4) * 0.8
        add(x, y, t, 0.5 * (1 - 0.08 * i))
        t += d.uniform(0.075, 0.115)
    b = scatter(d, 60, 0.6)
    x += pings(len(x), b, d.uniform(2200, 7000, len(b)), 0.06, 0.006, d)
    return ends(within(x, land(), -18, tail=0.2), 0.002, 0.08)


# ---------------------------------------------------------------- Coins


@fx('coin_stone', -18.0, 2, 'luck: a killing blow leaves 1 health, and the coin is spent')
def coin_stone(d, k):
    """One coin on stone, which has time"""
    s = bounces(0.30, 0.68, 7, 0.0, 1.0, 0.72)
    x = coin(1.9, d, s, 3520 if k == 0 else 3490, 0.95)
    return ends(within(wide(x, d, 0.3, 2000), salon(), -14, tail=0.3), 0, 0.3)


@fx('coin_edge', -18.0, 1, 'the Gambler, on Friday: the coin lands on its edge')
def coin_edge(d, k):
    """It lands, it spins, faster and faster round itself, slower and slower, and then it stands"""
    sec = 4.0
    n = secs(sec)
    x = coin(sec, d, bounces(0.24, 0.6, 3, 0.0, 1.0, 0.6), 3520, 0.9)
    # A spinning coin sings the pitch at which it touches, and here it goes the wrong way: up, and quiet, instead of down.
    t = np.arange(n) / SR
    rate = 15 * np.exp(-np.clip(t - 0.5, 0, 9) / 1.05) + 1.1
    ph = np.cumsum(rate) / SR
    at = np.flatnonzero(np.diff(np.floor(ph * 2)) > 0) / SR
    at = at[(at > 0.45) & (at < 3.15)]
    g = np.interp(at, [0.45, 0.8, 2.6, 3.2], [0.10, 0.34, 0.20, 0.10])
    x += coin(sec, d, list(zip(at, g)), 3560, 0.5)
    sing = np.sin(TAU * np.cumsum(3520 * (1 + 0.0015 * np.sin(TAU * ph))) / SR) * line(n, [(0, 0), (0.5, 0), (0.9, 0.5), (3.1, 0.35), (3.22, 0), (sec, 0)]) * (0.6 + 0.4 * np.sin(TAU * ph)) * 0.05
    x += sing
    add(x, struck(0.3, [1760, 3520, 5290], [0.5, 0.5, 0.2], [0.05, 0.04, 0.02], 0.3, d), 3.22, 0.7)
    return ends(within(wide(x, d, 0.3, 2000), salon(), -14, tail=0.3), 0, 0.4)


@fx('coin_toss', -24.0, 1, 'the Gambler tosses a coin that is only half full')
def coin_toss(d, k):
    """A thumbnail, and then it turns in the air"""
    n = secs(0.95)
    t = np.arange(n) / SR
    x = coin(0.95, d, [(0, 1.0)], 3600, 0.55)
    turn = 0.5 + 0.5 * np.sin(TAU * 21 * t)
    x = x * (0.25 + 0.75 * turn) + coin(0.95, d, [(0, 0.4)], 3600, 1.4) * turn ** 2 * line(n, [(0, 0), (0.1, 1), (0.9, 0.5), (0.95, 0)]) * 0.9
    return ends(within(wide(x, d, 0.4, 2000), land(), -20, tail=0.2), 0, 0.1)


# ---------------------------------------------------------------- Overtime


@fx('clock_full', -20.0, 1, 'the clock face of Overtime is full')
def clock_full(d, k):
    """Twelve small ticks meet at the top, and a spring says so"""
    x = np.zeros((2, secs(1.7)))
    for i in range(12):
        f = 1900 + 95 * i
        add(x, pan(struck(0.06, [f, f * 1.83, f * 2.9], [0.8, 0.5, 0.3], [0.012, 0.007, 0.005], 0.14, d), -0.8 + 1.6 * (i / 11)), 0.42 * (i / 12) ** 0.7, 0.35 + 0.04 * i)
    for key, g, p in ((69, 0.6, 0), (76, 0.5, -0.3), (81, 0.5, 0.3), (88, 0.25, 0)):
        add(x, pan(glassy(1.2, d, note(key), 1.1, 0.35, 0.8), p), 0.43, 0.5 * g)
    return ends(within(x, studio(), -15, tail=0.2), 0, 0.4)


@fx('overtime_on', -12.5, 1, 'V: twelve seconds in which the hero and Addie move as one')
def overtime_on(d, k):
    """The spring lets go: a hundred sheets, a clock that runs away, and everything a fifth higher than one had thought"""
    sec = 2.7
    n = secs(sec)
    t = np.arange(n) / SR
    x = np.zeros((2, n))
    add(x, thump(1.0, 130, 44, 0.6, 0.05, 1.0, d), 0, 1.4)
    add(x, wide(whoosh(1.1, d, [(0, 260), (0.25, 5200), (1.1, 1500)], 0.8, 0.7, 0.2, 1.5), d, 0.8), 0, 1.4)
    for i in range(20):
        add(x, pan(flap(0.24, d, d.uniform(0.7, 1.4), 1.0), np.sin(i * 1.9)), 0.015 + 0.045 * i, 0.6 * (1 - i / 26))
    for i in range(26):
        at = 0.03 + 0.9 * (i / 26) ** 1.5
        add(x, pan(struck(0.05, [2150 + 40 * i, 3900 + 60 * i], [0.7, 0.4], [0.010, 0.006], 0.12, d), 0.7 * np.sin(i * 1.3)), at, 0.55)
    for key, g, late, p in ((45, 0.8, 0.0, 0), (52, 0.55, 0.0, -0.3), (57, 0.5, 0.03, 0.3), (64, 0.4, 0.07, -0.5), (69, 0.34, 0.11, 0.5), (76, 0.24, 0.16, 0), (81, 0.18, 0.21, 0.3), (88, 0.12, 0.27, -0.3)):
        f = note(key)
        y = sum(np.sin(TAU * f * m * (1 + 0.0011 * s) * t + s + m) * w for m, w in ((1, 1), (2, 0.5), (3, 0.3), (4, 0.16), (6, 0.08)) for s in (-1, 1))
        add(x, pan(y * line(n, [(0, 0), (late, 0), (late + 0.06, 1), (1.3, 0.5), (sec, 0)]), p), 0, 0.17 * g)
    return ends(within(warm(x * 1.1), salon(), -14, tail=0.3), 0, 0.8)


@fx('overtime_end', -14.0, 1, 'the last cut of Overtime; the clock is empty')
def overtime_end(d, k):
    """One line drawn through everything, and the clock strikes, once, as if embarrassed"""
    x = np.zeros((2, secs(2.0)))
    cut = whoosh(0.5, d, [(0, 7200), (0.09, 5200), (0.5, 420)], 1.0, 0.5, 0.14, 1.6)
    p = np.linspace(-0.9, 0.9, len(cut))
    add(x, np.stack([cut * np.sqrt(0.5 - p / 2), cut * np.sqrt(0.5 + p / 2)]), 0, 1.7)
    add(x, thump(0.8, 120, 40, 0.4, 0.04, 0.9, d), 0.06, 1.4)
    add(x, wide(rub(0.35, d, bump(secs(0.35), 0.09, 0.03, 2.5), 2500, 12000, 400), d, 0.5), 0, 0.9)
    add(x, pan(bell(1.6, d, 440, ((0, 1),), 0.3, 0.25), 0.2), 0.42, 0.16)
    return ends(within(warm(x), land(), -15, tail=0.3), 0, 0.5)


# ---------------------------------------------------------------- Vows


@fx('vow', -19.0, 1, 'guard and use, held: a vow is sworn')
def vow(d, k):
    """A palm on steel, wax, and one's own voice lower than one knew it"""
    sec = 1.8
    n = secs(sec)
    t = np.arange(n) / SR
    x = np.zeros((2, n))
    f = note(45)
    e = line(n, [(0, 0), (0.55, 1), (0.8, 0.9), (0.82, 0.25), (sec, 0)])
    y = sum(np.sin(TAU * f * m * t + m) * w for m, w in ((1, 1), (2, 0.6), (3, 0.5), (4, 0.25), (5, 0.2), (7, 0.1)))
    add(x, y * e * (1 + 0.1 * np.sin(TAU * 5.2 * t)), 0, 0.22)
    add(x, pan(high(rub(0.6, d, line(secs(0.6), [(0, 0), (0.5, 0.8), (0.6, 0)]), 3000, 12000, 300), 2500), 0.2), 0.15, 0.35)
    from .oaths import seal

    add(x, seal(d, 0), 0.79, 1.7)
    add(x, struck(0.4, [182, 301, 466], [1, 0.7, 0.4], [0.13, 0.09, 0.06], 2.0, d), 0.80, 1.5)
    add(x, pan(glassy(1.0, d, note(76), 0.9, 0.4, 0.6), 0), 0.82, 0.16)
    return ends(within(x, salon(), -16, tail=0.3), 0.01, 0.4)


@fx('vow_kept', -20.0, 1, 'a vow is kept to the end')
def vow_kept(d, k):
    """The seal warms up instead of breaking"""
    x = np.zeros((2, secs(1.7)))
    for i, key in enumerate((69, 76, 81)):
        add(x, pan(glassy(1.5, d, note(key), 1.3, 0.4, 0.6), [-0.3, 0.3, 0][i]), 0.07 * i, 0.4)
        add(x, pan(glassy(1.5, d, note(key - 12), 1.5, 0.6, 0.3), [-0.3, 0.3, 0][i]), 0.07 * i, 0.3)
    from .oaths import seal

    add(x, seal(d, 1), 0, 1.2)
    return ends(within(x, salon(), -14, tail=0.3), 0, 0.5)


# ---------------------------------------------------------------- News


@fx('tallow', -25.0, 1, 'Tallowgate is delighted about something')
def tallow(d, k):
    """Three friendly notes that mean nothing at all"""
    x = np.zeros((2, secs(1.9)))
    # A chord nobody could object to, on an instrument that is not one.
    for i, keys in enumerate(((65, 72, 76), (67, 74, 79), (72, 76, 84))):
        for key in keys:
            n = secs(1.6 if i == 2 else 0.6)
            t = np.arange(n) / SR
            f = note(key)
            y = np.sin(TAU * f * t + 1.1 * np.sin(TAU * f * t) * np.exp(-t / 0.12)) * np.exp(-t / (0.42 if i == 2 else 0.16)) * np.minimum(1, t / 0.004)
            add(x, pan(ends(y, 0, 0.25), (key - 74) / 20), 0.14 * i, 0.16)
    return ends(within(x, studio(), -16, tail=0.2), 0, 0.4)


@fx('post', -31.0, 2, 'somebody writes on the Boards, live')
def post(d, k):
    """A pin through a slip of paper"""
    x = np.zeros(secs(0.22))
    add(x, struck(0.1, [980 + 90 * k, 2240, 3900], [0.7, 0.5, 0.3], [0.02, 0.012, 0.007], 0.3, d, 0.2), 0, 1.0)
    add(x, crackle(0.1, d, lambda s: 900 * np.exp(-s / 0.02), 0.07), 0, 0.8)
    return ends(within(x, studio(), -20, tail=0.08), 0, 0.03)


@fx('relieved', -14.0, 1, 'THE LAST LAMPLIGHTER HAS BEEN RELIEVED OF HIS OATH: a message to eleven million')
def relieved(d, k):
    """The whole ladder, once, on every bell there is, and this time it arrives"""
    sec = 8.5
    x = np.zeros((2, secs(sec)))
    steps = [66, 67, 69, 71, 73]
    for i, key in enumerate(steps):
        for o, g in ((0, 0.55), (12, 0.60), (24, 0.18)):
            add(x, pan(glassy(2.4, d, note(key + o), 1.6, 0.35, 0.7), -0.5 + 0.2 * i), 0.27 * i, g)
    home = 0.27 * 5 + 0.16
    for a3, g, p in ((146.83, 0.55, 0), (293.66, 0.45, -0.35), (587.33, 0.24, 0.35)):
        add(x, pan(bell(sec - home, d, a3, ((0, 1),), 0.35, 0.8, clapper=0.5), p), home, g)
    for key, g, p in ((74, 0.4, 0), (78, 0.28, -0.4), (81, 0.28, 0.4), (86, 0.26, 0.1), (90, 0.12, -0.3), (98, 0.10, 0.2)):
        add(x, pan(glassy(4.5, d, note(key), 3.2, 0.3, 0.8), p), home + 0.012, g)
    # Eleven million people look up from what they are doing.
    n = secs(3.4)
    add(x, wide(moving(air(n, d), line(n, [(0, 300), (0.9, 1800), (3.4, 500)], 'exp'), 0.8, 'band') * line(n, [(0, 0), (0.8, 1), (3.4, 0)]), d, 0.9, 200), home - 0.3, 0.35)
    return ends(within(x, church(), -11, tail=0.6), 0, 2.4)


@fx('marches_fold', -12.5, 1, 'Friday, midnight: meadow, town and wood are folded away like scenery, as far as the kerb')
def marches_fold(d, k):
    """Three creases, each a mile long, coming nearer; and at the kerb of the Avenue it stops, and nobody breathes"""
    sec = 7.4
    out = np.zeros((2, secs(sec)))
    for i, (at, long, big) in enumerate(((0.0, 2.0, 1.0), (1.9, 1.8, 1.25), (3.6, 1.7, 1.6))):
        n = secs(long)
        t = np.arange(n) / n
        # A nail runs along the edge of the world.
        run = air(n, d) * 1.0
        run = moving(run, 180 + 1500 * t ** 1.5 * big ** 0.5, 0.8, 'band') * np.sin(np.pi * np.clip(t * 1.04, 0, 1)) ** 0.7 * (0.5 + 0.9 * low(np.abs(air(n, d)), 26) * 3.2)
        p = (np.linspace(-0.95, 0.6, n) if i % 2 == 0 else np.linspace(0.95, -0.6, n))
        add(out, np.stack([run * np.sqrt(0.5 - p / 2), run * np.sqrt(0.5 + p / 2)]), at, 1.5 * big)
        add(out, wide(crackle(long, d, lambda s, long=long: 420 * (s / long) ** 2 + 30, 0.10, 500, 5000, 0.002, 0.014), d, 0.7, 300), at, 0.9 * big)
        # And lies down.
        end = at + long
        add(out, thump(1.2, 90 / big ** 0.4, 33, 0.55 * big ** 0.5, 0.06, 1.0, d), end - 0.02, 0.9 * big)
        add(out, wide(tone(air(secs(0.5), d), {60: 0, 260: 0, 1100: -5, 4000: -12, 11000: -26}) * fall(secs(0.5), 0.26, 0.004), d, 0.6, 150), end - 0.02, 1.2 * big)
        add(out, wide(crease(0.5, d, 0.5, 0.5), d, 0.5, 300), end - 0.42, 1.2)
    # It has come as far as the kerb. A last leaf touches the stone.
    add(out, pan(flap(0.35, d, 1.6, 0.3), 0.3), 5.75, 0.35)
    out = warm(out * 1.1)
    return ends(within(out, land(), -12, tail=0.3), 0.02, 1.0)


@fx('crack_sky', -20.0, 1, 'Saturday, and `free`: a tear in the sky with things coming out')
def crack_sky(d, k):
    """The blue is a sheet, and somebody pulls"""
    sec = 2.6
    n = secs(sec)
    x = np.zeros((2, n))
    v = line(n, [(0, 0), (0.1, 0.8), (0.9, 1.0), (1.3, 0.2), (sec, 0)])
    rip = rub(sec, d, np.clip(v, 0, 1), 500, 6500, 75, 0.95) * 1.5 + crackle(sec, d, lambda s: 1100 * np.interp(s, [0, 0.1, 0.9, 1.3], [0, 1, 1, 0]), 0.14, 500, 6500, 0.002, 0.01)
    add(x, wide(rip, d, 0.5, 300), 0, 1.0)
    t = np.arange(n) / SR
    for key, g, p in ((45, 0.4, 0), (52, 0.3, -0.5), (69, 0.12, 0.5), (76, 0.08, 0)):
        f = note(key)
        add(x, pan((np.sin(TAU * f * t) + 0.7 * np.sin(TAU * f * 1.004 * t)) * line(n, [(0, 0), (0.9, 0.6), (1.4, 1), (sec, 0)]), p), 0, 0.35 * g)
    return ends(within(x, land(), -13, tail=0.4), 0.004, 0.7)


# ---------------------------------------------------------------- Beasts of paper, and what gives a blow away


@fx('growl', -20.0, 3, 'a Crease, or Dogear, means it')
def growl(d, k):
    """The edges of two hundred pages run off a thumb, slowly enough to be a throat"""
    sec = [1.1, 0.9, 1.3][k]
    n = secs(sec)
    t = np.arange(n) / SR
    rate = line(n, [(0, 34), (sec * 0.4, 52 - 4 * k), (sec, 30)]) * (1 + 0.08 * np.sin(TAU * 5.3 * t))
    ph = np.cumsum(rate) / SR
    at = np.flatnonzero(np.diff(np.floor(ph)) > 0) / SR
    e = line(n, [(0, 0), (0.12, 0.8), (sec * 0.5, 1), (sec - 0.1, 0.4), (sec, 0)])
    x = np.zeros(n)
    for a in at:
        y = struck(0.05, *spread(d, 14, 240, 4200, -2.2, 0.024, 0.004), 0.35, d, 0.4)
        add(x, y, a + d.normal(0, 0.0012), np.interp(a, t[::100], e[::100]) * d.uniform(0.7, 1.1))
    x += tone(air(n, d), SHEET) * e * (0.5 + 0.5 * np.sin(TAU * ph)) ** 2 * 0.16
    x = peak(peak(x, 420, 6, 1.5), 1150, 5, 1.8)
    return ends(within(warm(x * 2), land(), -20, tail=0.15), 0.005, 0.08)


@fx('snarl', -18.0, 2, 'Dogear leaps')
def snarl(d, k):
    """The same pages, all at once"""
    sec = 0.75
    n = secs(sec)
    ph = np.cumsum(line(n, [(0, 58), (0.22, 104), (sec, 46)])) / SR
    at = np.flatnonzero(np.diff(np.floor(ph)) > 0) / SR
    x = np.zeros(n)
    for a in at:
        add(x, struck(0.04, *spread(d, 14, 330, 6200, -1.4, 0.016, 0.004), 0.22, d, 0.4), a + d.normal(0, 0.001), np.interp(a, [0, 0.06, 0.3, sec], [0.3, 1, 0.8, 0.05]) * d.uniform(0.7, 1.1))
    x = peak(peak(x, 640, 6, 1.4), 1700, 5, 1.6)
    add(x, flap(0.3, d, 1.5, 1.2), 0.03, 1.1)
    return ends(within(warm(x * 2), land(), -20, tail=0.15), 0.002, 0.08)


@fx('tell_dodge', -25.0, 2, 'a red edge: this blow must be dodged')
def tell_dodge(d, k):
    """A rasp, low and dry: iron over a whetstone, once"""
    n = secs(0.34)
    v = line(n, [(0, 0), (0.05, 0.8), (0.24, 1.0), (0.34, 0)])
    x = moving(air(n, d), line(n, [(0, 700), (0.34, 1500 + 200 * k)], 'exp'), 3.0, 'band') * v * (0.4 + 1.2 * low(np.abs(air(n, d)), 90) * 3.2)
    x += ring(n, [311, 330], 0.10, 0.25) * v
    return ends(within(x, land(), -21, tail=0.1), 0.004, 0.05)


@fx('tell_area', -25.0, 2, 'a mark on the ground: do not stand there')
def tell_area(d, k):
    """The ground hums before it is hit"""
    n = secs(0.6)
    t = np.arange(n) / SR
    f = 92 * (1 + 0.5 * (t / 0.6) ** 2)
    ph = TAU * np.cumsum(f) / SR
    x = warm((np.sin(ph) + 0.6 * np.sin(2.01 * ph) + 0.4 * np.sin(3.02 * ph)) * (0.7 + 0.3 * np.sin(TAU * (9 + 14 * t) * t)) * 1.8) * line(n, [(0, 0), (0.1, 0.7), (0.52, 1), (0.6, 0)])
    x += high(crackle(0.6, d, lambda s: 500 * s, 0.06, 500, 3000, 0.002, 0.01), 300)
    return ends(within(wide(x, d, 0.5, 150), land(), -20, tail=0.1), 0.01, 0.05)


@fx('tell_grab', -25.0, 2, 'a hand held out: nobody should take it')
def tell_grab(d, k):
    """Leather opens, and somebody breathes in"""
    n = secs(0.5)
    m = np.cumsum(np.geomspace(0.012, 0.022, 14))
    x = pings(n, m, d.normal(520 + 60 * k, 30, 14), 0.22, 0.022) + pings(n, m, d.normal(1180, 60, 14), 0.10, 0.012)
    x += moving(air(n, d), line(n, [(0, 500), (0.45, 1700), (0.5, 1200)]), 1.6, 'band') * line(n, [(0, 0), (0.1, 0.1), (0.42, 1), (0.47, 0), (0.5, 0)]) * 0.7
    return ends(within(x, land(), -21, tail=0.1), 0.004, 0.04)


@fx('notch', -19.0, 1, 'Monday: his hook cuts a notch into one\'s weapon, and it stays')
def notch(d, k):
    """Steel gives up a crumb of itself"""
    from .answers import A
    from matter import blade

    x = np.zeros(secs(1.3))
    bite = high(rub(0.16, d, line(secs(0.16), [(0, 0.2), (0.12, 1.2), (0.16, 0)]), 2000, 12000, 180, 0.95), 1500)
    add(x, peak(bite, 3100, 6, 2.0), 0, 1.2)
    add(x, blade(1.1, d, [(A * 4, 0.3, 0.8), (A * 4 * 1.06, 0.22, 0.6)], 0.7, 40, 2600, 13000, -1.0, 0.08), 0.14, 0.7)
    add(x, struck(0.12, *spread(d, 16, 2600, 9000, -1, 0.02, 0.008), 0.08, d) * 2, 0.55, 0.35)
    return ends(within(wide(x, d, 0.3, 900), land(), -18, tail=0.2), 0, 0.2)
