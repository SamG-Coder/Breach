"""The hero's own voice is a pencil, the critic's is red, and one enemy is an eraser."""
import numpy as np

from kit import SR, add, air, band, bump, ends, fall, high, line, low, office, pan, peak, scatter, secs, studio, tone, wide, within
from matter import SHEET, crackle, pulse, rub, spread, struck, wooden

from . import fx


def stroke(d, sec, speed, soft=0.0, table=1.0):
    """Lead on paper on wood. `speed` is a curve: how fast the point moves; it is never quite even."""
    n = len(speed)
    v = np.clip(speed, 0, 1.3)
    x = rub(sec, d, v, 1900 - 700 * soft, 8800 - 3500 * soft, 260, 0.8)
    x = peak(peak(x, 2900, 5, 2.0), 5200, 3, 2.0)
    # The table hums along, a little.
    under = tone(air(n, d), {120: -14, 240: 0, 420: -1, 800: -10, 2000: -24}) * v ** 1.2
    # The point lands and leaves.
    on = np.flatnonzero((v[1:] > 0.06) & (v[:-1] <= 0.06)) / SR
    for t in on:
        add(x, struck(0.05, [1180, 2900, 5100, 420], [0.8, 0.6, 0.3, 0.5], [0.014, 0.008, 0.005, 0.025], 0.25, d, 0.3), t, 0.45)
    return x + under * 0.45 * table


def writing(d, sec, rate, least=0.0):
    """How a hand moves that writes `rate` strokes a second."""
    n = secs(sec)
    t = np.arange(n) / SR
    r = rate * np.interp(t, np.linspace(0, sec, 12), d.uniform(0.7, 1.35, 12))
    v = np.abs(np.sin(np.pi * np.cumsum(r) / SR)) ** 0.6
    lift = np.interp(t, np.linspace(0, sec, 26), (d.random(26) > 0.18).astype(float))
    return np.maximum(least, v * np.clip(lift * 1.5, 0, 1)) * np.interp(t, np.linspace(0, sec, 10), d.uniform(0.6, 1.1, 10))


@fx('pencil_note', -28.0, 5, 'a note in the margin: two to five words, a circle, an arrow')
def pencil_note(d, k):
    """A few quick words in pencil"""
    sec = [0.55, 0.42, 0.72, 0.36, 0.62][k]
    x = stroke(d, sec, writing(d, sec, 10.5) * bump(secs(sec), sec * 0.45, sec * 0.42))
    if k in (1, 3):
        # A circle: one long line that comes back to where it began.
        n = secs(0.34)
        t = np.arange(n) / SR
        x = np.concatenate([x, stroke(d, 0.34, np.sin(np.pi * t / 0.34) ** 0.5 * (0.7 + 0.2 * np.sin(2 * np.pi * 5.8 * t)))])
    return ends(within(x, studio(), -20, tail=0.1), 0.002, 0.04)


@fx('pencil_strike', -22.0, 3, 'red pencil: a note in the margin was wrong, or a blow is named after one has died')
def pencil_strike(d, k):
    """Two hard strokes through the words"""
    x = np.zeros(secs(0.52))
    for at, sec, g in ((0, 0.16, 1.0), (0.215 + 0.02 * k, 0.19, 1.1)):
        n = secs(sec)
        t = np.arange(n) / n
        add(x, stroke(d, sec, 1.25 * np.sin(np.pi * t ** 0.7) ** 0.5, 0.25, 2.2), at, g)
    return ends(within(x, studio(), -19, tail=0.12), 0.001, 0.05)


@fx('pen_stroke', -20.0, 1, 'the notice that comes back: one long stroke through one\'s own red stamp')
def pen_stroke(d, k):
    """A pen, slowly, from one end to the other, and a full stop"""
    n = secs(1.25)
    t = np.arange(n) / SR
    v = line(n, [(0, 0), (0.05, 0.55), (0.6, 0.62), (0.98, 0.85), (1.05, 0), (1.25, 0)]) * (1 + 0.10 * np.sin(2 * np.pi * 7.3 * t))
    x = stroke(d, 1.25, v, 0.5, 2.0)
    add(x, struck(0.1, [420, 1180, 2600], [1, 0.8, 0.4], [0.03, 0.015, 0.01], 0.4, d, 0.2), 1.15, 1.0)
    return ends(within(x, office(), -18, tail=0.15), 0.002, 0.06)


@fx('marker', -24.0, 3, 'the desk: the yellow marker')
def marker(d, k):
    """Felt squeaks over a sentence"""
    n = secs(0.42)
    t = np.arange(n) / SR
    v = np.sin(np.pi * np.clip(t / 0.38, 0, 1)) ** 0.5
    x = rub(0.42, d, v * 0.7, 700, 4200, 90, 0.5) * 0.9
    f = (1250 + 260 * k) * (1 + 0.16 * t / 0.42 + 0.012 * np.sin(2 * np.pi * 23 * t))
    ph = 2 * np.pi * np.cumsum(f) / SR
    squeak = (np.sin(ph) + 0.4 * np.sin(2 * ph) + 0.2 * np.sin(3 * ph)) * v * np.clip(low(np.abs(air(n, d)), 14) * 9 - 1.4, 0, 1)
    x += squeak * 0.05
    add(x, struck(0.05, [520, 900], [1, 0.6], [0.02, 0.012], 1.0, d), 0, 0.5)
    return ends(within(x, office(), -18, tail=0.1), 0.003, 0.05)


@fx('eraser', -23.0, 4, 'the Unmaker of Maps rubs out a name, the compass, a letter')
def eraser(d, k):
    """Rubber goes to and fro over what was written, and the crumbs are blown away"""
    sec = [0.95, 0.8, 1.1, 0.7][k]
    n = secs(sec)
    t = np.arange(n) / SR
    rate = [6.2, 7.0, 5.6, 7.6][k]
    v = np.abs(np.sin(np.pi * rate * t + 0.3)) ** 0.7 * line(n, [(0, 0.4), (0.12, 1), (sec - 0.28, 0.9), (sec - 0.2, 0), (sec, 0)])
    x = tone(rub(sec, d, v, 500, 3600, 120, 0.7), {120: -6, 400: 2, 1100: 3, 2500: -2, 6000: -14, 12000: -30}) * 1.6
    ph = 2 * np.pi * np.cumsum(300 + 130 * v) / SR
    x += np.sin(ph) * v ** 2 * 0.05
    add(x, tone(air(secs(0.22), d), {300: -12, 900: 0, 3000: -4, 9000: -18}) * bump(secs(0.22), 0.07, 0.03, 1.8), sec - 0.22, 0.45)
    return ends(within(x, studio(), -19, tail=0.12), 0.003, 0.06)


@fx('ruler', -26.0, 1, 'the desk: Nell slides a ruler under the deciding sentence')
def ruler(d, k):
    """Wood slides over paper and stops exactly"""
    n = secs(0.42)
    v = line(n, [(0, 0), (0.05, 0.5), (0.30, 0.62), (0.335, 0), (0.42, 0)])
    x = rub(0.42, d, v, 600, 4200, 160, 0.6)
    add(x, wooden(0.1, d, [690, 1130, 1840], 0.05, 0.7, -2), 0.33, 0.55)
    return ends(within(x, office(), -18, tail=0.1), 0.002, 0.05)
