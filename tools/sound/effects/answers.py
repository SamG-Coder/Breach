"""The answer to a blow, in three materials.

A parry, a late dodge and a nod in a meeting are the same little figure, so that the meeting can teach the parry without
saying so. One hears the grade as a number of strokes: early is one, dull and a little flat; in time is one and a half;
clean is two, the second a fifth above the first; to the letter is three, and the third is the small bright note. Steel
rings on A and E, two octaves above cloth and pencil, which only have the colour of these notes.
"""
import numpy as np

from kit import (SR, add, air, band, bump, cents, db, ends, fall, high, land, line, longer, low, mix, moving, note, office, pan, peak, pings, ring, salon, scatter, secs, studio,
                 tone, warm, wide, within)
from matter import blade, crackle, glassy, pulse, rub, spread, struck, thump, whoosh, wooden

from . import fx

#: When the second and the third stroke fall.
SECOND, THIRD = 0.055, 0.110
A, E = note(69), note(76)
#: The ladder: five whole steps, and the half step home that nobody hears before Friday.
LADDER = [89, 91, 93, 95, 97]
HOME = 98


# ---------------------------------------------------------------- Steel


def steel(d, grade, sec):
    ring_ = [0.14, 0.45, 0.85, 1.35][grade]
    flat = [-48, 0, 0, 0][grade] + d.normal(0, 3)
    bright = [0.22, 0.8, 1, 1.05][grade]
    n = secs(sec)
    out = np.zeros(n)

    def stroke(root, long, ms, much, count=64, hold=1.0):
        """The note is four octaves of itself, and most of it lies above what a throat can sing."""
        sing = [(root * 2, 0.10, 1.0), (root * 4, 0.40, 0.9), (root * 4 * 1.507, 0.16, 0.6), (root * 8.06, 0.20, 0.42)]
        return blade(long, d, sing, ring_ * hold, count, [2300, 3000, 3300, 3400][grade], 15500, [-6, -0.4, 0.4, 0.5][grade], ms, much, flat)

    # The first stroke is held down by the second, which is the one that sings.
    add(out, stroke(A, sec, [0.42, 0.10, 0.07, 0.065][grade], bright, hold=[1, 0.4, 0.22, 0.18][grade]), 0, [0.85, 0.85, 0.72, 0.7][grade])
    # Two edges never meet only once: they chatter until one of them gives way.
    for t in 0.004 + np.cumsum(d.uniform(0.004, 0.009, 4 if grade else 2)):
        add(out, stroke(A, 0.12, 0.07, bright, 22, 0.2), t, 0.26 * np.exp(-t * 45))
    if grade:
        add(out, stroke(E, sec - SECOND, 0.055, bright * 1.1), SECOND, [0, 0.40, 1.1, 1.15][grade])
        # The edge runs along the other edge.
        slide = high(rub(0.10, d, bump(secs(0.10), 0.045, 0.02), 3500, 14000, 400, 0.5), 3000)
        add(out, slide, 0.006, 0.35)
    # Hands, wrists and a step back.
    add(out, thump(0.24, 190, 78, 0.16, 0.02, 0.6, d), 0, [0.42, 0.34, 0.42, 0.42][grade])
    add(out, struck(0.12, [310, 520, 840], [0.5, 0.35, 0.25], [0.06, 0.05, 0.04], 1.6), 0, [1.2, 0.5, 0.45, 0.4][grade])
    if grade >= 2:
        t = scatter(d, lambda s: 110 * np.exp(-s / 0.09), 0.35) + 0.01
        add(out, pings(n, t, d.uniform(6000, 14000, len(t)), 0.05 * d.exponential(1, len(t)), 0.012, d))
    out = tone(out, {60: 0, 400: 0, 1200: 0, 3000: 0, 7000: 0, 11000: -2, 15000: -7, 20000: -18})
    out = warm(out * 1.5, 1.0)
    return ends(within(out, land(), [-30, -24, -20, -18][grade], tail=0.2 + 0.25 * grade), 0, 0.12)


@fx('parry', -13.5, 4, 'a clean parry (the engine asks for this one); 120 to 50 ms before the blow')
def parry(d, k):
    """Steel answers steel, two strokes, the second a fifth higher"""
    return steel(d, 2, 1.05)


@fx('parry_time', -15.0, 3, 'a parry in time, 190 to 120 ms before')
def parry_time(d, k):
    """The same with a weak second stroke and little ring"""
    return steel(d, 1, 0.62)


@fx('parry_early', -17.0, 3, 'the guard was up too soon: it holds, and that is all')
def parry_early(d, k):
    """One dull stroke of steel, a quarter tone flat"""
    return steel(d, 0, 0.34)


@fx('parry_letter', -12.5, 3, 'a parry to the letter; the page adds the small bright note')
def parry_letter(d, k):
    """The same, and it goes on ringing"""
    return steel(d, 3, 1.6)


# ---------------------------------------------------------------- Cloth


def cloth(d, grade, sec):
    n = secs(sec)
    k = cents([-60, 0, 0, 0][grade])
    long = min(sec, 0.46)
    past = whoosh(long, d, [(0, 420), (0.14, 1700), (0.26, 1000), (0.46, 280)], 0.9, 0.5, 0.34, 2.4)
    # The coat flutters behind whoever wears it.
    m = len(past)
    t = np.arange(m) / SR
    pace = line(m, [(0, 19), (long, 31)]) * np.interp(t, np.linspace(0, long, 9), d.uniform(0.72, 1.4, 9))
    beat_ = np.sin(2 * np.pi * np.cumsum(pace) / SR + d.uniform(0, 6))
    past *= 1 + 0.75 * beat_ * bump(m, 0.2, 0.08, 1.6)
    past += tone(air(m, d), {200: -20, 900: -6, 2500: 0, 7000: -4, 14000: -18}) * bump(m, 0.20, 0.065, 1.6) * (1 + 0.9 * beat_) * 0.14

    def snap(f, bright, long):
        m = secs(0.16)
        x = air(m, d) * fall(m, long, 0.0026)
        x = 1.5 * band(x, f * 0.76, f * 1.32, 1) + bright * band(x, 1900, 7800, 1)
        return x + band(struck(0.16, [f, f * 1.52, f * 2.1], [1.3, 0.5, 0.35], [0.045, 0.03, 0.02], 2.2, d, 0.7), 300, 9000, 1) * 0.55

    one, two = np.zeros(n), np.zeros(n)
    add(one, snap(A * k, [0.10, 0.55, 0.8, 0.8][grade], [0.05, 0.05, 0.055, 0.06][grade]), 0, 0.9)
    if grade:
        add(two, snap(E, [0, 0.8, 1.15, 1.2][grade], [0, 0.05, 0.075, 0.085][grade]), SECOND, [0, 0.45, 1.05, 1.1][grade])
    rustle = crackle(0.34, d, lambda t: 420 * np.exp(-t / 0.09), 0.05, 1600, 7000, 0.002, 0.008)
    foot = thump(0.2, 120, 58, 0.12, 0.03, 0.8, d)
    out = np.zeros((2, n))
    # Somebody goes past: it begins on one side and ends on the other.
    x = np.linspace(-0.55, 0.65, len(past))
    add(out, np.stack([past * np.sqrt(0.5 - x / 2), past * np.sqrt(0.5 + x / 2)]), 0, [0.7, 1.1, 1.3, 1.4][grade])
    add(out, pan(one, -0.18), 0, 1.25)
    add(out, pan(two, 0.22), 0, 1.45)
    add(out, pan(rustle, 0.1), 0.01, 1.0)
    add(out, foot, 0, 0.16)
    if grade == 3:
        # Slipstream: for a moment the air holds a note.
        m = secs(sec - 0.06)
        f = E * 2
        w = air(m, d)
        w = sum(moving(w, f * r * (1 + 0.004 * np.sin(np.arange(m) / SR * 40)), 70, 'band') * g for r, g in ((1, 1), (2.01, 0.35), (3.02, 0.15)))
        add(out, pan(w * line(m, [(0, 0), (0.05, 1), (0.16, 0.7), (sec - 0.07, 0)]), 0.45), 0.06, 1.5)
    out = warm(out * 1.6, 1.0)
    return ends(within(out, land(), -26, tail=0.2), 0, 0.08)


@fx('dodge_clean', -19.0, 3, 'a clean late dodge, 170 to 80 ms before the blow')
def dodge_clean(d, k):
    """A coat snaps twice, and somebody is not there any more"""
    return cloth(d, 2, 0.5)


@fx('dodge_time', -21.0, 3, 'a late dodge in time, 260 to 170 ms before')
def dodge_time(d, k):
    """The same with a weak second snap"""
    return cloth(d, 1, 0.46)


@fx('dodge_early', -24.0, 3, 'a dodge that was no answer')
def dodge_early(d, k):
    """One dull flap of cloth, and air"""
    return cloth(d, 0, 0.42)


@fx('dodge_letter', -18.0, 2, 'a late dodge to the letter; the page adds the small bright note')
def dodge_letter(d, k):
    """The coat snaps twice, and the air behind it holds a note"""
    return cloth(d, 3, 0.8)


# ---------------------------------------------------------------- Pencil


#: A table on four thin legs, with a drawer.
TABLE = ([148, 212, 297, 411, 566], 0.13)


def tapped(sec, d, f, hard=1.0, wood_=1.0, long=1.0):
    """One end of a pencil on a table: the pencil says the note, the table says that it is a table."""
    pen = struck(sec, np.array([1, 2.71, 5.2, 8.3]) * f, [1.0, 0.42 * hard, 0.22 * hard, 0.10 * hard], np.array([0.052, 0.024, 0.012, 0.007]) * long, 0.42 / hard, d, 0.2)
    top_ = high(wooden(sec, d, TABLE[0], TABLE[1], 0.9, 1.5), 170, 1) * 0.17 * wood_
    tip = struck(sec, *spread(d, 18, 2600, 11000, -3, 0.006, 0.002), 0.06, d) * 0.5 * hard
    return pen + top_ + tip


def pencil(d, grade, sec):
    out = np.zeros(secs(sec))
    if grade == 0:
        # The rubber end, and too soon.
        x = tapped(sec, d, A * cents(-48), 0.28, 1.25, 0.6)
        add(out, low(x, 1300, 2))
    else:
        add(out, tapped(sec, d, A, 0.9), 0, 0.85)
        add(out, tapped(sec, d, E, [0, 0.8, 1.15, 1.2][grade], 0.5, [0, 0.8, 1.15, 1.3][grade]), SECOND, [0, 0.42, 1.0, 1.05][grade])
    return ends(within(out, office(), -17, tail=0.22), 0, 0.06)


@fx('nod', -23.0, 3, 'the meeting: a nod in time but not on the dot')
def nod(d, k):
    """A pencil on a table, two strokes, the second a fifth higher"""
    return pencil(d, 2, 0.3)


@fx('nod_polite', -24.0, 3, 'the meeting: a little early, and polite')
def nod_polite(d, k):
    """The same with a weak second stroke"""
    return pencil(d, 1, 0.26)


@fx('nod_early', -25.0, 3, 'the meeting: much too early')
def nod_early(d, k):
    """The rubber end of the pencil, once, a quarter tone flat"""
    return pencil(d, 0, 0.22)


@fx('nod_dot', -22.0, 3, 'the meeting: on the dot; the page adds the small bright note')
def nod_dot(d, k):
    """Two clear strokes of the pencil"""
    return pencil(d, 3, 0.34)


@fx('beat', -27.0, 4, 'Nell taps the beat: one stroke on every beat of the meeting')
def beat(d, k):
    """The tip of her pencil on her pad, soft and exact"""
    x = tapped(0.16, d, A * [1, 1.0, 0.995, 1.004][k], 0.7, 0.45)
    return ends(within(x, office(), -18, tail=0.15), 0, 0.05)


# ---------------------------------------------------------------- The small bright note


def letter(d, key, long=1.0, shine=1.0):
    n = secs(1.5 * long)
    x = glassy(1.5 * long, d, note(key), 1.15 * long, 0.12, shine)
    x += ring(n, note(key) / 2, 0.20, 0.7 * long) + ring(n, note(key) * np.array([1.4983, 1.5]), 0.03, 0.4 * long)
    x += band(air(n, d), 5000, 12000) * fall(n, 0.05, 0.001) * 0.25
    y = wide(x, d, 0.35, 900)
    return ends(within(y, studio(), -17, tail=0.2), 0, 0.3)


for step, key in enumerate(LADDER):
    fx(f'letter{step + 1}', -21.0 + 0.3 * step, 1, f'the {["first", "second", "third", "fourth", "fifth"][step]} answer to the letter in a row')(
        (lambda key, step: lambda d, k: letter(d, key, 1 + 0.06 * step, 0.9 + 0.12 * step))(key, step))


@fx('home', -17.0, 1, 'the last nod of the story, and nothing else before it')
def home(d, k):
    """The note that has been missing since the title: D"""
    x = np.zeros((2, secs(5)))
    for key, g, long, p in ((HOME, 1.0, 1.5, 0.0), (HOME - 12, 0.75, 2.6, -0.2), (HOME - 24, 0.45, 3.4, 0.25), (HOME - 5, 0.14, 1.6, 0.4), (HOME - 17, 0.12, 2.6, -0.4)):
        add(x, pan(glassy(4.9, d, note(key), 2.2 * long, 0.2, 0.8), p), 0.0, g)
    return ends(within(x, salon(), -12, tail=0.6), 0, 1.8)
