"""Other people: a crowd with lanterns, a drum major with a door, the queue, and those who work in the Archive."""
import numpy as np

from kit import SR, TAU, add, air, band, bump, db, dice, drive, ends, fall, halls, high, land, line, low, moving, note, office, pan, peak, pings, room, scatter, secs, studio, tone, warm, wide, within
from matter import SHEET, bounces, coin, crackle, crease, flap, glassy, rub, spread, struck, thump, whoosh, wooden

from . import fx
from .office import tin

# ---------------------------------------------------------------- Number 14

#: Somebody's front door: four panels in a frame, and behind them nothing.
DOOR = np.array([84, 131, 176, 223, 289, 362, 455, 590, 760, 1010])


def knock(d, sec, hard=1.0, whole=1.0, knocker=1.0, slot=1.0):
    """A fist in a glove on a front door. It is not a drum: the knocker falls back late, and the letter slot has the last word."""
    x = np.zeros(secs(sec))
    f = DOOR * d.normal(1, 0.006, len(DOOR))
    a = np.array([0.55, 0.8, 0.95, 1.0, 1.05, 1.05, 1.0, 0.95, 0.8, 0.6]) * np.linspace(whole, 1, len(DOOR))
    t = np.array([0.30, 0.25, 0.2, 0.17, 0.14, 0.12, 0.10, 0.075, 0.055, 0.04]) * (0.55 + 0.45 * whole)
    add(x, struck(sec, f, a, t, 1.25 / hard, d, 0.3), 0, 2.6)
    add(x, thump(0.3, 128, 88, 0.16, 0.02, 0.5, d), 0, 0.32 * whole)
    add(x, struck(0.1, *spread(d, 30, 700, 6500, -2, 0.03, 0.007), 0.22, d) * 3.0, 0.001)
    # The frame.
    add(x, struck(0.15, [640, 930, 1480], [0.7, 0.5, 0.3], [0.03, 0.022, 0.014], 0.6, d, 0.4), 0.018, 0.5)
    if whole < 1:
        # Splinters that are still on speaking terms.
        m = 0.012 + np.cumsum(d.exponential(0.011, 9))
        x += pings(len(x), m, d.uniform(700, 3400, 9), 0.35 * (1 - whole) * np.exp(-m / 0.05), 0.016, d)
    iron = np.array([1240, 1262, 2380, 3570, 5150, 6900])
    for at, g in bounces(0.062, 0.62, 3, 0.071 + d.uniform(-0.006, 0.006), 1.0, 0.5):
        add(x, struck(0.25, iron * d.normal(1, 0.002), [0.6, 0.4, 0.5, 0.4, 0.25, 0.15], [0.11, 0.10, 0.07, 0.05, 0.03, 0.02], 0.2, d), at, 0.42 * g * knocker)
        add(x, wooden(0.1, d, [340, 610, 980], 0.03, 0.8, -2), at, 0.28 * g * knocker)
    for at, g in ((0.106, 1.0), (0.139, 0.6), (0.160, 0.3)):
        add(x, tin(0.12, d, 1900, 0.03, 0.3, 14, -1.5), at + d.uniform(-0.004, 0.004), 0.42 * g * slot)
    return x


@fx('door_beat', -14.5, 5, 'Big Quiet beats time on her front door, number 14; Friday, in the dark, one finds him by it')
def door_beat(d, k):
    """A gloved fist on a wooden front door: panels, knocker, letter slot"""
    x = knock(d, 0.62, [1.0, 0.8, 1.15, 0.9, 1.05][k], 1.0, [1, 0.7, 1.1, 0.5, 0.9][k], [1, 0.8, 0.6, 1.1, 0.9][k])
    return ends(within(warm(x * 1.1), land(), -17, tail=0.3), 0, 0.12)


@fx('door_beat_left', -15.0, 4, 'the same on what is left of the door')
def door_beat_left(d, k):
    """Half a front door: less wood, more opinion"""
    x = knock(d, 0.55, [1.2, 1.0, 1.3, 1.1][k], 0.35, [0, 0.9, 0.4, 0.7][k], [1.3, 1.0, 1.4, 1.1][k])
    return ends(within(warm(x * 1.1), land(), -17, tail=0.3), 0, 0.1)


@fx('door_block', -14.0, 2, 'a blow lands on the door instead of on her')
def door_block(d, k):
    """Something very heavy knocks, and nobody is at home"""
    x = np.zeros(secs(1.0))
    add(x, knock(d, 0.9, 0.75, 1.0, 1.4, 1.4), 0, 1.0)
    add(x, thump(0.6, 116, 52, 0.3, 0.035, 1.0, d), 0, 1.2)
    add(x, knock(d, 0.6, 1.2, 0.8, 0.8, 1.0), 0.11, 0.3)
    return ends(within(warm(x * 1.4), land(), -16, tail=0.35), 0, 0.2)


@fx('door_split', -11.5, 1, 'Friday, phase one: the door splits')
def door_split(d, k):
    """Oak lets go along the grain, from top to bottom; a knocker rolls away"""
    sec = 2.5
    x = np.zeros((2, secs(sec)))
    add(x, knock(d, 1.0, 0.7, 1.0, 1.0, 1.0), 0, 1.2)
    add(x, thump(0.8, 120, 46, 0.4, 0.04, 1.0, d), 0, 1.6)
    t, gap = 0.03, 0.045
    while t < 0.62:
        y = struck(0.2, *spread(d, 30, 380, 8000, -2.2, 0.045, 0.008), 0.16, d, 0.4) * 3.2
        add(x, pan(y, d.uniform(-0.4, 0.4)), t, d.uniform(0.4, 1.0))
        add(x, pan(crackle(0.08, d, 1600, 0.12, 700, 6000, 0.002, 0.009), d.uniform(-0.5, 0.5)), t, 1.0)
        t += gap * d.uniform(0.6, 1.4)
        gap *= 0.97
    for i in range(12):
        at = 0.5 + 0.7 * d.random()
        for b, g in bounces(d.uniform(0.09, 0.16), 0.6, 3, at, 1.0, 0.5):
            f = d.uniform(420, 1500)
            add(x, pan(wooden(0.12, d, [f, f * 1.6, f * 2.5], 0.04, 0.8, -1.5), d.uniform(-0.8, 0.8)), b, 0.35 * g)
    iron = np.array([1240, 1262, 2380, 3570, 5150, 6900])
    at, gap, g = 0.92, 0.17, 1.0
    while gap > 0.018:
        add(x, pan(struck(0.3, iron, [0.6, 0.4, 0.5, 0.4, 0.25, 0.15], [0.16, 0.14, 0.09, 0.06, 0.04, 0.02], 0.2, d), 0.6), at, 0.42 * g)
        at += gap
        gap *= 0.80
        g *= 0.86
    return ends(within(warm(x * 1.2), land(), -15, tail=0.35), 0, 0.3)


@fx('card_wall', -17.0, 1, 'the other glove is thrown down: a challenge')
def card_wall(d, k):
    """Leather on stone, once, and three hundred people stop talking"""
    x = np.zeros((2, secs(0.9)))
    add(x, tone(air(secs(0.12), d), {150: -4, 600: 0, 2500: -3, 9000: -12}) * fall(secs(0.12), 0.07, 0.001), 0, 1.6)
    add(x, struck(0.3, [180, 296, 470, 820], [1, 0.8, 0.5, 0.3], [0.07, 0.05, 0.035, 0.02], 1.6, d, 0.5), 0, 1.6)
    return ends(within(x, halls(), -13, tail=0.8), 0, 0.4)


# ---------------------------------------------------------------- Lanterns


@fx('lantern', -23.0, 8, 'Friday: somebody has come with a light. Sixty of these, one by one')
def lantern(d, k):
    """Two steps, a wire handle, a little door of glass, a flame"""
    x = np.zeros((2, secs(1.5)))
    p = d.uniform(-0.2, 0.2)
    for i, at in enumerate((0.0, 0.24 + 0.03 * d.random())):
        add(x, pan(thump(0.2, 130, 72, 0.07, 0.02, 0.6, d) * 0.7 + 0.6 * high(crackle(0.2, d, lambda s: 900 * np.exp(-s / 0.03), 0.08, 900, 5500), 500), p), at, 0.5)
    f = [2210, 2480, 1960, 2730, 2350, 3010, 2090, 2590][k]
    for at, g in bounces(0.10, 0.75, 3, 0.36, 1.0, 0.6):
        add(x, pan(struck(0.5, f * np.array([1, 1.52, 2.34, 3.4]), [0.4, 0.35, 0.2, 0.1], [0.20, 0.12, 0.07, 0.03], 0.18, d), p), at, 0.55 * g)
    n = secs(0.8)
    wuff = moving(air(n, d), line(n, [(0, 190), (0.05, 820), (0.2, 330), (0.8, 240)], 'exp'), 0.8, 'low') * fall(n, 0.38, 0.014)
    add(x, pan(wuff, p), 0.58, 1.6)
    # Everybody's light has a note of its own, and all of them belong to D.
    key = [62, 69, 66, 74, 64, 71, 57, 78][k]
    add(x, pan(glassy(0.9, d, note(key + 12), 0.7, 0.8, 0.4) * np.minimum(1, np.arange(secs(0.9)) / secs(0.04)), p), 0.60, 0.10)
    return ends(within(x, land(), -16, tail=0.3), 0, 0.2)


@fx('board_flip', -21.0, 2, 'NOW SERVING: the board at the gate turns over')
def board_flip(d, k):
    """Little black leaves of tin fall past each other until they agree on a number"""
    x = np.zeros((2, secs(1.9)))
    for col in range(4):
        t, end = 0.02 * col, [0.5, 0.75, 1.05, 1.4][col]
        while t < end:
            y = tin(0.05, d, 900 + 90 * col, 0.010, 0.22, 16, -1.5) * 1.5 + struck(0.05, [430 + 25 * col], [0.5], [0.014], 0.6, d)
            add(x, pan(y, -0.45 + 0.3 * col), t, d.uniform(0.5, 1.0))
            t += d.uniform(0.9, 1.1) * 0.052
        add(x, pan(tin(0.12, d, 640, 0.03, 0.4, 20, -1.5) * 1.6, -0.45 + 0.3 * col), end, 1.2)
    return ends(within(x, land(), -18, tail=0.25), 0, 0.1)


# ---------------------------------------------------------------- The queue by day


@fx('chair_fold', -25.0, 2, 'the queue at the Avenue: a folding chair')
def chair_fold(d, k):
    """Canvas, two hinges, and somebody sits down with a number"""
    x = np.zeros(secs(0.9))
    for at, g in ((0.0, 0.7), (0.17, 1.0)):
        add(x, wooden(0.25, d, [310, 520, 840, 1390], 0.06, 1.0, -1.5), at, 0.9 * g)
        add(x, struck(0.12, [1900, 3250, 4800], [0.4, 0.3, 0.2], [0.03, 0.02, 0.012], 0.2, d), at + 0.012, 0.6 * g)
    n = secs(0.3)
    add(x, tone(air(n, d), {120: -3, 350: 0, 1200: -5, 4000: -14}) * bump(n, 0.08, 0.035, 2.0), 0.33, 1.1)
    m = np.cumsum(np.geomspace(0.008, 0.018, 9))
    add(x, pings(secs(0.4), m, d.normal(760, 40, 9), 0.18, 0.02), 0.42)
    return ends(within(x, land(), -19, tail=0.25), 0.002, 0.08)


@fx('soup', -27.0, 1, 'the queue at the Avenue: somebody sells soup')
def soup(d, k):
    """A ladle, a tin cup, and it is still hot"""
    x = np.zeros(secs(1.6))
    add(x, struck(0.6, 640 * np.array([1, 2.3, 3.9, 5.8]), [0.6, 0.5, 0.3, 0.15], [0.35, 0.2, 0.1, 0.05], 0.5, d), 0, 0.7)
    b = scatter(d, lambda s: 130 * bump_(s, 0.75, 0.2), 1.4)
    f = np.interp(b, [0.4, 1.2], [420, 980]) * np.exp(d.normal(0, 0.25, len(b)))
    x += pings(len(x), b, f, 0.12 * d.exponential(1, len(b)), 0.028, d)
    x += band(air(len(x), d), 500, 2600) * bump(len(x), 0.75, 0.18) * 0.12
    add(x, struck(0.3, 1130 * np.array([1, 1.9, 3.1]), [0.5, 0.3, 0.2], [0.10, 0.06, 0.03], 0.4, d), 1.18, 0.5)
    return ends(within(x, land(), -20, tail=0.2), 0, 0.1)


def bump_(t, at, wide_):
    return np.exp(-0.5 * ((t - at) / wide_) ** 2)


# ---------------------------------------------------------------- The Archive


def runner(d, sec, v, dark=1.0):
    """A wooden drawer on wooden runners, with something in it."""
    n = secs(sec)
    x = tone(air(n, d), {80: -4, 210: 2, 520: 1, 1300: -5, 4000: -14, 11000: -30}) * v * (0.45 + 0.7 * low(np.abs(air(n, d)), 30) * 3.5)
    ph = np.cumsum(v * 90) / SR
    x += np.sin(TAU * ph * 3.1) * np.sin(TAU * ph) * v * 0.05
    return x * dark


@fx('drawer', -19.0, 3, 'the Archive: a drawer is opened')
def drawer(d, k):
    """Long, of oak, a hundred years of cards"""
    sec = [1.0, 0.85, 1.15][k]
    n = secs(sec + 0.35)
    v = line(n, [(0, 0), (0.05, 0.7), (sec * 0.7, 1.0), (sec - 0.03, 0.6), (sec, 0), (sec + 0.35, 0)])
    x = runner(d, sec + 0.35, v)
    add(x, struck(0.3, [1320, 2510, 3980], [0.5, 0.35, 0.2], [0.07, 0.04, 0.02], 0.25, d), 0, 0.5)
    add(x, wooden(0.35, d, [128, 204, 331, 512], 0.13, 2.2, -2), sec, 1.5)
    add(x, crackle(0.3, d, lambda s: 800 * np.exp(-s / 0.07), 0.07, 1200, 6500), sec, 1.0)
    return ends(within(x, halls(), -13, tail=0.8), 0.002, 0.5)


@fx('drawer_shut', -18.0, 2, 'the Archive: a drawer is pushed home; the right one')
def drawer_shut(d, k):
    """It runs, it lands, the brass label shivers"""
    sec = [0.42, 0.55][k]
    n = secs(sec + 0.5)
    v = line(n, [(0, 0), (0.05, 0.8), (sec - 0.01, 1.2), (sec, 0), (sec + 0.5, 0)])
    x = runner(d, sec + 0.5, v)
    add(x, wooden(0.4, d, [101, 167, 262, 410, 655], 0.16, 2.0, -1.8), sec, 2.4)
    add(x, struck(0.3, [2840, 4130, 6250], [0.4, 0.3, 0.15], [0.09, 0.05, 0.03], 0.2, d), sec + 0.012, 0.35)
    return ends(within(x, halls(), -12, tail=0.9), 0.002, 0.5)


@fx('drawer_shot', -14.5, 3, 'the Registrar shoots out a drawer; one can run up them like stairs')
def drawer_shot(d, k):
    """The same, as an argument"""
    n = secs(0.8)
    v = line(n, [(0, 0), (0.012, 1.3), (0.15, 1.1), (0.17, 0), (0.8, 0)])
    x = runner(d, 0.8, v) * 1.8
    add(x, thump(0.4, 170, 74, 0.2, 0.03, 0.8, d), 0, 0.9)
    add(x, wooden(0.5, d, [109, 172, 274, 431, 690], 0.17, 1.6, -1.2), 0.165, 2.6)
    add(x, struck(0.25, [2840, 4130, 6250], [0.4, 0.3, 0.15], [0.09, 0.05, 0.03], 0.2, d), 0.18, 0.5)
    add(x, crackle(0.4, d, lambda s: 1500 * np.exp(-s / 0.09), 0.08, 1200, 7000), 0.17, 1.0)
    return ends(within(warm(x), halls(), -14, tail=0.9), 0, 0.5)


@fx('usher', -21.0, 3, 'an Usher: this way out, please')
def usher(d, k):
    """White gloves, a torch, and carpet: a step one hears only because one is not supposed to be here"""
    x = np.zeros((2, secs(0.9)))
    add(x, tone(air(secs(0.25), d), {90: 0, 260: 0, 900: -10, 3000: -20}) * bump(secs(0.25), 0.04, 0.016, 2.5), 0, 1.4)
    add(x, struck(0.12, [1460, 2590, 4420, 380], [0.7, 0.5, 0.3, 0.5], [0.018, 0.012, 0.008, 0.03], 0.3, d, 0.3), 0.20, 0.8)
    n = secs(0.5)
    t = np.arange(n) / SR
    f = [430, 395, 465][k]
    hum = (np.sin(TAU * f * t) + 0.3 * np.sin(2 * TAU * f * t)) * line(n, [(0, 0), (0.08, 1), (0.22, 0.8), (0.5, 0)]) * (1 - 0.0 * t)
    add(x, pan(hum * (1 + 0.15 * np.sin(TAU * 6 * t)), 0.2), 0.24, 0.12)
    return ends(within(x, halls(), -12, tail=0.8), 0.002, 0.4)


@fx('registrar', -15.0, 2, 'the Registrar speaks, or turns to you with everything he has')
def registrar(d, k):
    """A cabinet as large as a church breathes in; forty drawers settle"""
    sec = 2.4
    n = secs(sec)
    t = np.arange(n) / SR
    x = np.zeros((2, n))
    groan = np.zeros(n)
    m, at, gap = [], 0.05, 0.021
    while at < 1.5:
        m.append(at)
        gap *= 1 + 0.02 * np.sin(at * 9)
        at += gap * d.uniform(0.92, 1.08)
    m = np.array(m)
    for f, a, u in ((74, 1.0, 0.09), (148, 0.7, 0.06), (231, 0.6, 0.05), (402, 0.35, 0.03), (705, 0.2, 0.02)):
        groan += pings(n, m, f * (1 + 0.05 * np.sin(m * 2.5)), a * bump_(m, 0.7, 0.45), u)
    add(x, wide(groan, d, 0.4, 200), 0, 1.0)
    for i in range(26):
        at = 0.35 + 1.5 * d.random()
        f = d.uniform(150, 420)
        add(x, pan(wooden(0.25, d, [f, f * 1.6, f * 2.6], 0.07, 1.8, -2), d.uniform(-0.9, 0.9)), at, 0.45 * d.uniform(0.3, 1))
    add(x, wide(tone(air(n, d), {50: 0, 160: 0, 600: -12, 2500: -26}) * bump(n, 0.8, 0.4), d, 0.6, 120), 0, 0.9)
    return ends(within(warm(x), halls(), -11, tail=1.2), 0.02, 0.8)


@fx('shelf_dark', -19.0, 3, '"Closing time": the lights go out shelf by shelf, behind you')
def shelf_dark(d, k):
    """A switch as large as a hand, far back; then nearer"""
    x = np.zeros((2, secs(0.6)))
    add(x, tin(0.4, d, [140, 154, 131][k], 0.12, 2.2, 28, -2.5), 0, 2.0)
    add(x, struck(0.2, [540, 1290, 2650], [0.9, 0.6, 0.3], [0.05, 0.03, 0.015], 0.5, d, 0.3), 0, 1.0)
    return ends(within(x, halls(), -7, -6, tail=1.8), 0, 1.0)


@fx('unmade', -16.0, 1, 'the Unmaker of Maps: for eight seconds the letters are gone')
def unmade(d, k):
    """The world is rubbed thin: everything above and below a narrow line goes away, and something pale walks between the shelves"""
    sec = 8.0
    n = secs(sec)
    t = np.arange(n) / SR
    x = np.zeros((2, n))
    # An eraser the size of a street, to and fro, very slowly.
    v = np.abs(np.sin(np.pi * 0.62 * t)) ** 0.8 * line(n, [(0, 0), (0.4, 1), (6.9, 0.9), (7.5, 0), (sec, 0)])
    rubbed = tone(rub(sec, d, v, 260, 2600, 60, 0.7), {90: -4, 260: 2, 700: 0, 1800: -8, 5000: -24}) * 1.4
    p = np.sin(TAU * 0.155 * t)
    add(x, np.stack([rubbed * np.sqrt(0.5 - 0.42 * p), rubbed * np.sqrt(0.5 + 0.42 * p)]), 0, 1.0)
    # One thin tone that is always there, and that one only notices when it stops.
    for f, g, q in ((1244, 0.0028, -0.5), (1244 * 1.0032, 0.0028, 0.5), (2491, 0.0010, 0)):
        add(x, pan(np.sin(TAU * f * t) * line(n, [(0, 0), (0.8, 1), (7.0, 1), (7.02, 0), (sec, 0)]), q))
    # Letters fall off the wall.
    for i in range(17):
        add(x, pan(struck(0.1, *spread(d, 10, 1300, 6000, -2, 0.012, 0.005), 0.2, d) * 1.6, d.uniform(-0.9, 0.9)), 0.5 + 6.2 * i / 17 + d.uniform(0, 0.2), 0.35)
    for i, at in enumerate((2.1, 3.35, 4.65, 5.9)):
        add(x, pan(tone(air(secs(0.3), d), {60: 0, 170: 0, 600: -14}) * bump(secs(0.3), 0.06, 0.03, 2.0), [-0.8, -0.25, 0.3, 0.8][i]), at, 1.1)
    return ends(within(x, halls(), -13, tail=0.5), 0.05, 0.4)


# ---------------------------------------------------------------- Many

_talk = {}


def talkers(sec, count, far, busy, seed, whisper=0.0):
    """People who talk, from the same drawer as those of the beds."""
    from beds import people

    key = (sec, count, far, busy, seed)
    if key not in _talk:
        _talk[key] = people(sec, dice(seed), count, far, busy, 4.6)
    return _talk[key].copy()


@fx('crowd_far', -27.0, 2, 'Friday: they are coming; a long way off, along the whole Avenue')
def crowd_far(d, k):
    """Many voices that are still only one noise, and it is getting nearer"""
    sec = 4.2
    n = secs(sec)
    x = low(talkers(sec, 26, (18, 60), 0.85, f'far {k}'), 1300, 2) * line(n, [(0, 0), (1.6, 0.7), (2.8, 1), (sec, 0)])
    feet = np.zeros((2, n))
    for at in scatter(d, 22, sec - 0.2):
        add(feet, pan(thump(0.15, 120, 70, 0.05, 0.02, 0.9, d), d.uniform(-1, 1)), at, 0.10 * d.random() * np.sin(np.pi * at / sec))
    return ends(within(x + feet * 2, land(), -8, -5, tail=0.3), 0.2, 0.8)


@fx('crowd', -20.0, 2, 'Friday: hundreds of lanterns; a crowd that has come to help')
def crowd(d, k):
    """A wave of voices goes through them, from left to right"""
    sec = 3.6
    n = secs(sec)
    x = talkers(sec, 30, (4, 26), 0.95, f'near {k}')
    p = np.linspace(-0.6, 0.6, n)
    x = np.stack([x[0] * np.sqrt(0.5 - p / 2), x[1] * np.sqrt(0.5 + p / 2)]) * 1.41 * line(n, [(0, 0), (0.7, 1), (1.6, 0.85), (sec, 0)])
    breath = tone(air(n, d), {200: -18, 700: -2, 1500: 0, 3200: -5, 9000: -22}) * bump(n, 0.9, 0.35, 1.8)
    x += wide(breath, d, 0.8, 300) * 0.35 * np.abs(x).max()
    return ends(within(x, land(), -13, tail=0.3), 0.05, 0.6)


@fx('cheer', -19.0, 1, 'Friday, the dark: the believers of the third theory are right, for four seconds')
def cheer(d, k):
    """They cheer; it goes up; and then one after another they notice"""
    from kit import throat

    sec = 4.4
    n = secs(sec)
    x = np.zeros((2, n))
    rows = n // 32 + 2
    for i in range(34):
        her = d.random() < 0.5
        base = d.uniform(300, 430) if her else d.uniform(175, 260)
        at, stop = abs(d.normal(0.10, 0.10)), d.uniform(1.8, 3.9)
        t = np.arange(n) / SR
        f = base * (1 + 0.20 * np.exp(-((t - at - 0.35) / 0.5) ** 2) - 0.22 * np.clip((t - stop + 0.7) / 0.9, 0, 1))
        e = line(n, [(0, 0), (at, 0), (at + 0.12, 1), (max(at + 0.2, stop - 0.8), 0.8), (stop, 0), (sec + 0.1, 0)]) if stop > at + 0.5 else np.zeros(n)
        form = np.zeros((rows, 16))
        v = [(760, 1230, 2560), (560, 1700, 2480), (520, 920, 2480)][int(d.integers(3))]
        form[:, :5] = [*np.array(v) / (0.86 if her else 1), 3500, 4400]
        form[:, 5:10] = [110, 130, 190, 280, 360]
        form[:, 10:15] = [1, 0.8, 0.5, 0.3, 0.15]
        form[:, 15] = 0.25
        y = throat(n, f, e, form, 0.55, int(d.integers(1, 1 << 30)))
        r = np.exp(d.uniform(np.log(5), np.log(26)))
        add(x, pan(low(y / (np.sqrt((y ** 2).mean()) + 1e-9), 6500 / (1 + r / 14), 1), d.uniform(-1, 1)), 0, 1 / (1 + r))
    return ends(within(x, land(), -10, tail=0.4), 0, 0.4)


@fx('crowd_hush', -22.0, 1, 'a crowd that falls silent')
def crowd_hush(d, k):
    """It takes about as long as it takes to turn a head; the last one is a cough, and he is sorry"""
    from .office import cough

    sec = 3.4
    n = secs(sec)
    x = talkers(sec, 26, (4, 24), 0.98, 'hushed')
    # Every voice stops at its own time, the near ones last.
    x = x * line(n, [(0, 1), (0.25, 0.9), (0.7, 0.35), (1.15, 0.07), (1.5, 0.0), (sec, 0)])
    sh = tone(air(n, d), {700: -20, 2200: -4, 4200: 0, 7500: -5, 14000: -20}) * bump(n, 0.62, 0.16, 1.4)
    x += pan(sh, -0.4) * 0.13 * np.abs(x).max()
    y = np.zeros((2, n))
    add(y, pan(cough(d, 1).mean(0), 0.6), 2.15, 0.07 * np.abs(x).max() / 0.05 * 0.2)
    return ends(within(x + y, land(), -12, tail=0.4), 0, 0.2)
