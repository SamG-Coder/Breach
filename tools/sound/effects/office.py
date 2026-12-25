"""The day: small things on desks, and the last one out."""
import numpy as np

from kit import (SR, add, air, back, band, bump, cabin, db, drive, ends, fall, high, line, longer, low, mix, moving, note, office, pan, peak, pings, ring, scatter, secs, stairs, studio, tape,
                 tone, warm, wide, within)
from matter import FREE, SHEET, bell, bounces, coin, crackle, flap, glassy, pulse, rub, spread, struck, thump, whoosh, wooden

from . import fx
from .answers import TABLE


def tin(sec, d, f, t60, ms=1.0, count=26, tilt=-2.5):
    """Sheet metal: many modes, none of them proud."""
    g, a, t = spread(d, count, f, f * 14, tilt, t60, t60 * 0.2)
    return struck(sec, g, a * 3, t, ms, d, 0.3)


# ---------------------------------------------------------------- The meeting


@fx('tap_board', -20.0, 3, 'the meeting: Gwen\'s pointer hits the board on the last word')
def tap_board(d, k):
    """Tock: a wooden stick on a hollow board, exactly on the second"""
    x = wooden(0.3, d, [430, 655, 905, 1320, 1980], 0.085, 0.55, 0.5)
    add(x, wooden(0.3, d, [128, 190, 265], 0.10, 2.0, -2), 0, 0.16)
    add(x, struck(0.05, [2350, 3900], [0.6, 0.3], [0.014, 0.008], 0.2, d), 0, 0.8)
    return ends(within(x, office(), -14, tail=0.25), 0, 0.08)


@fx('tick', -33.0, 4, 'the clock on the wall of the meeting room, once a second')
def tick(d, k):
    """Tick, and on the next take tock"""
    f = [2150, 1690, 2170, 1700][k]
    x = struck(0.12, [f, f * 1.83, f * 2.9, 410], [1, 0.5, 0.3, 0.35], [0.013, 0.008, 0.005, 0.03], 0.16, d, 0.2)
    add(x, struck(0.05, [f * 0.8, f * 2.2], [0.5, 0.3], [0.008, 0.005], 0.1, d), 0.017, 0.5)
    return ends(within(x, office(), -13, tail=0.12), 0, 0.04)


@fx('glint_soft', -34.0, 2, 'the meeting: the tip of the pointer glints, 0.27 s before it lands')
def glint_soft(d, k):
    """The glint of a blade, as quiet as an idea"""
    n = secs(0.5)
    x = ring(n, [6300, 7950, 9480, 11900], [0.7, 1, 0.6, 0.35], [0.28, 0.36, 0.25, 0.16]) * line(n, [(0, 0), (0.012, 1), (0.5, 1)])
    return ends(within(wide(x, d, 0.4, 2000), studio(), -18, tail=0.1), 0, 0.12)


def mouth(d, sec, f, loud, breath):
    """A throat without a word in it. `f`: pitch; `loud`: a curve."""
    from kit import throat

    n = secs(sec)
    rows = n // 32 + 2
    form = np.zeros((rows, 16))
    form[:, :5] = [620, 1180, 2500, 3400, 4300]
    form[:, 5:10] = [130, 150, 220, 300, 400]
    form[:, 10:15] = [1, 0.7, 0.35, 0.2, 0.12]
    form[:, 15] = breath
    return throat(n, f, loud, form, 0.5, int(d.integers(1, 1 << 30)))


@fx('cough', -26.0, 3, 'the meeting: a nod at the wrong time; an audience')
def cough(d, k):
    """Somebody coughs behind a hand"""
    x = np.zeros(secs(0.75))
    at = [(0, 1.0), (0.24, 0.7)] if k != 1 else [(0, 0.9)]
    for t, g in at:
        n = secs(0.22)
        e = line(n, [(0, 0), (0.008, 1), (0.05, 0.55), (0.16, 0.1), (0.22, 0)])
        burst = tone(air(n, d), {150: -12, 420: 0, 900: -1, 1700: -6, 3200: -10, 8000: -22}) * e * 1.6
        voiced = mouth(d, 0.22, line(n, [(0, 190 - 25 * k), (0.22, 120)]), e * line(n, [(0, 0), (0.03, 0.2), (0.07, 1), (0.22, 0.3)]), 0.8)
        add(x, burst + 0.5 * voiced / (np.abs(voiced).max() + 1e-9), t, g)
    return ends(within(low(x, 3800), office(), -11, tail=0.25), 0, 0.08)


@fx('sugar', -29.0, 4, 'the meeting: Tam puts one more cube on the tower')
def sugar(d, k):
    """Sugar on sugar"""
    x = struck(0.1, *spread(d, 20, 1500, 9000, -1.5, 0.010, 0.004), 0.25, d, 0.4) * 1.5
    add(x, crackle(0.05, d, 700, 0.05, 2500, 9000), 0.004)
    add(x, struck(0.1, [540 + 35 * k, 1240], [0.8, 0.4], [0.02, 0.012], 0.7, d), 0, 0.8)
    return ends(within(x, office(), -17, tail=0.12), 0, 0.03)


@fx('sugar_fall', -22.0, 1, 'the meeting: the tower falls when one misses')
def sugar_fall(d, k):
    """Eleven cubes come to the table by the short way"""
    x = np.zeros((2, secs(1.2)))
    for i in range(11):
        t = 0.02 + 0.32 * (i / 11) ** 0.7 + d.uniform(0, 0.03)
        for at, g in bounces(d.uniform(0.06, 0.12), 0.6, 3, t, 1.0, 0.45):
            y = struck(0.08, *spread(d, 14, 900, 7000, -2, 0.012, 0.004), 0.35, d, 0.4) + 0.5 * struck(0.08, [d.uniform(380, 720)], [1.0], [0.03], 1.0)
            add(x, pan(y, d.uniform(-0.6, 0.6)), at, g * d.uniform(0.6, 1.1))
    return ends(within(x, office(), -15, tail=0.15), 0, 0.08)


@fx('biscuit', -25.0, 1, 'the meeting: five in a row, and Tam rolls a biscuit across the table')
def biscuit(d, k):
    """A biscuit rolls over a table, wobbles, and lies down"""
    sec = 1.75
    n = secs(sec)
    t = np.arange(n) / SR
    v = line(n, [(0, 0.9), (0.7, 0.6), (1.0, 0.35), (1.05, 0)])
    roll = tone(air(n, d), {120: -4, 300: 0, 900: -4, 2500: -10, 8000: -26}) * v
    # It is not quite round: eleven teeth a turn.
    roll *= 0.45 + 0.55 * np.abs(np.sin(np.pi * np.cumsum(11 * v * 2.6) / SR)) ** 3
    x = roll * 0.8
    gap, at, g = 0.115, 1.02, 1.0
    while gap > 0.016:
        add(x, wooden(0.08, d, [430, 760, 1250], 0.035, 0.9, -2), at, 0.30 * g)
        at += gap
        gap *= 0.80
        g *= 0.88
    out = np.stack([x * np.sqrt(np.clip(0.95 - t / 1.3, 0.12, 1)), x * np.sqrt(np.clip(0.05 + t / 1.3, 0, 0.88))])
    return ends(within(out, office(), -17, tail=0.15), 0.01, 0.08)


@fx('forehead', -17.0, 1, 'the meeting: four misses in a row, and one falls asleep on the beat')
def forehead(d, k):
    """A forehead meets a table; the cups notice"""
    x = thump(0.5, 150, 82, 0.2, 0.02, 0.7, d) * 0.9
    add(x, wooden(0.5, d, TABLE[0], 0.2, 5.0, -2), 0, 1.6)
    out = pan(longer(x, 0.9), 0)
    for at, p, f in ((0.012, -0.6, 2900), (0.045, 0.5, 3350), (0.07, -0.2, 2500)):
        add(out, pan(struck(0.4, f * np.array([1, 1.9, 2.8]), [0.6, 0.3, 0.2], [0.12, 0.07, 0.04], 0.2, d), p), at, 0.25)
    return ends(within(out, office(), -14, tail=0.25), 0, 0.12)


# ---------------------------------------------------------------- On and around the desk


@fx('mug', -25.0, 3, 'a mug is put down; the coffee cools by a step')
def mug(d, k):
    """Stoneware on wood, and what is in it moves"""
    f = [1180, 1240, 1130][k]
    x = struck(0.4, f * np.array([1, 1.62, 2.41, 3.3]), [0.8, 0.55, 0.3, 0.2], [0.09, 0.06, 0.04, 0.025], 0.5, d, 0.2)
    add(x, wooden(0.3, d, TABLE[0], 0.12, 2.0, -2), 0, 0.9)
    add(x, struck(0.2, f * np.array([1, 1.62]), [0.4, 0.3], [0.05, 0.03], 0.4, d), 0.05, 0.45)
    return ends(within(x, office(), -17, tail=0.15), 0, 0.06)


@fx('chair', -26.0, 3, 'somebody sits down at a desk or gets up')
def chair(d, k):
    """An office chair: five small wheels, a sigh of gas, a spring that has been here longer than anybody"""
    sec = 0.95
    n = secs(sec)
    t = np.arange(n) / SR
    v = bump(n, 0.2, 0.09, 1.4)
    x = tone(air(n, d), {90: 0, 240: 2, 700: -6, 2500: -16, 9000: -34}) * v * (0.7 + 0.5 * np.sin(2 * np.pi * 34 * t) ** 2) * 1.2
    add(x, thump(0.3, 120, 66, 0.16, 0.03, 0.8, d), 0.33, 0.8)
    add(x, high(tone(air(secs(0.35), d), SHEET), 1800) * bump(secs(0.35), 0.1, 0.05, 1.8), 0.36, 0.35)
    # The creak: a joint that sticks and slips, slower and slower.
    f = [310, 365, 280][k]
    at, gap, m = 0.42, 0.0085, []
    while at < 0.80:
        m.append(at)
        gap *= 1.035
        at += gap * d.uniform(0.9, 1.1)
    c = pings(n, m, d.normal(f * 3.1, 40, len(m)), 0.22, 0.020) + pings(n, m, d.normal(f * 5.3, 60, len(m)), 0.12, 0.012) + pings(n, m, d.normal(f * 1.3, 15, len(m)), 0.16, 0.03)
    x += c * bump(n, 0.6, 0.10)
    return ends(within(x, office(), -16, tail=0.2), 0.004, 0.08)


@fx('cabinet', -21.0, 2, 'the filing cabinet by day: the folder is not in it')
def cabinet(d, k):
    """A steel drawer on tired rails, open to the stop"""
    sec = 1.25
    n = secs(sec)
    v = line(n, [(0, 0), (0.05, 0.5), (0.5, 1), (0.62, 0.7), (0.66, 0), (sec, 0)])
    x = tone(air(n, d), {90: -6, 200: 0, 520: 2, 1300: -3, 4000: -12, 12000: -28}) * v * (0.55 + 0.6 * low(np.abs(air(n, d)), 22) * 3.4)
    at = np.arange(0.04, 0.62, 0.031) + d.normal(0, 0.004, 19)[:len(np.arange(0.04, 0.62, 0.031))]
    x += pings(n, at, d.uniform(700, 3800, len(at)), 0.12, 0.02, d)
    add(x, tin(0.6, d, 130, 0.22, 2.0), 0.655, 1.7)
    add(x, tin(0.4, d, 210, 0.16, 1.2), 0.70, 0.7)
    add(x, struck(0.1, [820, 1900, 3300], [1, 0.6, 0.3], [0.03, 0.02, 0.01], 0.4, d), 0.012, 0.8)
    return ends(within(x, office(), -14, tail=0.25), 0, 0.1)


@fx('folder', -24.0, 1, 'Friday: the yellow folder is pulled out from under the leg of the desk')
def folder(d, k):
    """Cardboard slides out from under wood, and the desk breathes out"""
    n = secs(0.95)
    v = line(n, [(0, 0), (0.12, 0.35), (0.2, 0.2), (0.42, 0.95), (0.47, 0), (0.95, 0)])
    x = tone(rub(0.95, d, v, 300, 4200, 60, 0.9), {120: -4, 400: 3, 1200: 0, 4000: -8, 10000: -24}) * 1.8
    add(x, wooden(0.35, d, [92, 141, 220, 318], 0.14, 4.0, -2.5), 0.50, 1.1)
    add(x, wooden(0.25, d, [92, 141, 220, 318], 0.10, 4.0, -2.5), 0.62, 0.4)
    return ends(within(x, office(), -16, tail=0.2), 0.004, 0.08)


@fx('desk_falls', -12.5, 1, 'Friday, 17:58: the desk falls over')
def desk_falls(d, k):
    """A leg slides, everything on the desk makes up its mind, and then the desk"""
    sec = 2.9
    out = np.zeros((2, secs(sec)))
    n = secs(0.6)
    t = np.arange(n) / SR
    creak = pings(n, np.cumsum(np.geomspace(0.03, 0.006, 40)), d.normal(880, 60, 40), 0.3, 0.03) + pings(n, np.cumsum(np.geomspace(0.03, 0.006, 40)), d.normal(420, 30, 40), 0.35, 0.04)
    add(out, pan(creak * line(n, [(0, 0.3), (0.55, 1), (0.6, 0)]), -0.2), 0, 0.9)
    slide = tone(air(secs(0.5), d), {150: -6, 500: 0, 1800: -2, 5000: -9, 12000: -24}) * line(secs(0.5), [(0, 0), (0.42, 1), (0.5, 0)])
    add(out, pan(slide, 0.2), 0.12, 0.7)
    # Pens, a mug, a stapler, a tray.
    for i in range(16):
        at = 0.30 + 0.34 * d.random()
        for b, g in bounces(d.uniform(0.07, 0.15), 0.62, 4, at, 1.0, 0.5):
            f = d.uniform(700, 4200)
            add(out, pan(struck(0.12, [f, f * 1.7, f * 2.9], [0.6, 0.4, 0.2], [0.035, 0.02, 0.012], 0.4, d, 0.4), d.uniform(-0.8, 0.8)), b, 0.32 * g)
    add(out, thump(0.9, 118, 46, 0.45, 0.04, 1.0, d), 0.60, 1.5)
    add(out, wide(wooden(0.9, d, [71, 104, 156, 229, 331, 470, 690], 0.34, 5.0, -1.5, 0.3, 40), d, 0.4, 200), 0.60, 2.6)
    add(out, wide(wooden(0.6, d, [84, 128, 190, 275, 410], 0.22, 4.0, -1.8, 0.3, 30), d, 0.4, 200), 0.71, 1.3)
    add(out, pan(tin(0.8, d, 260, 0.3, 1.0, 40), 0.4), 0.63, 0.9)
    # And the mug, last, for a long time.
    at, gap, g = 0.98, 0.15, 0.5
    while gap > 0.02:
        add(out, pan(struck(0.2, 1210 * np.array([1, 1.62, 2.41]), [0.8, 0.5, 0.3], [0.07, 0.05, 0.03], 0.4, d), 0.55), at, g)
        at += gap
        gap *= 0.86
        g *= 0.9
    # Paper, which has all the time in the world.
    for i in range(6):
        add(out, pan(flap(0.3, d, d.uniform(0.8, 1.5), 0.4), d.uniform(-0.9, 0.9)), 1.1 + 0.2 * i + d.uniform(0, 0.12), 0.22)
    out = warm(out * 1.3)
    return ends(within(out, office(), -13, tail=0.25), 0.004, 0.3)


@fx('printer', -27.0, 1, 'Bartleby prints a page')
def printer(d, k):
    """An old laser printer clears its throat, thinks, and brings up a sheet"""
    sec = 4.4
    n = secs(sec)
    t = np.arange(n) / SR
    spin = 92 + 96 / (1 + np.exp(-(t - 0.65) / 0.13)) - 60 / (1 + np.exp(-(t - 3.7) / 0.12))
    e = line(n, [(0, 0), (0.25, 0.5), (0.9, 1), (3.6, 1), (4.2, 0.1), (sec, 0)])
    hum = sum(np.sin(2 * np.pi * np.cumsum(spin * m) / SR + m) * a for m, a in ((1, 0.35), (2, 0.5), (3, 0.28), (5, 0.18), (8, 0.12), (13, 0.07)))
    x = hum * e * 0.16
    x += tone(air(n, d), {150: -16, 500: -8, 1400: 0, 3500: -4, 9000: -16}) * e * 0.20
    for at, f, g in ((0.10, 300, 1.0), (0.42, 420, 0.5), (1.18, 260, 0.9), (1.26, 520, 0.5), (3.52, 340, 0.8)):
        add(x, tin(0.25, d, f, 0.05, 1.6, 18), at, 0.55 * g)
    # The rollers take the sheet: seven steps.
    for i in range(7):
        add(x, tin(0.12, d, 480, 0.03, 0.8, 14), 1.36 + 0.088 * i, 0.28)
        add(x, rub(0.08, d, bump(secs(0.08), 0.035, 0.018), 900, 6000), 1.36 + 0.088 * i, 0.45)
    m = secs(1.25)
    add(x, rub(1.25, d, line(m, [(0, 0.2), (0.3, 0.55), (1.1, 0.5), (1.25, 0)]), 1100, 7000, 45, 0.7), 2.05, 0.45)
    add(x, flap(0.3, d, 1.3, 0.5), 3.32, 0.9)
    return ends(within(wide(peak(x, 740, 4, 1.5), d, 0.3, 500), office(), -13, tail=0.2), 0.01, 0.2)


@fx('printer_no', -22.0, 1, 'Bartleby: WOULD PREFER NOT TO')
def printer_no(d, k):
    """It starts, it stops, it says so in two tones"""
    sec = 1.55
    n = secs(sec)
    t = np.arange(n) / SR
    e = line(n, [(0, 0), (0.12, 0.7), (0.42, 0.9), (0.5, 0), (sec, 0)])
    spin = 90 + 80 * np.clip(t / 0.4, 0, 1) - 90 * np.clip((t - 0.4) / 0.12, 0, 1)
    x = sum(np.sin(2 * np.pi * np.cumsum(spin * m) / SR + m) * a for m, a in ((1, 0.35), (2, 0.5), (3, 0.28), (5, 0.18), (8, 0.1))) * e * 0.3
    add(x, tin(0.3, d, 240, 0.07, 1.8, 20), 0.47, 0.9)
    # Politely, and there is nothing to discuss.
    for at, f, long in ((0.68, 784, 0.16), (0.90, 587.3, 0.42)):
        m = secs(long)
        s = np.arange(m) / SR
        y = (np.sin(2 * np.pi * f * s) + 0.35 * np.sin(6 * np.pi * f * s) + 0.12 * np.sin(10 * np.pi * f * s)) * np.minimum(1, np.minimum(s / 0.006, (long - s) / 0.03))
        add(x, band(y, 420, 5200, 1), at, 0.30)
    return ends(within(x, office(), -14, tail=0.25), 0.004, 0.08)


@fx('shutter', -19.0, 1, 'the badge photo')
def shutter(d, k):
    """The visitor's camera: a charge, a mirror, a curtain, and the light"""
    x = np.zeros((2, secs(1.35)))
    for at, f, g in ((0, 620, 1.0), (0.034, 900, 0.8), (0.098, 540, 0.85), (0.118, 1200, 0.4)):
        add(x, tin(0.12, d, f, 0.022, 0.4, 24, -1.5), at, 1.3 * g)
        add(x, struck(0.1, [f * 0.42, f * 0.7], [0.6, 0.4], [0.03, 0.02], 1.0, d), at, 0.7 * g)
    n = secs(1.1)
    t = np.arange(n) / SR
    add(x, wide(high(air(n, d), 2500) * fall(n, 0.07, 0.0006), d), 0.036, 0.6)
    # The lamp loads again, higher and higher, until only dogs know.
    f = 2600 + 9500 * (1 - np.exp(-t / 0.55))
    add(x, pan(np.sin(2 * np.pi * np.cumsum(f) / SR) * line(n, [(0, 0), (0.15, 1), (0.7, 0.6), (1.1, 0)]), 0.3), 0.18, 0.028)
    return ends(within(x, stairs(), -21, tail=0.6), 0, 0.3)


@fx('lift', -22.0, 1, 'the lift: fourteenth floor')
def lift(d, k):
    """A soft double ding, and two steel doors that have never been in a hurry"""
    sec = 3.4
    x = np.zeros((2, secs(sec)))
    for at, key, g in ((0.0, 85, 1.0), (0.32, 81, 0.9)):
        add(x, pan(glassy(1.6, d, note(key), 1.1, 0.6, 0.35), -0.1), at, 0.34 * g)
    n = secs(2.3)
    v = line(n, [(0, 0), (0.15, 0.6), (1.2, 1), (1.6, 0.5), (1.66, 0), (2.3, 0)])
    slide = tone(air(n, d), {60: 0, 180: 2, 480: -4, 1400: -12, 5000: -26}) * v
    for side in (-1, 1):
        p = np.linspace(0.05, 0.8, n) * side
        y = np.roll(slide, int(d.integers(0, 400)))
        add(x, np.stack([y * np.sqrt(0.5 - p / 2), y * np.sqrt(0.5 + p / 2)]), 0.62, 0.62)
    add(x, tin(0.5, d, 88, 0.16, 5.0, 20), 0.60, 0.55)
    add(x, tin(0.5, d, 74, 0.2, 6.0, 20), 2.26, 0.75)
    return ends(within(x, stairs(), -19, tail=0.7), 0, 0.35)


# ---------------------------------------------------------------- Phones


@fx('phone_buzz', -28.0, 2, 'a phone moves by itself on a desk')
def phone_buzz(d, k):
    """Two short purrs, and the desk hums along"""
    x = np.zeros(secs(0.95))
    for at in (0.0, 0.30):
        n = secs(0.2)
        t = np.arange(n) / SR
        e = line(n, [(0, 0), (0.03, 1), (0.16, 1), (0.2, 0)])
        f = 158 * (1 + 0.02 * np.sin(2 * np.pi * 11 * t))
        ph = 2 * np.pi * np.cumsum(f) / SR
        y = np.sin(ph) + 0.6 * np.sin(2 * ph + 1) + 0.45 * np.sin(3 * ph) + 0.35 * np.sign(np.sin(ph + 0.4)) * (0.6 + 0.4 * d.random())
        add(x, y * e, at, 0.25)
    x = drive(len(x), [148, 212, 318, 466, 840, 1310], [0.1, 0.09, 0.1, 0.07, 0.05, 0.03], [0.08, 0.07, 0.05, 0.04, 0.03, 0.02], x) * 0.05 + x * 0.5
    return ends(within(low(x, 3200), office(), -17, tail=0.12), 0.002, 0.05)


@fx('message', -27.0, 2, 'a message has come')
def message(d, k):
    """Two drops of glass"""
    x = np.zeros((2, secs(0.95)))
    a, b = ((84, 89), (89, 93))[k]
    add(x, pan(glassy(0.8, d, note(a), 0.35, 0.3, 0.5), -0.15), 0, 0.5)
    add(x, pan(glassy(0.8, d, note(b), 0.55, 0.3, 0.5), 0.15), 0.085, 0.6)
    return ends(within(x, studio(), -18, tail=0.15), 0, 0.2)


@fx('sent', -30.0, 2, 'a message is sent; POST IT')
def sent(d, k):
    """It leaves, upwards"""
    x = whoosh(0.3, d, [(0, 700), (0.2, 3600), (0.3, 5200)], 1.3, 0, 0.55, 1.8) * 0.6
    add(x, glassy(0.35, d, note(93), 0.2, 0.3, 0.4), 0.13, 0.12)
    return ends(within(wide(x, d, 0.5), studio(), -20, tail=0.1), 0.002, 0.06)


@fx('phone_ring', -26.0, 1, 'Osman rings everybody')
def phone_ring(d, k):
    """A desk telephone two rows away"""
    x = np.zeros(secs(1.9))
    for at in (0.0, 0.42):
        n = secs(0.36)
        t = np.arange(n) / SR
        w = np.where(np.sin(2 * np.pi * 19 * t) > 0, 1.0, 0.0)
        w = low(w, 160)
        y = (np.sin(2 * np.pi * 988 * t) + 0.3 * np.sin(6 * np.pi * 988 * t)) * w + (np.sin(2 * np.pi * 1245 * t) + 0.3 * np.sin(6 * np.pi * 1245 * t)) * (1 - w)
        add(x, y * line(n, [(0, 0), (0.01, 1), (0.33, 0.9), (0.36, 0)]), at, 0.3)
    x = band(x, 600, 3600, 1)
    return ends(within(x, office(), -4, -8, tail=0.3), 0.001, 0.15)


# ---------------------------------------------------------------- Kitchen, flat


@fx('kettle', -25.0, 1, 'the kitchen; the flat')
def kettle(d, k):
    """Water remembers how to boil, louder and louder, and then: click"""
    sec = 5.2
    n = secs(sec)
    t = np.arange(n) / SR
    e = line(n, [(0, 0), (0.3, 0.12), (3.2, 0.8), (4.05, 1.0), (4.2, 0.8), (4.6, 0.2), (sec, 0)])
    hiss = moving(air(n, d), line(n, [(0, 500), (3.4, 1700), (4.1, 1100), (sec, 420)], 'exp'), 0.9, 'band') * e * 0.8
    b = scatter(d, lambda s: 10 + 190 * np.clip(s / 4, 0, 1) ** 2 * (1 if s < 4.15 else np.exp(-(s - 4.15) / 0.2)), sec)
    f = d.uniform(190, 720, len(b))
    bubbles = pings(n, b, f, 0.2 * d.exponential(1, len(b)) * np.interp(b, [0, 4], [0.1, 1.0]), 0.03, d)
    rumble = tone(air(n, d), {60: 0, 140: 3, 320: -3, 900: -18, 3000: -40}) * e ** 2 * 0.7
    x = hiss + bubbles + rumble
    add(x, tin(0.15, d, 700, 0.02, 0.4, 20), 4.12, 2.0)
    add(x, struck(0.1, [420, 1650, 3300], [1, 0.8, 0.4], [0.03, 0.015, 0.008], 0.5, d), 4.12, 1.6)
    return ends(within(wide(x, d, 0.4, 600), studio(), -16, tail=0.1), 0.02, 0.4)


@fx('purr', -30.0, 1, 'Memo')
def purr(d, k):
    """A cat has decided to forgive"""
    sec = 3.6
    n = secs(sec)
    t = np.arange(n) / SR
    breath = (t % 1.8) / 1.8
    inward = breath < 0.46
    rate = np.where(inward, 25.5, 23.2)
    ph = np.cumsum(rate) / SR
    e = np.where(inward, np.sin(np.pi * np.clip(breath / 0.46, 0, 1)) ** 0.5 * 0.75, np.sin(np.pi * np.clip((breath - 0.48) / 0.5, 0, 1)) ** 0.5)
    x = np.zeros(n)
    at = np.flatnonzero(np.diff(np.floor(ph)) > 0) / SR
    p = np.zeros(n)
    p[(at * SR).astype(int)] = d.uniform(0.7, 1.1, len(at))
    x = drive(n, [62, 118, 190, 290, 440, 700, 1150], [1, 0.8, 0.45, 0.3, 0.16, 0.08, 0.05], [0.05, 0.035, 0.03, 0.022, 0.016, 0.01, 0.008], p)
    x = x * e + tone(air(n, d), {200: -10, 700: 0, 2000: -6, 6000: -20}) * e * 0.02
    return ends(within(x, studio(), -20, tail=0.1), 0.05, 0.1)


# ---------------------------------------------------------------- The last one out


@fx('lights_row', -22.0, 4, 'the last one out: a row of lights goes off; the Wednesday the power fails')
def lights_row(d, k):
    """A relay far away in the wall, and eight tubes stop humming"""
    sec = 1.5
    n = secs(sec)
    t = np.arange(n) / SR
    x = np.zeros((2, n))
    add(x, tin(0.3, d, [290, 322, 270, 345][k], 0.09, 1.0, 30, -1.5), 0, 2.2)
    add(x, struck(0.2, [92, 187, 331, 610], [0.6, 0.8, 0.8, 0.6], [0.12, 0.08, 0.06, 0.04], 1.2, d), 0, 0.6)
    hum = sum(np.sin(2 * np.pi * 100 * m * t + m * 1.7) * a for m, a in ((1, 1), (2, 0.7), (3, 0.5), (5, 0.35), (7, 0.25), (11, 0.12), (17, 0.06)))
    add(x, pan(hum * np.where(t < 0.02, 1, np.exp(-(t - 0.02) / 0.05)), 0.2), 0, 0.10)
    for i in range(8):
        at = 0.02 + 0.30 * d.random() ** 1.5
        f = d.uniform(3300, 6400)
        add(x, pan(struck(0.3, f * np.array([1, 1.47, 2.09]), [0.6, 0.4, 0.2], [0.05, 0.035, 0.02], 0.12, d), -0.8 + 0.22 * i), at, 0.42 * d.uniform(0.5, 1.2))
    return ends(within(x, office(), -9, tail=0.3), 0, 0.2)


@fx('keys', -27.0, 3, 'Halvard: the keys to every door in the house')
def keys(d, k):
    """A large ring of keys, two steps long"""
    sec = 1.05
    x = np.zeros((2, secs(sec)))
    own = [(d.uniform(2600, 5200), d.uniform(0.5, 1.0)) for _ in range(9)]
    for step in (0.0, 0.52 + 0.02 * k):
        for i in range(13):
            f, a = own[int(d.integers(9))]
            at = step + abs(d.normal(0, 0.055)) + 0.01 * i * d.random()
            y = struck(0.3, f * np.array([1, 1.71, 2.63, 3.9]) * d.uniform(0.995, 1.005), [0.5 * a, 0.5, 0.35, 0.2], [0.09, 0.06, 0.035, 0.02], 0.09, d, 0.3)
            add(x, pan(y, d.uniform(-0.35, 0.35)), at, 0.4 * d.uniform(0.2, 1.0))
    return ends(within(x, stairs(), -18, tail=0.6), 0, 0.3)


@fx('switch', -26.0, 2, 'one lamp is switched on or off: his, always the last; and on Saturday, on the roof')
def switch(d, k):
    """An old switch on a cord: click, and its spring"""
    x = struck(0.2, [390, 1240, 2330, 3900], [0.8, 0.9, 0.6, 0.35], [0.03, 0.02, 0.014, 0.008], 0.25, d, 0.3)
    add(x, struck(0.15, [560, 1520, 2900], [0.8, 0.7, 0.4], [0.025, 0.016, 0.01], 0.3, d, 0.3), 0.038, 0.7 if k else 1.0)
    add(x, struck(0.2, [3300, 5150], [0.12, 0.08], [0.10, 0.07], 0.1), 0.04, 0.8)
    return ends(within(x, studio(), -17, tail=0.15), 0, 0.05)


@fx('trolley', -26.0, 1, 'Tam brings the snack trolley')
def trolley(d, k):
    """Four wheels, one of them with an opinion, and a great many small bags"""
    sec = 2.7
    n = secs(sec)
    t = np.arange(n) / SR
    v = line(n, [(0, 0), (0.35, 1), (2.0, 0.9), (2.35, 0), (sec, 0)])
    x = tone(air(n, d), {80: 0, 210: 1, 600: -7, 2000: -18, 8000: -36}) * v * 0.9
    turn = np.cumsum(v * 2.3) / SR
    cry = (np.sin(2 * np.pi * np.cumsum(1620 + 210 * np.sin(2 * np.pi * turn)) / SR) * np.clip(np.sin(2 * np.pi * turn + 0.4) - 0.35, 0, 1) * v)
    x += cry * 0.10
    m = scatter(d, lambda s: 26 * np.interp(s, [0, 0.35, 2.0, 2.4], [0.2, 1, 1, 0]), sec)
    x += pings(n, m, d.uniform(1800, 6200, len(m)), 0.10 * d.exponential(1, len(m)), 0.05, d)
    x += crackle(sec, d, lambda s: 170 * np.interp(s, [0, 0.35, 2.0, 2.4], [0.2, 1, 1, 0]), 0.045, 2200, 9000)
    add(x, tin(0.4, d, 300, 0.09, 1.0, 22), 2.33, 0.6)
    out = np.stack([x * np.sqrt(np.linspace(0.8, 0.35, n)), x * np.sqrt(np.linspace(0.2, 0.65, n))])
    return ends(within(out, office(), -13, tail=0.2), 0.02, 0.15)


@fx('step_carpet', -36.0, 6, 'a step in the office')
def step_carpet(d, k):
    """A shoe on grey carpet, over a floor that is hollow"""
    n = secs(0.3)
    x = tone(air(n, d), {80: -4, 200: 0, 600: -7, 1800: -13, 5000: -20, 11000: -34}) * bump(n, 0.018, 0.009, 3.0)
    x += 0.35 * tone(air(n, d), {120: -10, 400: 0, 1500: -6, 5000: -14, 12000: -30}) * bump(n, 0.10 + 0.01 * (k % 3), 0.016, 2.0)
    x += struck(0.3, [96 + 4 * (k % 3), 164, 243], [0.5, 0.35, 0.2], [0.07, 0.05, 0.035], 4.0, d, 0.3) * 0.5
    return ends(within(x, office(), -18, tail=0.1), 0.001, 0.05)
