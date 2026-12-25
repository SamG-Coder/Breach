"""Paper. Half of this world is made of it, and one friend."""
import numpy as np

from kit import SR, add, air, back, band, bump, db, dice, ends, fall, halls, high, land, line, low, mix, moving, note, office, pan, peak, pings, ring, salon, scatter, secs, studio, tone, warm, wide, within
from matter import SHEET, crackle, crease, flap, glassy, rub, spread, struck, thump, whoosh, wooden

from . import fx
from .answers import LADDER


@fx('paper', -27.0, 4, 'a sheet is taken, laid down or pushed; windows of the day')
def paper(d, k):
    """One sheet slides off a pile"""
    n = secs(0.36)
    v = bump(n, 0.12 + 0.02 * k, 0.055, 1.7)
    x = tone(air(n, d), SHEET) * v * 0.7 + crackle(0.36, d, lambda s: 330 * np.exp(-((s - 0.15) / 0.08) ** 2), 0.09)
    add(x, flap(0.16, d, 0.9, 0.7), 0.17, 0.5)
    return ends(within(x, office(), -18, tail=0.12), 0.004, 0.06)


@fx('page', -24.0, 3, 'the turn of the page between two days; books; the map')
def page(d, k):
    """A large page is lifted, travels, and lies down"""
    sec = 0.62
    n = secs(sec)
    lift = crackle(sec, d, lambda s: 380 * np.exp(-((s - 0.05) / 0.05) ** 2) + 130 * np.exp(-((s - 0.2) / 0.1) ** 2), 0.09)
    way = whoosh(0.42, d, [(0, 480), (0.24, 1500), (0.42, 620)], 0.8, 0.3, 0.62, 1.6)
    out = np.zeros((2, n))
    x = np.linspace(0.65, -0.55, len(way))
    add(out, np.stack([way * np.sqrt(0.5 - x / 2), way * np.sqrt(0.5 + x / 2)]), 0.02, 0.85)
    add(out, pan(lift, 0.5))
    add(out, pan(flap(0.24, d, 1.5, 0.9), -0.45), 0.36, 1.2)
    return ends(within(out, studio(), -18, tail=0.15), 0.003, 0.08)


SEVEN = [(0.42, 1.0, 0.50), (0.34, 1.12, 0.46), (0.50, 0.88, 0.55), (0.30, 1.25, 0.42), (0.38, 0.95, 0.50), (0.27, 1.35, 0.40), (0.55, 0.80, 0.58)]


@fx('fold', -22.0, 7, 'Addie folds herself into what is needed; seven folds, no two alike')
def fold(d, k):
    """A sheet slides, a nail runs along the edge, it snaps flat; long, short, twice, or with a pat of the hand"""
    sec, bright, run = SEVEN[k]
    x = crease(sec + 0.06, d, bright, run)
    if k in (3, 5):
        y = crease(sec * 0.8, d, bright * 1.12, run)
        z = np.zeros(secs(sec * 1.62))
        x = add(add(z, x), y, sec * 0.72, 0.8)
    if k in (2, 6):
        x = np.concatenate([x, np.zeros(secs(0.12))])
        add(x, struck(0.12, [210, 335, 560], [1, 0.6, 0.4], [0.05, 0.04, 0.03], 3.0, d, 0.4), sec * 0.98, 0.9)
    return ends(within(wide(x, d, 0.35, 900), studio(), -19, tail=0.14), 0.002, 0.06)


for step, key in enumerate([90, 91, 93, 95, 97]):
    # In the light the ladder begins on F sharp: the same way up, and the sun is out.
    fx(f'crease{step + 1}', -20.0, 1, f'Friday, after it all: the {["first", "second", "third", "fourth", "fifth"][step]} of five creases, five presses')(
        (lambda key, step: lambda d, k: last_fold(d, key, step))(key, step))


def last_fold(d, key, step):
    """One crease, and a step of the ladder in the paper; the sixth is `home`, when she opens her eyes"""
    x = crease(0.40 - 0.02 * step, d, 0.9 + 0.09 * step, 0.5)
    y = np.zeros((2, secs(1.7)))
    add(y, wide(x, d, 0.35, 900))
    at = (0.40 - 0.02 * step) * 0.78
    add(y, pan(glassy(1.3, d, note(key), 1.0, 0.25, 0.6), 0.1), at, 0.16)
    add(y, pan(glassy(1.3, d, note(key - 12), 1.2, 0.35, 0.4), -0.1), at, 0.10)
    return ends(within(y, salon(), -15, tail=0.3), 0.002, 0.5)


for step in range(5):
    from . import ALL

    ALL[f'crease{step + 1}'].what = f'A crease with a step of the ladder in it: {["F sharp", "G", "A", "B", "C sharp"][step]}. The sixth step is `home`'


@fx('unfold', -22.0, 3, 'Addie opens up; a letter; a Crease lies down again')
def unfold(d, k):
    """The same backwards: it springs open in three leaps"""
    x = np.zeros(secs(0.62))
    t = 0.0
    for i in range(3):
        add(x, high(crackle(0.13, d, lambda s: 1500 * np.exp(-s / 0.03), 0.10, 1300, 8000), 700), t, 1.0 - 0.15 * i)
        add(x, flap(0.2, d, 0.8 + 0.25 * i, 0.8), t, 0.6 + 0.2 * i)
        t += d.uniform(0.09, 0.15)
    return ends(within(wide(x, d, 0.4, 700), studio(), -18, tail=0.15), 0, 0.08)


@fx('unfold_great', -18.0, 1, 'Friday: Addie comes undone, to be read out')
def unfold_great(d, k):
    """Seven folds open one after the other, each larger and slower than the one before, until a single great sheet hangs in the air and is still"""
    sec = 7.6
    out = np.zeros((2, secs(sec)))
    t = 0.0
    gaps = [0.62, 0.70, 0.78, 0.88, 1.0, 1.15]
    for i in range(7):
        big = 0.8 + 0.42 * i
        side = [-0.3, 0.35, -0.5, 0.45, -0.2, 0.2, 0.0][i]
        m = 0.30 + 0.06 * i
        # It resists, and then it lets go.
        strain = crackle(0.22 + 0.03 * i, d, lambda s, m=m: 90 + 900 * (s / 0.24) ** 3, 0.10, 1000 / big ** 0.3, 7000, 0.0015, 0.007)
        add(out, pan(strain, side), t, 0.55 + 0.05 * i)
        at = t + 0.22 + 0.03 * i
        add(out, pan(high(crackle(m, d, lambda s, m=m: 1700 * np.exp(-s / (0.035 * big)), 0.12, 900, 8000, 0.0012, 0.006), 500), side), at, 0.8)
        add(out, pan(flap(0.35 + 0.1 * i, d, big, 0.9), side * 0.5), at, 0.9 + 0.12 * i)
        add(out, wide(whoosh(0.3 + 0.09 * i, d, [(0, 900 / big), (0.12, 1500 / big), (0.3 + 0.09 * i, 260)], 0.8, 0.3, 0.3, 1.6), d, 0.7, 300), at, 0.25 + 0.06 * i)
        if i < 6:
            t += gaps[i]
    # The sheet sways, and then it does not.
    n = secs(sec - t - 0.5)
    s = np.arange(n) / SR
    sway = tone(air(n, d), {90: 0, 260: -3, 900: -10, 3000: -14, 9000: -30}) * (0.5 + 0.5 * np.sin(2 * np.pi * 0.95 * s - 1.2)) * np.exp(-s / 0.75)
    add(out, wide(sway, d, 0.6, 150), t + 0.5, 0.8)
    return ends(within(out, land(), -17, tail=0.1), 0.002, 0.8)


@fx('crane', -26.0, 4, 'Addie flies: a few beats of paper wings')
def crane(d, k):
    """Small wings of paper, quick and not quite even"""
    out = np.zeros((2, secs(0.75)))
    t, beats = 0.0, [4, 5, 3, 6][k]
    for i in range(beats):
        x = flap(0.16, d, 0.42 + 0.05 * (i % 2), 0.8)
        add(out, pan(x, -0.35 + 0.7 * i / beats), t, [1.0, 0.7][i % 2] * d.uniform(0.85, 1.1))
        t += d.uniform(0.070, 0.092) + 0.008 * i
    return ends(within(out, studio(), -20, tail=0.1), 0, 0.08)


@fx('cranes', -19.0, 1, 'Paper Storm, and the hundred small cranes of Thursday')
def cranes(d, k):
    """A hundred small cranes take off, circle once, and are gone"""
    sec = 3.4
    out = np.zeros((2, secs(sec)))
    for i in range(110):
        at = 0.02 + 1.1 * d.beta(1.3, 2.4)
        long = d.uniform(0.7, 1.7)
        x = np.zeros(secs(long))
        rate, t = d.uniform(9, 16), 0.0
        while t < long - 0.1:
            add(x, one_wing(d), t, d.uniform(0.6, 1.0) * np.sin(np.pi * min(1, t / long + 0.12)))
            t += d.uniform(0.85, 1.15) / rate
        p = d.uniform(-1, 1)
        add(out, pan(x, p), at, d.uniform(0.2, 1.0) * 0.45)
    air_ = whoosh(sec, d, [(0, 260), (0.7, 1300), (1.6, 900), (sec, 380)], 0.7, 0.5, 0.25, 1.7)
    add(out, wide(air_, d, 0.8, 200), 0, 0.7)
    return ends(within(out, land(), -18, tail=0.2), 0.005, 0.7)


_wings = []


def one_wing(d):
    """Out of a drawer with forty of them, or the machine would still be folding tomorrow."""
    if not _wings:
        q = dice('wings')
        _wings.extend(high(flap(0.12, q, q.uniform(0.28, 0.5), 0.8), 350) for _ in range(40))
    return _wings[int(d.integers(len(_wings)))]


@fx('crease', -20.0, 4, 'a Crease gets up: a sheet that lay in the grass folds itself into something with teeth')
def crease_up(d, k):
    """Five or six folds, each quicker than the last, and it stands"""
    x = np.zeros(secs(1.15))
    t, gap = 0.0, 0.21
    for i in range(5 + k % 2):
        add(x, crease(max(0.09, gap * 1.15), d, 0.85 + 0.12 * i, 0.55), t, 0.75 + 0.07 * i)
        t += gap
        gap *= 0.74
    add(x, flap(0.3, d, 1.5, 1.3), t, 1.3)
    add(x, struck(0.16, *spread(d, 22, 260, 2600, -2, 0.05, 0.02), 1.0, d), t, 1.8)
    return ends(within(wide(x, d, 0.4, 700), land(), -20, tail=0.15), 0, 0.1)


@fx('folded', -21.0, 3, 'a Crease lies flat again, or for good')
def folded(d, k):
    """All of it lets go at once; a sheet rocks down through the air"""
    x = np.zeros((2, secs(1.35)))
    add(x, wide(high(crackle(0.3, d, lambda s: 2600 * np.exp(-s / 0.05), 0.12, 1000, 8000), 500), d, 0.4), 0, 1.0)
    add(x, flap(0.3, d, 1.7, 1.0), 0.01, 1.1)
    for i, at in enumerate((0.26, 0.54, 0.80)):
        add(x, pan(flap(0.24, d, 1.35, 0.35), [-0.5, 0.45, -0.15][i]), at, 0.42 - 0.09 * i)
    return ends(within(x, land(), -20, tail=0.1), 0, 0.12)


@fx('dogear_undone', -13.5, 1, 'the handle of Dogear: he comes undone page by page while one hangs on to his ear')
def dogear_undone(d, k):
    """A long tear, and then he leaves the book: forty large pages, one after the other, faster and faster, into the wind"""
    sec = 4.6
    out = np.zeros((2, secs(sec)))
    n = secs(0.75)
    v = line(n, [(0, 0.3), (0.12, 0.9), (0.6, 1.0), (0.75, 0.2)])
    rip = rub(0.75, d, v, 900, 8000, 90, 0.9) * 2.0 + crackle(0.75, d, lambda s: 1300, 0.16, 700, 7000, 0.0015, 0.007)
    add(out, wide(peak(rip, 900, 4, 0.8), d, 0.4, 300), 0, 1.1)
    t, gap = 0.62, 0.20
    for i in range(44):
        big = d.uniform(1.0, 2.2)
        p = np.clip(-0.2 + 0.025 * i + d.normal(0, 0.35), -1, 1)
        x = flap(0.34, d, big, 1.1) + high(crackle(0.34, d, lambda s: 1100 * np.exp(-s / 0.03), 0.10, 900, 7000), 500)
        add(out, pan(x, p), t, d.uniform(0.6, 1.0) * (1 if i < 30 else 1 - (i - 30) / 17))
        t += gap * d.uniform(0.7, 1.3)
        gap = max(0.042, gap * 0.90)
        if t > sec - 0.5:
            break
    # What is under the paper is only wind.
    add(out, wide(whoosh(sec - 0.4, d, [(0, 240), (1.4, 900), (2.6, 1500), (sec - 0.4, 420)], 0.8, 0.9, 0.55, 1.6), d, 0.8, 200), 0.3, 1.2)
    add(out, thump(0.5, 110, 55, 0.3, 0.04, 0.8, d), 0, 1.0)
    out = warm(out * 1.2)
    return ends(within(out, land(), -17, tail=0.2), 0, 0.9)


@fx('card', -25.0, 2, 'Kind Regards leaves his card; the pizza box; a ticket with a number')
def card(d, k):
    """A stiff small card is laid down exactly parallel to the edge"""
    x = np.zeros(secs(0.3))
    add(x, rub(0.11, d, bump(secs(0.11), 0.055, 0.03), 2200, 9000), 0, 0.6)
    add(x, struck(0.1, [690, 1180, 2140, 3650], [1, 0.8, 0.5, 0.3], [0.03, 0.02, 0.014, 0.01], 0.6, d, 0.2), 0.09, 1.0)
    add(x, struck(0.06, *spread(d, 14, 1800, 9000, -3, 0.008, 0.003), 0.08, d), 0.09, 1.2)
    return ends(within(x, studio(), -18, tail=0.12), 0.002, 0.05)


@fx('sticky', -25.0, 3, 'Nell sticks a note on something')
def sticky(d, k):
    """A small note is peeled off its block and patted on with one finger"""
    x = np.zeros(secs(0.46))
    n = secs(0.17)
    v = line(n, [(0, 0.2), (0.13, 1), (0.17, 0.1)])
    add(x, peak(rub(0.17, d, v, 1200, 7000, 330, 0.95), 1700 + 200 * k, 6, 1.2) + crackle(0.17, d, lambda s: 700, 0.05), 0, 1.0)
    for at, g in ((0.24, 1.0), (0.345, 0.55)):
        add(x, struck(0.1, [240, 390, 640, 1100], [1, 0.7, 0.4, 0.2], [0.05, 0.035, 0.02, 0.012], 2.2, d, 0.4) + 0.12 * tone(air(secs(0.1), d), SHEET) * fall(secs(0.1), 0.02), at, 1.1 * g)
    return ends(within(x, office(), -18, tail=0.12), 0.002, 0.05)
