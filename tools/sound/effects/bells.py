"""One bell in four sizes, an octave apart: the Toll Keeper's, the Registrar's, the tram's, and the alarm of a phone.

They have the same pitches above their note and the same warble; only size, room and manners differ. Their note is A, the
one that wants to go home to D and does not get there.
"""
import numpy as np

from kit import SR, add, air, band, bump, cabin, db, ends, fall, halls, high, land, line, low, mix, note, pan, peak, room, secs, studio, tape, tone, warm, wide, within
from matter import BELL, bell, crackle, spread, struck, thump, whoosh

from . import fx


@fx('bell_toll', -14.0, 1, 'Tollbridge: the bell of the tollhouse; it rings after the blow')
def bell_toll(d, k):
    """The one bell, large, out of doors: A3"""
    x = tone(bell(6.0, d, 220, ((0, 1),), 0.30, 0.8), {90: -5, 230: -4, 420: 0, 900: 3, 2500: 4, 6000: 0, 12000: -8})
    x = add(x, thump(0.5, 130, 88, 0.3, 0.03, 0.4, d), 0, 0.10)
    y = wide(x, d, 0.3, 400)
    return ends(within(y, land(), -15, tail=0.4), 0, 2.6)


@fx('bell_close', -15.0, 1, 'the Archive: closing time, rung by hand')
def bell_close(d, k):
    """The one bell, hand-sized, in a hurry: A4, seven strokes"""
    # A hand swings it, and the two sides of a swing are never the same.
    at, t = [], 0.0
    for i in range(7):
        at.append((t, [1.0, 0.72][i % 2] * (1 - 0.05 * i) * d.uniform(0.9, 1.05)))
        t += [0.17, 0.21][i % 2] * d.uniform(0.95, 1.05)
    x = tone(bell(3.3, d, 440, at, 0.22, 0.62, clapper=1.5), {200: -6, 440: -3, 900: 0, 3000: 3, 8000: 1, 15000: -8})
    return ends(within(wide(x, d, 0.3, 700), halls(), -9, tail=0.9), 0, 1.4)


@fx('tram_bell', -16.0, 2, 'the tram; and the last blow of the clip lands as this')
def tram_bell(d, k):
    """The one bell, small, twice with the foot: A5"""
    x = tone(bell(1.9, d, 880, ((0, 0.8), (0.165 + 0.012 * k, 1.0)), 0.13, 0.75, clapper=1.4), {440: -5, 880: -2, 1800: 0, 4500: 3, 10000: 0, 16000: -8})
    # The gong hangs under the floor, on sheet metal.
    for at, g in ((0, 0.8), (0.165 + 0.012 * k, 1.0)):
        add(x, struck(0.2, *spread(d, 24, 380, 2600, -2, 0.07, 0.03), 1.2, d), at, 0.35 * g)
    return ends(within(wide(x, d, 0.25, 900), cabin(), -12, tail=0.2), 0, 0.5)


@fx('tram_wake', -10.5, 1, 'the clip: the pole comes down, and one is sitting in the tram')
def tram_wake(d, k):
    """The one bell, struck once at the size of a tower, shrinks into the tram's in a second and a half"""
    big = tone(bell(3.2, d, 110, ((0, 1),), 0.55, 0.5, clapper=0.8), {55: 0, 220: 0, 600: 4, 2000: 6, 8000: 0})
    n = len(big)
    t = np.arange(n) / SR
    # Three octaves up, slowly at first and then all at once.
    turn = 1 / (1 + np.exp(-(t - 0.92) / 0.10))
    sunk = tape(np.concatenate([big, np.zeros(n * 4)]), 2 ** (3 * turn))
    out = np.zeros((2, secs(3.4)))
    add(out, wide(high(sunk, 60) * line(n, [(0, 1), (0.8, 0.75), (1.05, 0.30), (1.18, 0)]), d, 0.35, 300), 0, 0.9)
    add(out, thump(1.2, 92, 34, 0.9, 0.07, 1.0, d), 0, 1.1)
    add(out, wide(low(air(secs(0.9), d), 1500) * fall(secs(0.9), 0.5, 0.002), d), 0, 0.5)
    # Everything is pulled through a hole the size of a coin.
    suck = whoosh(0.75, d, [(0, 180), (0.45, 700), (0.75, 5200)], 1.0, 0, 0.93, 2.5)
    add(out, wide(suck, d, 0.6), 0.42, 0.42)
    small = tram_bell(d, 0)
    add(out, small, 1.18, 0.62)
    return ends(out, 0, 0.6)


@fx('alarm', -25.0, 1, 'mornings: the phone')
def alarm(d, k):
    """The one bell as a phone imagines it: A6, two short and polite"""
    f, a, t = BELL.T
    use = [1, 2, 4, 7]
    x = np.zeros(secs(0.75))
    for at in (0.0, 0.17):
        n = secs(0.30)
        s = np.arange(n) / SR
        y = sum(a[i] * np.sin(2 * np.pi * 1760 * f[i] / 2 * s) for i in use) * np.minimum(1, s / 0.004) * np.where(s < 0.10, 1, np.exp(-(s - 0.10) / 0.05))
        add(x, y, at, 0.4)
    # Seven bits and a loudspeaker the size of a lentil.
    x = np.round(x * 40) / 40
    x = peak(band(x, 750, 7200, 2), 2400, 4, 1.2)
    return ends(within(x, studio(), -22, tail=0.15), 0, 0.05)
