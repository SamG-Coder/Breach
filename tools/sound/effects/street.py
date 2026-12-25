"""Between the two worlds: the tram, the weather, the visor."""
import numpy as np

from kit import (SR, add, air, back, band, bump, cabin, db, drive, ends, fall, high, land, line, longer, low, moving, note, office, pan, peak, pings, ring, salon, scatter, secs, studio, tape,
                 tone, warm, wide, within)
from matter import SHEET, crackle, glassy, rub, spread, struck, thump, whoosh, wooden

from . import fx
from .office import tin


@fx('tram_door', -22.0, 1, 'the tram: its doors')
def tram_door(d, k):
    """Compressed air, two folding leaves, rubber on rubber"""
    sec = 2.1
    n = secs(sec)
    x = np.zeros((2, n))
    hiss = tone(air(n, d), {200: -20, 900: -6, 3000: 0, 9000: -2, 16000: -10}) * line(n, [(0, 0), (0.01, 1), (0.25, 0.45), (0.62, 0.05), (sec, 0)])
    add(x, wide(hiss, d, 0.6), 0, 0.6)
    roll = tone(air(n, d), {70: 0, 190: 2, 600: -6, 2000: -16, 7000: -32}) * line(n, [(0, 0), (0.2, 0), (0.4, 1), (0.95, 0.8), (1.05, 0), (sec, 0)])
    add(x, pan(roll, 0.1), 0, 0.8)
    for at, g in ((0.22, 0.6), (1.04, 1.0), (1.09, 0.5)):
        add(x, tin(0.4, d, 105, 0.13, 4.0, 24, -3), at, 0.7 * g)
        add(x, thump(0.25, 130, 74, 0.12, 0.03, 0.6, d), at, 0.5 * g)
    add(x, wide(tone(air(secs(0.35), d), {300: -8, 1500: 0, 6000: -4, 14000: -14}) * fall(secs(0.35), 0.2, 0.004), d), 1.12, 0.35)
    return ends(within(x, cabin(), -13, tail=0.15), 0, 0.2)


@fx('tram_stop', -20.0, 1, 'the tram brakes; Friday, 17:58')
def tram_stop(d, k):
    """Steel on steel in a curve, and then the weight of everybody forward and back"""
    sec = 3.6
    n = secs(sec)
    t = np.arange(n) / SR
    v = np.clip(1 - t / 2.7, 0, 1) ** 0.7
    x = np.zeros((2, n))
    low_ = tone(air(n, d), {45: -8, 110: 0, 280: 1, 800: -9, 2500: -24}) * v ** 0.6 * (0.7 + 0.3 * np.sin(2 * np.pi * np.cumsum(7.5 * v) / SR) ** 2)
    add(x, wide(low_, d, 0.4, 150), 0, 0.8)
    e = line(n, [(0, 0), (0.5, 0.25), (1.6, 1), (2.45, 0.6), (2.65, 0), (sec, 0)])
    for f, g, p in ((1830, 1.0, -0.3), (2745, 0.5, 0.3), (3680, 0.35, 0.1), (5210, 0.2, -0.1)):
        f = f * (1 - 0.07 * t / 2.6) * (1 + 0.004 * low(air(n, d), 9) * 30)
        rough = 1 + 0.8 * low(air(n, d), 60) * 6
        add(x, pan(np.sin(2 * np.pi * np.cumsum(f) / SR) * e * rough, p), 0, 0.030 * g)
    motor = sum(np.sin(2 * np.pi * np.cumsum(40 + 260 * v * m) / SR) * a for m, a in ((1, 0.5), (2, 0.3), (3.02, 0.2)))
    add(x, low(motor, 1400) * v ** 0.5, 0, 0.16)
    add(x, thump(0.5, 70, 44, 0.3, 0.05, 0.6, d), 2.68, 0.9)
    add(x, wide(tone(air(secs(0.8), d), {300: -8, 1500: 0, 6000: -3, 14000: -12}) * fall(secs(0.8), 0.5, 0.01), d), 2.78, 0.30)
    return ends(within(x, cabin(), -14, tail=0.15), 0.08, 0.3)


@fx('thunder', -14.0, 2, 'Wednesday')
def thunder(d, k):
    """First the sky tears, then it carries furniture"""
    sec = [5.6, 6.4][k]
    n = secs(sec)
    t = np.arange(n) / SR
    out = np.zeros((2, n))
    near = [1.0, 0.25][k]
    # Lightning is a crooked line: every piece of it is heard at its own time.
    for c in range(2):
        x = np.zeros(n)
        for i in range(150):
            at = abs(d.normal(0, 0.09 if near == 1 else 0.5)) + 0.004 * i
            m = secs(0.28)
            boom = air(m, d) * fall(m, d.uniform(0.05, 0.3), 0.0015)
            dark = 5200 * near * np.exp(-at / 0.35) + 110 + 420 * d.random() ** 2
            add(x, low(boom, max(60, dark), 1), at, d.uniform(0.2, 1.0) * np.exp(-at / 1.1))
        roll = tone(air(n, d), {28: -3, 55: 0, 110: -3, 260: -12, 700: -26, 2500: -46})
        swell = np.interp(t, np.linspace(0, sec, 17), d.uniform(0.25, 1.0, 17)) * np.exp(-t / [1.7, 2.3][k]) * np.minimum(1, t / [0.12, 0.6][k])
        out[c] = x * 0.35 + roll * swell * 1.7
    m = (out[0] + out[1]) / 2
    out = 0.65 * out + 0.35 * low(m, 200)
    return ends(within(warm(out * 1.2), land(), -9, tail=0.6), 0.002, 1.6)


@fx('power_out', -15.0, 1, 'Wednesday: the power fails')
def power_out(d, k):
    """Everything that hums stops humming, from the ceiling down; one only hears now that it did"""
    sec = 3.2
    n = secs(sec)
    t = np.arange(n) / SR
    down = np.where(t < 0.12, 1, np.exp(-(t - 0.12) / 0.42))
    x = np.zeros((2, n))
    for f, g, p in ((100, 1.0, 0), (150, 0.4, -0.4), (228, 0.5, 0.4), (371, 0.25, -0.6), (902, 0.10, 0.6)):
        y = sum(np.sin(2 * np.pi * np.cumsum(f * m * down) / SR + m) / m ** 0.5 for m in (1, 2, 3, 5)) * down ** 0.8 * np.where(t < 1.6, 1, 0)
        add(x, pan(y, p), 0, 0.22 * g)
    fan = moving(air(n, d), 90 + 1500 * down, 0.7, 'low') * down
    add(x, wide(fan, d, 0.5), 0, 0.7)
    add(x, tin(0.5, d, 190, 0.16, 2.0, 30, -2), 0.10, 1.8)
    add(x, thump(0.6, 100, 45, 0.35, 0.05, 0.7, d), 0.10, 0.55)
    for i in range(9):
        f = d.uniform(3000, 6200)
        add(x, pan(struck(0.3, f * np.array([1, 1.5, 2.1]), [0.5, 0.3, 0.2], [0.05, 0.03, 0.02], 0.12, d), d.uniform(-0.8, 0.8)), 0.16 + 0.8 * d.random(), 0.10)
    return ends(within(x, office(), -12, tail=0.2), 0.01, 0.4)


@fx('noodle_door', -27.0, 1, 'the noodle bar: somebody comes in out of the rain')
def noodle_door(d, k):
    """A sliding door of thin wood, and three small tubes that have been told to tinkle"""
    x = np.zeros((2, secs(2.4)))
    n = secs(0.55)
    v = line(n, [(0, 0), (0.05, 0.6), (0.42, 0.9), (0.48, 0), (0.55, 0)])
    add(x, pan(tone(air(n, d), {120: -4, 330: 1, 900: 0, 2500: -10, 8000: -26}) * v * (0.6 + 0.5 * low(np.abs(air(n, d)), 28) * 3.5), 0.3), 0, 0.9)
    add(x, pan(wooden(0.3, d, [205, 330, 520, 860], 0.08, 1.6, -2), 0.3), 0.48, 1.0)
    for i, key in enumerate((88, 91, 95, 91, 88)):
        add(x, pan(struck(1.4, note(key) * np.array([1, 2.756, 5.4]), [0.6, 0.3, 0.12], [1.0, 0.35, 0.12], 0.25, d), 0.2), 0.12 + 0.16 * i + d.uniform(0, 0.05), 0.12 * (1 - 0.12 * i))
    return ends(within(x, studio(), -17, tail=0.15), 0.003, 0.4)


@fx('bowl', -26.0, 2, 'the noodle bar: a bowl is put down')
def bowl(d, k):
    """Stoneware on a counter, a spoon, and a small wave"""
    f = [720, 690][k]
    x = struck(0.6, f * np.array([1, 1.02, 2.31, 3.86, 5.6]), [0.8, 0.4, 0.45, 0.25, 0.12], [0.16, 0.15, 0.08, 0.05, 0.03], 0.7, d, 0.2)
    add(x, wooden(0.4, d, [132, 214, 345, 560], 0.11, 2.4, -2.5), 0, 0.9)
    add(x, struck(0.3, [2480, 4310, 6900], [0.4, 0.3, 0.2], [0.09, 0.06, 0.03], 0.12, d), 0.075, 0.4)
    b = scatter(d, lambda s: 60 * np.exp(-s / 0.1), 0.35)
    x += pings(len(x), b, d.uniform(420, 1300, len(b)), 0.05, 0.03, d)
    return ends(within(x, studio(), -17, tail=0.15), 0, 0.1)


# ---------------------------------------------------------------- In and out


@fx('visor_on', -23.0, 1, 'the flat: the visor is put on')
def visor_on(d, k):
    """Foam against a face, a buckle, and the outside gets smaller"""
    sec = 1.7
    n = secs(sec)
    t = np.arange(n) / SR
    x = np.zeros((2, n))
    add(x, wide(tone(air(secs(0.5), d), {120: -4, 400: 0, 1300: -4, 4000: -14}) * bump(secs(0.5), 0.2, 0.09, 1.3), d, 0.4), 0, 0.7)
    for at, f, g in ((0.44, 1500, 1.0), (0.49, 2300, 0.7)):
        add(x, struck(0.12, [f, f * 1.7, f * 2.6, 480], [0.9, 0.6, 0.3, 0.6], [0.02, 0.013, 0.008, 0.03], 0.3, d, 0.3), at, 1.2 * g)
    room_ = tone(air(n, d), {60: 0, 250: 0, 1500: -8, 6000: -16}) * line(n, [(0, 0.6), (0.4, 0.6), (0.62, 0.1), (sec, 0.0)]) * 0.10
    add(x, wide(room_, d))
    f = 55 * (1 + 0.5 * np.clip((t - 0.6) / 0.7, 0, 1))
    add(x, (np.sin(2 * np.pi * np.cumsum(f) / SR) + 0.4 * np.sin(4 * np.pi * np.cumsum(f) / SR)) * line(n, [(0, 0), (0.55, 0), (1.1, 1), (sec, 0)]), 0, 0.13)
    add(x, pan(glassy(0.8, d, note(81), 0.7, 0.5, 0.4), 0.2), 0.86, 0.10)
    return ends(within(x, studio(), -20, tail=0.1), 0.01, 0.3)


@fx('dive', -13.5, 1, 'the dive into BREACH; out of the crack into the meadow')
def dive(d, k):
    """The floor goes, one's own heart, a tunnel of air that opens and opens; at the end somebody takes the walls away"""
    sec = 5.4
    n = secs(sec)
    t = np.arange(n) / SR
    x = np.zeros((2, n))
    # The floor: down for ever, because it begins again before one notices.
    e = line(n, [(0, 0), (0.12, 1), (3.0, 0.8), (3.9, 0), (sec, 0)])
    for i in range(6):
        q = (i + t / 1.1) % 6
        f = 880 * 2 ** (-q * 0.95)
        add(x, pan(np.sin(2 * np.pi * np.cumsum(f) / SR + i) * np.sin(np.pi * q / 6) ** 2 * e, 0.6 * np.sin(i * 2.1)), 0, 0.16)
    for i in range(5):
        for off, g in ((0, 1.0), (0.24, 0.65)):
            add(x, thump(0.35, 74, 46, 0.18, 0.03), 0.10 + 0.78 * i + off, 0.85 * g * (1 - 0.1 * i))
    wind = moving(air(n, d), line(n, [(0, 160), (1.2, 480), (2.9, 2600), (3.75, 7200), (3.9, 900), (sec, 420)], 'exp'), 0.8, 'band')
    add(x, wide(wind * line(n, [(0, 0), (0.6, 0.25), (3.0, 1), (3.78, 1.25), (3.86, 0.35), (sec, 0)]), d, 0.8, 200), 0, 1.6)
    # Splinters of the other sky go past, left and right.
    for i in range(16):
        at = 0.7 + 2.9 * (i / 16) ** 0.8 + d.uniform(0, 0.1)
        m = secs(0.28)
        s = np.arange(m) / SR
        f = d.uniform(1800, 5200) * (1.12 - 0.24 / (1 + np.exp(-(s - 0.14) / 0.018)))
        side = d.choice([-1, 1]) * d.uniform(0.5, 1)
        add(x, pan((np.sin(2 * np.pi * np.cumsum(f) / SR) + 0.5 * np.sin(2 * np.pi * np.cumsum(f * 1.507) / SR)) * bump(m, 0.14, 0.035), side), at, 0.09)
    # The walls are gone: a wide open fifth, and birds would be next.
    for key, g, p in ((50, 0.5, 0), (57, 0.42, -0.4), (62, 0.36, 0.4), (69, 0.26, -0.5), (74 - 12 + 14, 0.14, 0.5), (81, 0.10, 0.1)):
        f = note(key)
        add(x, pan((np.sin(2 * np.pi * f * t) + 0.5 * np.sin(2 * np.pi * f * 1.0013 * t) + 0.25 * np.sin(4 * np.pi * f * t)) * line(n, [(0, 0), (3.7, 0), (3.95, 1), (4.4, 0.7), (sec, 0)]), p), 0, 0.22 * g)
    add(x, thump(1.0, 85, 36, 0.7, 0.06, 0.8, d), 3.82, 1.1)
    return ends(within(warm(x * 1.2), land(), -15, tail=0.2), 0.01, 0.8)


@fx('logoff', -18.0, 1, 'log off: the ceiling of the flat')
def logoff(d, k):
    """The other sky goes out like an old screen; a breath; a buckle; the room"""
    sec = 3.3
    n = secs(sec)
    t = np.arange(n) / SR
    x = np.zeros((2, n))
    for key, g, p in ((50, 0.5, 0), (57, 0.42, -0.4), (62, 0.3, 0.4), (69, 0.2, -0.5)):
        f = note(key) * 2 ** (-1.2 * np.clip(t / 0.9, 0, 1) ** 2)
        add(x, pan(np.sin(2 * np.pi * np.cumsum(f) / SR) * line(n, [(0, 1), (0.5, 0.8), (0.95, 0), (sec, 0)]), p), 0, 0.3 * g)
    gone = back(whoosh(1.0, d, [(0, 300), (0.4, 2600), (1.0, 500)], 0.8, 0.5, 0.45, 1.5))
    add(x, wide(gone, d, 0.8), 0, 0.9)
    f = 5200 * np.exp(-t / 0.35)
    add(x, np.sin(2 * np.pi * np.cumsum(np.maximum(f, 30)) / SR) * line(n, [(0, 0), (0.7, 0.4), (0.95, 1), (1.0, 0), (sec, 0)]), 0, 0.05)
    # In, held, out.
    m = secs(1.25)
    br = tone(air(m, d), {150: -20, 500: -4, 1100: 0, 2300: -2, 4200: -9, 9000: -22})
    add(x, pan(br * (bump(m, 0.28, 0.13, 0.8) * 0.55 + bump(m, 0.85, 0.13, 1.8) * 0.9), 0.0), 1.0, 0.42)
    for at, fr, g in ((2.28, 2300, 0.7), (2.33, 1500, 1.0)):
        add(x, struck(0.12, [fr, fr * 1.7, fr * 2.6, 480], [0.9, 0.6, 0.3, 0.6], [0.02, 0.013, 0.008, 0.03], 0.3, d, 0.3), at, 0.32 * g)
    add(x, wide(tone(air(n, d), {60: 0, 250: -2, 1500: -10, 6000: -18}), d) * line(n, [(0, 0), (1.0, 0), (1.3, 1), (sec - 0.6, 1), (sec, 0)]), 0, 0.045)
    return ends(within(x, studio(), -18, tail=0.1), 0.01, 0.3)


@fx('served', -13.5, 1, 'a burning wick on the left palm: SERVED')
def served(d, k):
    """His hook comes down gently; a wick takes fire where there is no wick; it is written into the skin"""
    sec = 4.0
    n = secs(sec)
    t = np.arange(n) / SR
    x = np.zeros((2, n))
    add(x, pan(struck(1.6, note(45) * np.array([1, 2.76, 5.4, 8.9]), [0.6, 0.45, 0.3, 0.15], [1.4, 0.7, 0.35, 0.15], 0.8, d), -0.2), 0, 0.9)
    add(x, thump(0.8, 82, 41, 0.5, 0.05, 0.7, d), 0, 1.0)
    # A match, and the hiss of it.
    m = secs(sec - 0.35)
    s = np.arange(m) / SR
    scratch = tone(air(m, d), {300: -18, 1200: -3, 4000: 0, 10000: -4, 16000: -14}) * (line(m, [(0, 0), (0.02, 1), (0.16, 0.35), (0.30, 0.8), (0.9, 0.22), (2.6, 0.05), (sec - 0.35, 0)]))
    add(x, wide(scratch * (1 + 0.5 * low(air(m, d), 40) * 6), d, 0.5), 0.35, 0.62)
    b = scatter(d, lambda q: 95 * np.exp(-q / 0.8), sec - 0.4)
    add(x, wide(pings(m, b, d.uniform(1800, 7800, len(b)), 0.16 * d.exponential(1, len(b)), 0.006, d), d, 0.8), 0.35)
    flame = moving(air(m, d), 190 + 120 * low(air(m, d), 5) * 12, 0.8, 'low') * line(m, [(0, 0), (0.25, 1), (0.6, 0.7), (2.8, 0.2), (sec - 0.35, 0)]) * (1 + 0.6 * low(air(m, d), 11) * 7)
    add(x, wide(flame, d, 0.5, 120), 0.35, 1.3)
    # Two notes that do not belong together yet: A, and the C sharp that waits.
    for key, g, p in ((57, 0.30, -0.3), (61, 0.22, 0.3), (69, 0.16, 0.1), (73, 0.12, -0.1)):
        f = note(key)
        add(x, pan((np.sin(2 * np.pi * f * t) + 0.4 * np.sin(4 * np.pi * f * t + 1) + 0.5 * np.sin(2 * np.pi * f * 1.0021 * t)) * line(n, [(0, 0), (0.6, 0), (1.3, 1), (2.6, 0.7), (sec, 0)]), p), 0, 0.42 * g)
    return ends(within(warm(x * 1.2), salon(), -13, tail=0.3), 0, 0.9)
