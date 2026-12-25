"""The page itself. By day it is stationery, by night dark glass with a crack in it; the same key has a sound in both."""
import numpy as np

from kit import SR, TAU, add, air, band, bump, ends, fall, high, line, low, moving, note, office, pan, peak, pings, ring, salon, scatter, secs, studio, tone, warm, wide, within
from matter import SHEET, crackle, flap, glassy, rub, spread, struck, thump, whoosh, wooden

from . import fx
from .answers import TABLE, tapped


@fx('point', -34.0, 3, 'by night: another line, another button is looked at')
def point(d, k):
    """A fingernail on dark glass"""
    f = [3050, 3180, 2960][k]
    x = struck(0.09, f * np.array([1, 1.93, 0.5]), [0.8, 0.35, 0.3], [0.018, 0.009, 0.014], 0.22, d)
    return ends(within(x, studio(), -24, tail=0.05), 0, 0.02)


@fx('point_day', -35.0, 4, 'the same by day')
def point_day(d, k):
    """The point of a pencil touches paper"""
    x = struck(0.06, [1180 + 60 * k, 2900, 5100, 420], [0.7, 0.5, 0.25, 0.6], [0.012, 0.007, 0.004, 0.02], 0.3, d, 0.3)
    x += tone(air(len(x), d), SHEET) * fall(len(x), 0.012) * 0.10
    return ends(within(x, office(), -24, tail=0.05), 0, 0.02)


@fx('pick', -27.0, 2, 'by night: chosen')
def pick(d, k):
    """The same glass, touched as if one meant it: E and A"""
    x = np.zeros(secs(0.5))
    add(x, glassy(0.45, d, note(88), 0.16, 0.35, 0.5), 0, 0.5)
    add(x, glassy(0.45, d, note(93), 0.30, 0.3, 0.6), 0.042, 0.6)
    add(x, struck(0.05, *spread(d, 12, 1500, 6000, -3, 0.008, 0.003), 0.15, d), 0, 0.5)
    return ends(within(x, studio(), -19, tail=0.12), 0, 0.08)


@fx('pick_day', -27.0, 3, 'the same by day')
def pick_day(d, k):
    """A tick in a box, with a good pencil"""
    x = np.zeros(secs(0.28))
    from .pencil import stroke

    for at, sec, g in ((0, 0.055, 0.8), (0.07, 0.10, 1.1)):
        n = secs(sec)
        add(x, stroke(d, sec, 1.1 * np.sin(np.pi * np.arange(n) / n) ** 0.5, 0.1, 1.6), at, g)
    return ends(within(x, office(), -20, tail=0.1), 0, 0.03)


@fx('next', -31.0, 3, 'the next line of a conversation; a window closes')
def next_(d, k):
    """The corner of a sheet"""
    x = crackle(0.15, d, lambda s: 900 * np.exp(-((s - 0.03) / 0.02) ** 2), 0.08) + tone(air(secs(0.15), d), SHEET) * bump(secs(0.15), 0.035, 0.014, 1.7) * 0.6
    return ends(within(x, studio(), -21, tail=0.06), 0.001, 0.03)


@fx('deny', -26.0, 2, 'it cannot be done, not now')
def deny(d, k):
    """Two soft knocks of knuckles, the second lower"""
    x = np.zeros(secs(0.36))
    for at, f, g in ((0, 262, 1.0), (0.115, 208, 0.9)):
        add(x, struck(0.22, f * np.array([1, 1.58, 2.4, 4.1]), [1, 0.5, 0.25, 0.1], [0.06, 0.04, 0.025, 0.012], 1.8, d, 0.2), at, g)
    return ends(within(x, studio(), -19, tail=0.1), 0, 0.05)


@fx('system', -24.0, 1, 'the dry little window of the game opens')
def system(d, k):
    """Dark glass slides out of dark glass; a crack runs through it and is part of the design"""
    x = np.zeros((2, secs(0.95)))
    add(x, wide(whoosh(0.32, d, [(0, 900), (0.2, 3300), (0.32, 2200)], 1.4, 0, 0.55, 1.8), d, 0.6), 0, 0.7)
    add(x, pan(high(crackle(0.12, d, lambda s: 900 * np.exp(-s / 0.03), 0.06, 3000, 11000, 0.0008, 0.003), 2500), 0.3), 0.20, 0.8)
    for key, g, p in ((81, 0.34, -0.2), (88, 0.26, 0.25)):
        add(x, pan(glassy(0.7, d, note(key), 0.55, 0.4, 0.5), p), 0.21, g)
    return ends(within(x, studio(), -18, tail=0.12), 0.002, 0.15)


@fx('toast', -28.0, 2, 'a small notice at the edge')
def toast(d, k):
    """A slip of paper is pushed under the door"""
    x = rub(0.17, d, bump(secs(0.17), 0.07, 0.04), 1600, 7000) * 0.8
    x = np.concatenate([x, np.zeros(secs(0.35))])
    add(x, glassy(0.4, d, note([88, 85][k]), 0.35, 0.4, 0.4), 0.11, 0.35)
    return ends(within(x, studio(), -19, tail=0.1), 0.002, 0.06)


@fx('caption', -18.0, 1, 'a fight is a case: [HANDLE] v. The Toll Keeper')
def caption(d, k):
    """Type is set: a bar of lead goes down on the stone, and a rule is drawn under it"""
    x = np.zeros((2, secs(1.25)))
    add(x, thump(0.4, 105, 56, 0.18, 0.025, 0.8, d), 0, 1.1)
    add(x, wide(struck(0.4, *spread(d, 40, 380, 7500, -2.4, 0.07, 0.014), 0.35, d, 0.3), d, 0.4, 500), 0, 3.4)
    n = secs(0.5)
    v = line(n, [(0, 0), (0.04, 0.8), (0.38, 0.9), (0.44, 0), (0.5, 0)])
    r = rub(0.5, d, v, 1800, 9000, 300)
    p = np.linspace(-0.7, 0.7, n)
    add(x, np.stack([r * np.sqrt(0.5 - p / 2), r * np.sqrt(0.5 + p / 2)]), 0.16, 0.45)
    return ends(within(warm(x), studio(), -15, tail=0.2), 0, 0.12)


@fx('settled', -17.0, 1, 'a case is settled')
def settled(d, k):
    """The bar of lead again, and a chord that signs"""
    x = np.zeros((2, secs(2.0)))
    add(x, caption(d, 0), 0, 0.8)
    for i, key in enumerate((57, 64, 69, 76)):
        add(x, pan(glassy(1.8, d, note(key), 1.6, 0.5, 0.5), [-0.3, 0.3, -0.1, 0.2][i]), 0.02 * i, 0.4)
    return ends(within(x, salon(), -15, tail=0.3), 0, 0.5)


@fx('title_day', -19.0, 1, 'TUESDAY is stamped onto the living picture')
def title_day(d, k):
    """A date stamp: the wheels turn, and it goes down"""
    from .oaths import stamp_down

    x = np.zeros(secs(0.8))
    for i in range(4):
        add(x, struck(0.05, [1750 + 40 * i, 2960, 5100], [0.6, 0.4, 0.2], [0.010, 0.006, 0.004], 0.18, d, 0.3), 0.036 * i, 0.45)
    add(x, stamp_down(d, 0.5, 0.9, 1.1, 0.8), 0.21, 1.0)
    return ends(within(warm(x), office(), -15, tail=0.2), 0, 0.08)


@fx('sketch', -26.0, 2, 'a panel of the page is drawn in ink')
def sketch(d, k):
    """A brush, one long stroke and three short ones"""
    from .pencil import stroke

    sec = 0.62
    n = secs(sec)
    t = np.arange(n) / SR
    v = bump(n, 0.14, 0.07) + 0.8 * bump(n, 0.36, 0.022) + 0.7 * bump(n, 0.44, 0.02) + 0.9 * bump(n, 0.53, 0.025)
    x = tone(rub(sec, d, v, 700, 5200, 150, 0.6), {200: -4, 900: 2, 2500: 0, 6000: -8, 12000: -22})
    return ends(within(wide(x, d, 0.4, 800), studio(), -19, tail=0.1), 0.002, 0.05)


@fx('level', -18.0, 1, 'a level; a skill is kept')
def level(d, k):
    """Three steps of a stair, and the paper it is written on"""
    x = np.zeros((2, secs(2.3)))
    for i, (key, at) in enumerate(((69, 0.0), (76, 0.10), (81, 0.20), (85, 0.32))):
        add(x, pan(glassy(1.9, d, note(key), 1.4, 0.35, 0.8), [-0.35, 0.3, -0.1, 0.15][i]), at, 0.5)
        add(x, pan(glassy(1.9, d, note(key - 12), 1.5, 0.6, 0.4), [0.35, -0.3, 0.1, -0.15][i]), at, 0.35)
    add(x, wide(whoosh(0.6, d, [(0, 700), (0.35, 5200), (0.6, 7000)], 1.0, 0, 0.6, 1.8), d, 0.7), 0, 0.35)
    add(x, flap(0.25, d, 1.1, 0.8), 0.33, 0.5)
    return ends(within(x, salon(), -14, tail=0.3), 0, 0.6)


@fx('lock', -28.0, 1, 'one has an eye on somebody')
def lock(d, k):
    """Two dry ticks of a lens"""
    x = np.zeros(secs(0.16))
    for at, f in ((0, 2050), (0.048, 2750)):
        add(x, struck(0.06, [f, f * 1.71, f * 2.6], [0.8, 0.5, 0.3], [0.011, 0.007, 0.004], 0.14, d, 0.3), at, 1.0)
    return ends(within(x, studio(), -23, tail=0.06), 0, 0.03)


@fx('pay', -25.0, 2, 'the pay of the day')
def pay(d, k):
    """Small change in a tin drawer"""
    from matter import coin
    from .office import tin

    x = coin(0.5, d, [(0.02 + 0.05 * i * d.uniform(0.7, 1.3), d.uniform(0.4, 1.0)) for i in range(4)], 4300, 0.16) * 0.6
    add(x, tin(0.3, d, 420, 0.05, 0.8, 20), 0.20, 0.7)
    return ends(within(x, office(), -18, tail=0.12), 0, 0.06)
