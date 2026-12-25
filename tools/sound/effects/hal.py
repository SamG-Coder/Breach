"""The Last Lamplighter. Five metres of somebody who only wants to get his work done."""
import numpy as np

from kit import SR, TAU, add, air, back, band, bump, db, drive, ends, fall, halls, high, land, line, low, moving, note, pan, peak, pings, ring, salon, scatter, secs, studio, tape, tone, warm, wide, within
from matter import FREE, SHEET, crackle, glassy, pulse, rub, spread, struck, thump, whoosh, wooden

from . import fx
from .answers import LADDER


def boot(d, big=1.0, sec=0.9):
    """A heel, a sole and what lies between it and the stone."""
    x = np.zeros(secs(sec))
    add(x, thump(0.7, 96 / big, 39 / big ** 0.5, 0.24 * big, 0.03, 0.9, d), 0, 0.95)
    add(x, struck(0.4, np.array([138, 221, 352, 560, 905]) / big ** 0.3, [1, 1.0, 1.0, 0.8, 0.5], [0.13, 0.10, 0.08, 0.05, 0.03], 1.7, d, 0.5), 0, 2.4)
    grit = high(crackle(0.4, d, lambda s: 1300 * np.exp(-s / 0.05) + 500 * np.exp(-((s - 0.16) / 0.04) ** 2), 0.10, 900, 6500, 0.0015, 0.008, 1.4), 500)
    add(x, grit, 0.002, 1.0)
    # The sole comes down after the heel.
    add(x, thump(0.4, 80 / big, 47 / big ** 0.5, 0.14 * big, 0.03, 0.8, d), 0.115 * big ** 0.5, 0.6)
    return x


@fx('hal_step', -17.0, 4, 'he walks: heavy, even, and never in a hurry')
def hal_step(d, k):
    """A boot as long as a child on old stone; leather; the ladder on his back"""
    out = np.zeros((2, secs(1.25)))
    add(out, boot(d, 1.5, 1.2), 0, 1.0)
    # Leather, and one buckle.
    m = np.cumsum(np.geomspace(0.012, 0.024, 12)) + 0.20
    creak = pings(secs(1.2), m, d.normal(640 - 40 * k, 30, 12), 0.16, 0.02) + pings(secs(1.2), m, d.normal(1330, 60, 12), 0.07, 0.012)
    add(out, pan(creak, 0.25))
    add(out, pan(struck(0.4, np.array([2140, 3890, 5630]) * [1, 1.03, 0.98, 1.015][k], [0.5, 0.35, 0.2], [0.12, 0.07, 0.04], 0.2, d), -0.3), 0.045, 0.13)
    return ends(within(warm(out * 1.7, 1.0, 0.3), land(), -15, tail=0.35), 0, 0.25)


#: The pole: four metres of oak with an iron shoe and an iron hook.
OAK = np.array([61, 168, 329, 543, 811, 1132])


def pole_(d, sec, hard=1.0, ring_=1.0):
    x = np.zeros(secs(sec))
    add(x, struck(sec, OAK, [0.7, 1.0, 0.8, 0.5, 0.3, 0.2], [0.30, 0.22, 0.15, 0.10, 0.07, 0.05], 1.4 / hard, d, 0.2), 0, 1.2)
    iron = 587.33 * np.array([1, 2.756, 5.404, 8.933])
    add(x, struck(sec, np.concatenate([iron, iron * 1.004]), [0.5, 0.6, 0.35, 0.18, 0.2, 0.25, 0.15, 0.07], np.tile([0.9, 0.5, 0.25, 0.12], 2) * ring_, 0.22 / hard, d), 0, 0.55 * ring_ ** 0.3)
    add(x, struck(0.12, *spread(d, 22, 1400, 9000, -2, 0.02, 0.006), 0.12, d), 0, 1.4)
    return x


@fx('pole', -18.0, 3, 'he puts the pole down; the end of a sentence')
def pole(d, k):
    """Oak with an iron shoe on stone, and the hook sings along"""
    x = pole_(d, 1.4)
    add(x, pole_(d, 0.5, 0.7, 0.4), 0.13 + 0.01 * k, 0.20)
    return ends(within(wide(x, d, 0.3, 500), land(), -16, tail=0.4), 0, 0.3)


@fx('pole_swing', -18.0, 3, 'the pole goes round')
def pole_swing(d, k):
    """Four metres of oak cut the air, low, with a lamp's flame behind"""
    sec = [0.85, 0.75, 0.95][k]
    x = whoosh(sec, d, [(0, 90), (sec * 0.55, 430), (sec, 130)], 1.3, 0.8, 0.56, 1.8) * 1.4
    n = len(x)
    # A round stick hums when it is fast.
    f = line(n, [(0, 40), (sec * 0.55, 118), (sec, 52)])
    x += moving(air(n, d), f * 2, 9, 'band') * bump(n, sec * 0.55, sec * 0.15) * 1.6
    hook = moving(air(n, d), line(n, [(0, 700), (sec * 0.55, 2700), (sec, 900)], 'exp'), 3.0, 'band') * bump(n, sec * 0.58, sec * 0.12) * 0.55
    p = np.linspace(-0.8, 0.8, n) * [1, -1, 1][k]
    y = x + hook
    out = np.stack([y * np.sqrt(0.5 - p / 2), y * np.sqrt(0.5 + p / 2)])
    return ends(within(out, land(), -19, tail=0.2), 0.01, 0.1)


@fx('pole_hit', -11.5, 2, 'the pole comes down where one has just been')
def pole_hit(d, k):
    """Oak and iron on a causeway a hundred years old; slabs jump"""
    sec = 2.3
    out = np.zeros((2, secs(sec)))
    n = secs(sec)
    t = np.arange(n) / SR
    add(out, warm(np.sin(TAU * np.cumsum(30 + 78 * np.exp(-t / 0.04)) / SR) * fall(n, 0.85, 0.002) * 2.8, 1.0, 0.35), 0, 0.75)
    add(out, wide(pole_(d, 1.6, 1.4, 0.8), d, 0.3, 500), 0, 1.0)
    add(out, wide(tone(air(secs(0.35), d), {90: 0, 500: 0, 2200: -3, 7000: -10, 15000: -24}) * fall(secs(0.35), 0.16, 0.0008), d, 0.4, 250), 0, 1.7)
    add(out, wide(wooden(0.7, d, [78, 121, 176, 263, 395, 610, 930], 0.2, 1.6, 0.8, 0.3, 40), d, 0.4, 150), 0, 2.6)
    s = scatter(d, lambda q: 60 * np.exp(-((q - 0.22) / 0.28) ** 2), 1.3) + 0.03
    for side in (-0.7, 0.6):
        add(out, pan(pings(n, s + d.uniform(0, 0.03, len(s)), np.exp(d.uniform(np.log(330), np.log(3200), len(s))), 0.13 * d.exponential(1, len(s)), 0.028, d), side))
    return ends(within(warm(out * 1.4), land(), -14, tail=0.4), 0, 0.6)


@fx('pole_hook', -16.0, 1, 'the hook is caught between two stones: the handle is open')
def pole_hook(d, k):
    """Iron jams in stone, strains, and a glint runs up the wood"""
    sec = 1.6
    x = np.zeros((2, secs(sec)))
    add(x, pole_(d, 0.8, 1.3, 0.5), 0, 0.9)
    m = np.cumsum(np.geomspace(0.026, 0.008, 26))
    add(x, pan(pings(secs(sec), m, d.normal(910, 50, 26), 0.3, 0.03) + pings(secs(sec), m, d.normal(1840, 90, 26), 0.2, 0.02) + pings(secs(sec), m, d.normal(233, 12, 26), 0.35, 0.05), 0.2), 0.09, 0.8)
    n = secs(1.0)
    f = line(n, [(0, 5200), (0.5, 8600), (1.0, 9400)])
    y = sum(np.sin(TAU * np.cumsum(f * r) / SR) * a for r, a in ((1, 0.6), (1.013, 0.5), (1.507, 0.35)))
    add(x, np.stack([y * np.linspace(1, 0.2, n), y * np.linspace(0.2, 1, n)]) * line(n, [(0, 0), (0.3, 1), (0.55, 0.8), (1.0, 0)]), 0.42, 0.10)
    return ends(within(x, land(), -17, tail=0.3), 0, 0.3)


@fx('hal_break', -15.0, 1, 'his weapon chips; a splinter is yours')
def hal_break(d, k):
    """Oak gives up a hand's breadth"""
    x = np.zeros((2, secs(1.3)))
    for at, g in ((0, 1.0), (0.012, 0.6), (0.03, 0.5)):
        add(x, struck(0.3, *spread(d, 34, 420, 9000, -1.6, 0.05, 0.008), 0.12, d) * 4, at, g)
    add(x, pole_(d, 1.0, 1.0, 0.7), 0, 0.7)
    for i, (at, g) in enumerate(((0.33, 0.6), (0.47, 0.35), (0.545, 0.2), (0.59, 0.12))):
        add(x, pan(wooden(0.15, d, [910, 1530, 2480], 0.04, 0.5, -1), 0.4 + 0.1 * i), at, g)
    return ends(within(warm(x), land(), -17, tail=0.3), 0, 0.2)


# ---------------------------------------------------------------- Lamps


def flame_up(d, sec, gas=1.0, glass=1.0):
    x = np.zeros(secs(sec))
    # Gas first, for a moment; then it takes.
    add(x, tone(air(secs(0.16), d), {400: -14, 2500: 0, 8000: -2, 15000: -10}) * bump(secs(0.16), 0.10, 0.035), 0, 0.22 * gas)
    n = secs(sec - 0.12)
    wuff = moving(air(n, d), line(n, [(0, 170), (0.05, 900), (0.22, 340), (sec, 240)], 'exp'), 0.8, 'low') * fall(n, 0.42, 0.012)
    add(x, wuff, 0.12, 2.4 * gas)
    burn = moving(air(n, d), 260 + 90 * low(air(n, d), 6) * 12, 0.7, 'low') * line(n, [(0, 0), (0.1, 1), (sec - 0.6, 0.35), (sec - 0.12, 0)]) * (1 + 0.5 * low(air(n, d), 12) * 7)
    add(x, burn, 0.12, 0.8 * gas)
    # The glass gets warm.
    add(x, struck(0.4, [2890, 4760, 7120], [0.5, 0.35, 0.2], [0.10, 0.06, 0.03], 0.12, d), 0.20, 0.35 * glass)
    add(x, struck(0.3, [3410, 5520], [0.4, 0.2], [0.07, 0.04], 0.12, d), 0.37, 0.18 * glass)
    return x


@fx('lamp_on', -19.0, 4, 'a lamp of the Avenue is lit. Five in a row at the rates 1, 1.122, 1.26, 1.414, 1.587 climb the ladder')
def lamp_on(d, k):
    """Gas, a soft whoomp, warm glass, and in it, very quietly, an F"""
    sec = 1.9
    x = np.zeros((2, secs(sec)))
    add(x, wide(flame_up(d, 1.5), d, 0.4, 300))
    for key, g, p in ((77, 0.17, 0.15), (65, 0.20, -0.15), (72, 0.05, 0.4)):
        add(x, pan(glassy(1.7, d, note(key), 1.6, 0.8, 0.5) * np.minimum(1, np.arange(secs(1.7)) / secs(0.03)), p), 0.14, g)
    return ends(within(x, land(), -17, tail=0.35), 0, 0.4)


@fx('lamp_off', -20.0, 4, 'a lamp goes out')
def lamp_off(d, k):
    """A breath, a hiss, and glass that ticks as it cools; the note sinks by half a step and is gone"""
    sec = 1.6
    n = secs(sec)
    t = np.arange(n) / SR
    x = np.zeros((2, n))
    add(x, wide(tone(air(secs(0.35), d), {120: 0, 400: 0, 1400: -6, 5000: -16}) * bump(secs(0.35), 0.05, 0.02, 3.0), d, 0.5, 200), 0, 1.1)
    sizzle = high(air(n, d), 3000) * line(n, [(0, 0), (0.06, 0), (0.09, 1), (0.35, 0.3), (0.8, 0)]) * (1 + low(air(n, d), 60) * 5)
    add(x, pan(low(sizzle, 9000), 0.1), 0, 0.085)
    f = note(77) * 2 ** (-(1 / 12) * np.clip(t / 0.35, 0, 1))
    add(x, (np.sin(TAU * np.cumsum(f) / SR) + 0.8 * np.sin(TAU * np.cumsum(f / 2) / SR)) * fall(n, 0.55, 0.01), 0, 0.09)
    for i in range(4):
        q = d.uniform(3300, 6300)
        add(x, pan(struck(0.2, [q, q * 1.61], [0.5, 0.3], [0.04, 0.025], 0.1, d), d.uniform(-0.4, 0.4)), 0.25 + 0.27 * i + d.uniform(0, 0.12), 0.20 * 0.75 ** i)
    return ends(within(x, land(), -17, tail=0.3), 0, 0.2)


@fx('lamp_break', -14.5, 2, 'a lamp of the Avenue is broken')
def lamp_break(d, k):
    """Glass, iron, and the gas that is left"""
    sec = 2.2
    n = secs(sec)
    x = np.zeros((2, n))
    s = scatter(d, lambda q: 420 * np.exp(-q / 0.05) + 46 * np.exp(-((q - 0.42) / 0.16) ** 2) + 12 * np.exp(-q / 0.8), 1.7)
    for c in range(3):
        q = s[c::3]
        add(x, pan(pings(n, q, np.exp(d.uniform(np.log(1900), np.log(11000), len(q))), 0.22 * d.exponential(1, len(q)), np.interp(q, [0, 1.7], [0.05, 0.10]), d), (-0.6, 0.1, 0.7)[c]))
    add(x, tone(air(secs(0.12), d), {300: -8, 2000: 0, 9000: 0, 16000: -8}) * fall(secs(0.12), 0.06, 0.0006), 0, 1.4)
    add(x, pan(struck(1.6, 311 * FREE[:6], [0.5, 0.6, 0.4, 0.25, 0.15, 0.1], [0.9, 0.5, 0.3, 0.15, 0.1, 0.06], 0.5, d), -0.1), 0.004, 0.55)
    add(x, wide(low(air(secs(0.6), d), 420) * fall(secs(0.6), 0.4, 0.02), d, 0.4, 200), 0.04, 1.6)
    return ends(within(warm(x), land(), -17, tail=0.3), 0, 0.3)


@fx('lamps_out', -12.5, 1, 'Friday, the dark: he puts out all the rest himself')
def lamps_out(d, k):
    """From one end of the Avenue to the other, faster than one can turn one's head; then nothing, and two blue flames"""
    sec = 4.6
    n = secs(sec)
    x = np.zeros((2, n))
    for i in range(18):
        at = 1.15 * (i / 17) ** 0.72
        y = tone(air(secs(0.4), d), {80: 0, 300: 1, 1200: -5, 5000: -14}) * bump(secs(0.4), 0.04, 0.014, 3.0)
        add(y, struck(0.2, [d.uniform(2800, 5200)], [0.3], [0.05], 0.1), 0.03)
        add(x, pan(y, -0.95 + 1.9 * i / 17), at, 1.5 + 0.16 * i)
    t = np.arange(n) / SR
    dark = np.sin(TAU * np.cumsum(30 + 60 * np.exp(-np.maximum(0, t - 1.2) / 0.25)) / SR) * line(n, [(0, 0), (1.18, 0), (1.22, 1), (1.7, 0.6), (3.2, 0.12), (sec, 0)])
    add(x, warm(dark * 2.6, 1.0, 0.4), 0, 0.75)
    # Cold flames: the same wick, two octaves of nothing between it and the ground.
    m = secs(sec - 2.0)
    s = np.arange(m) / SR
    cold = high(air(m, d), 2500) * line(m, [(0, 0), (0.12, 1), (0.5, 0.35), (sec - 2.0, 0)]) * (1 + 0.6 * low(air(m, d), 16) * 6)
    add(x, wide(cold, d, 0.7), 2.0, 0.12)
    for f, g, p in ((note(86), 0.05, -0.3), (note(85), 0.045, 0.3), (note(37), 0.4, 0)):
        add(x, pan(np.sin(TAU * f * s + 1) * line(m, [(0, 0), (0.1, 1), (1.2, 0.5), (sec - 2.0, 0)]), p), 2.0, g)
    return ends(within(x, land(), -13, tail=0.4), 0, 0.9)


@fx('wick', -24.0, 3, 'the palm tingles; a flame is carried, and a draught takes hold of it')
def wick(d, k):
    """A small flame ducks and stands up again"""
    n = secs(0.85)
    e = line(n, [(0, 0.2), (0.12, 1), (0.28, 0.15), (0.5, 0.8), (0.85, 0)])
    x = moving(air(n, d), 240 + 520 * e, 0.8, 'low') * e * 1.6 + high(air(n, d), 3500) * e ** 2 * 0.06
    b = scatter(d, 45, 0.7)
    x += pings(n, b, d.uniform(1700, 6000, len(b)), 0.05 * d.exponential(1, len(b)), 0.005, d)
    return ends(within(wide(x, d, 0.5, 250), land(), -20, tail=0.15), 0.01, 0.08)


# ---------------------------------------------------------------- The held breath


def heart(d, at, x, gain=1.0):
    for off, f0, f1, g in ((0, 78, 44, 1.0), (0.21, 96, 58, 0.62)):
        y = 0.8 * thump(0.32, f0, f1, 0.13, 0.03) + 1.1 * band(warm(thump(0.32, f0 * 2.1, f1 * 2, 0.09, 0.02) * 2.5), 90, 700)
        add(x, y, at + off, gain * g)


@fx('held_breath', -20.0, 1, 'a blow that can kill outright: 1.2 s in which everything else falls by 18 dB. The page takes care of that')
def held_breath(d, k):
    """The edge of his weapon, and a heart. In the last 0.3 s the edge closes like the ring"""
    sec = 1.2
    n = secs(sec)
    t = np.arange(n) / SR
    x = np.zeros((2, n))
    shut = np.clip((t - 0.9) / 0.3, 0, 1)
    for f, g, p in ((5274, 1.0, -0.2), (5290, 0.8, 0.25), (7902, 0.45, 0.4), (7925, 0.35, -0.4), (10548, 0.2, 0.0)):
        y = np.sin(TAU * np.cumsum(f * (1 + 0.12 * shut ** 2)) / SR + p)
        add(x, pan(y * line(n, [(0, 0), (0.08, 0.45), (0.9, 0.7), (1.17, 1.25), (1.2, 0)]), p), 0, 0.040 * g)
    scrape = moving(air(n, d), line(n, [(0, 6200), (0.9, 7400), (1.2, 10500)]), 5, 'band') * line(n, [(0, 0), (0.1, 0.4), (0.9, 0.6), (1.18, 1), (1.2, 0)])
    add(x, wide(scrape, d, 0.4), 0, 0.10)
    heart(d, 0.10, x, 0.9)
    heart(d, 0.78, x, 1.1)
    return ends(x, 0.01, 0.006)


@fx('heart', -21.0, 1, 'one heartbeat: health runs low; the last seventy seconds')
def heart_(d, k):
    """Twice, deep, inside one's own coat"""
    x = np.zeros((2, secs(0.6)))
    heart(d, 0, x)
    return ends(x, 0, 0.08)


@fx('cart', -24.0, 1, 'Monday: a carter with a lantern goes through the middle of the fight')
def cart(d, k):
    """Two iron tyres on stone, an axle that wants fat, a lantern on a hook; from left to right"""
    sec = 7.2
    n = secs(sec)
    t = np.arange(n) / SR
    near = np.exp(-0.5 * ((t - 3.4) / 1.7) ** 2)
    x = tone(air(n, d), {70: 0, 190: 2, 600: -4, 1800: -13, 6000: -28}) * (0.5 + 0.6 * low(np.abs(air(n, d)), 9) * 3.6)
    joints = np.arange(0.2, sec, 0.47) + d.normal(0, 0.03, len(np.arange(0.2, sec, 0.47)))
    for at in joints:
        for off, g in ((0, 1.0), (0.11, 0.7)):
            add(x, wooden(0.3, d, [118, 187, 296, 470], 0.09, 2.2, -2), at + off, 0.9 * g * d.uniform(0.6, 1.1))
    turn = t / 1.28
    x += np.sin(TAU * np.cumsum(690 + 160 * np.sin(TAU * turn)) / SR) * np.clip(np.sin(TAU * turn) - 0.45, 0, 1) * 0.35
    for at in np.arange(0.4, sec, 0.64):
        f = 2350 * d.uniform(0.99, 1.01)
        add(x, struck(0.4, [f, f * 1.58, f * 2.4], [0.4, 0.25, 0.15], [0.12, 0.07, 0.04], 0.2, d), at + d.uniform(0, 0.08), 0.35)
    # A horse, or something that has agreed to be one.
    for i, at in enumerate(np.arange(0.1, sec, 0.335)):
        add(x, wooden(0.12, d, [410, 690, 1080], 0.035, 1.0, -2), at + [0, 0.05][i % 2], 0.35)
    x = moving(x, 500 + 6500 * near, 0.7, 'low') * near
    p = np.linspace(-0.95, 0.95, n)
    return ends(within(np.stack([x * np.sqrt(0.5 - p / 2), x * np.sqrt(0.5 + p / 2)]), land(), -14, tail=0.3), 0.4, 0.8)


# ---------------------------------------------------------------- What he hums


def humming(d, text, bpm=78, up=-24):
    """An old man hums with his mouth shut while his hands are busy. He knows every note but one."""
    from kit import throat
    from score import read

    notes, beats = read(text.replace('H', 'r'), 3)
    sec = beats * 60 / bpm + 1.2
    n = secs(sec)
    t = np.arange(n) / SR
    f, e = np.zeros(n), np.zeros(n)
    was = None
    for at, long, keys, _, _ in notes:
        a, b = 0.45 + at * 60 / bpm + d.normal(0, 0.012), 0.45 + (at + long - (0.55 if long >= 3 else 0)) * 60 / bpm
        hz = float(note(keys[0] + up)) * 2 ** (d.normal(-4, 6) / 1200)
        i, j = secs(a), min(n, secs(b))
        slide = secs(0.085)
        f[i:j] = hz
        if was:
            f[i:i + slide] = was + (hz - was) * (0.5 - 0.5 * np.cos(np.pi * np.arange(slide) / slide))
        q = np.arange(j - i) / SR
        length = (j - i) / SR
        e[i:j] = (0.30 + 0.70 * np.minimum(1, q / 0.09) ** 0.7) * (1 - 0.35 * q / length) * np.minimum(1, (length - q) / 0.05) ** 0.5 * (0.9 if long < 1 else 1)
        was = hz
    last = np.flatnonzero(f)
    f = np.interp(np.arange(n), last, f[last])
    # Age: a little shake that comes when a note has to be held.
    held = low(np.abs(np.gradient(f)) < 1e-4, 2.0)
    f = f * (1 + 0.0065 * held * np.sin(TAU * np.cumsum(5.1 + 0.4 * np.sin(TAU * 0.3 * t)) / SR)) * (1 + 0.0009 * low(air(n, d), 6, 1) * 40)
    e = low(e, 14, 1)
    form = np.zeros((n // 32 + 2, 16))
    form[:, :5] = [255, 1020, 2150, 3100, 4000]
    form[:, 5:10] = [75, 210, 300, 400, 500]
    form[:, 10:15] = [1, 0.10, 0.045, 0.02, 0.01]
    form[:, 15] = 0.30
    x = throat(n, f, e, form, 0.72, 5)
    # He breathes through his nose between the lines, and where the last note should be there is only that.
    ends_ = [0.45 + (at + long - (0.55 if long >= 3 else 0)) * 60 / bpm for at, long, *_ in notes]
    begins = [0.45 + at * 60 / bpm for at, *_ in notes][1:] + [sec]
    for a, b in zip(ends_, begins):
        if b - a > 0.35:
            m = secs(0.7)
            add(x, tone(air(m, d), {150: -16, 600: -3, 1300: 0, 2600: -4, 5000: -12, 11000: -28}) * bump(m, 0.22, 0.09, 2.0) * np.abs(x).max() * 0.35, a + 0.05)
    return x


@fx('hal_hum', -24.0, 1, 'Wednesday: he hums while he lights them; the first half of the tune')
def hal_hum(d, k):
    """An old man hums a waltz with his mouth shut, eighteen seconds"""
    from pieces.waltz import A1

    return ends(within(humming(d, A1), land(), -17, tail=0.3), 0.05, 0.4)


@fx('hal_hum2', -24.0, 1, 'the second half; it climbs five steps and stops, and he breathes out and walks on')
def hal_hum2(d, k):
    """The same, and the last note is missing"""
    from pieces.waltz import A2

    return ends(within(humming(d, A2), land(), -17, tail=0.3), 0.05, 0.4)
