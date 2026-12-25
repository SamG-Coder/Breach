"""The players. Every one of them is a handful of modes, a little noise and some manners: nothing here was ever recorded.

`note(m, sec, vel)` gives one note of the piano key `m`, held for `sec` seconds, touched with `vel` from 0 to 1.
`body` is what the wood of the instrument does to all of its notes together.
"""
import numpy as np
from scipy import signal

from kit import (SR, TAU, add, air, band, bump, cents, chorus, db, dice, drive, ends, fall, follow, high, line, longer, low, moving, note, over, pan, peak, pings, ring, scatter, secs, tone,
                 warm, wide)
from matter import FREE, TONGUE, crackle, pulse, spread, struck, thump


def wood(modes, dense, lo, hi, t_lo, t_hi, wet, name, sec=0.5, proud=4.5):
    """How a box of wood answers a tap, on both sides of it: a few modes one can name, many that one cannot. No single
    pitch may come out more than `proud` decibels louder, or one note of the scale would shout."""
    d = dice(name)
    out = []
    for side in range(2):
        f, a, t = spread(d, dense, lo, hi, -1.0, t_lo, t_hi, 0.5)
        x = ring(secs(sec), f * d.normal(1, 0.002, dense), a, t, d.uniform(0, TAU, dense))
        for f, a, t in modes:
            x += ring(secs(sec), f, a, t, d.uniform(-0.5, 0.5))
        x *= np.minimum(1, np.arange(len(x)) / secs(0.0008))
        x *= db(wet) / np.sqrt((x ** 2).sum())
        x[0] += 1
        h = np.fft.rfft(x, 1 << 16)
        g = 20 * np.log10(np.abs(h) + 1e-9)
        over_ = np.maximum(0, g - proud * 0.4)
        h *= db(-(over_ - proud * 0.6 * np.tanh(over_ / proud / 0.6)))
        out.append(ends(np.fft.irfft(h)[:secs(sec)], 0, 0.05))
    return np.stack(out)


def through(x, box):
    """Plays a track through the wood."""
    two = np.stack([x, x]) * np.sqrt(0.5) if np.ndim(x) == 1 else x
    out = np.empty(two.shape, two.dtype)
    for c in range(2):
        out[c] = signal.oaconvolve(two[c], box[c])[:two.shape[-1]]
    return out


class Player:
    #: How many versions of the same touch there are, so that nothing sounds the same twice in a row.
    turns = 2
    steps = 7
    long = 9.0

    def __init__(self):
        self.kept, self.turn, self.span = {}, 0, self.long

    def whole(self, m, v, k):
        """The note until it has died away."""

    def release(self, m):
        """How fast it stops when it is let go, or None if nobody stops it."""
        return 0.12

    def note(self, m, sec, vel):
        v = max(1, round(vel * self.steps)) / self.steps
        self.turn = (self.turn + 1) % self.turns
        r = self.release(m)
        # Only as much of it as will be heard has to be worked out.
        self.span = min([q for q in (0.8, 1.6, 3.2, 6.4) if r is not None and q >= sec + r * 1.4 + 0.05] + [self.long])
        key = (m, v, self.turn, self.span)
        if key not in self.kept:
            x = np.asarray(self.whole(m, v, self.turn), np.float32)
            # What nobody would hear any more need not be remembered.
            e = np.abs(np.atleast_2d(x)).max(0)[::64]
            x = x[..., :64 * int(np.flatnonzero(e > e.max() * 2e-4)[-1] + 1)]
            self.kept[key] = np.ascontiguousarray(ends(x, 0, 0.02), np.float32)
        x = self.kept[key]
        if r is not None:
            i, k = secs(sec), secs(r * 1.4)
            if i < x.shape[-1]:
                x = x[..., :i + k].copy()
                q = x.shape[-1] - i
                x[..., i:] *= 10 ** (-3 * np.arange(q) / SR / r) * np.cos(0.5 * np.pi * np.arange(q) / q) ** 0.5
        return x * (vel / v) ** 1.0


class Felt(Player):
    """An upright piano with a strip of felt between hammers and strings, and a microphone that has crept inside."""

    turns = 2
    box = wood([(62, 0.5, 0.35), (98, 0.7, 0.3), (143, 0.6, 0.25), (187, 0.6, 0.2), (246, 0.5, 0.18), (331, 0.4, 0.15), (418, 0.35, 0.12)], 260, 90, 4200, 0.26, 0.05, -7.5, 'piano wood')

    def __init__(self, dark=1.0, knock=1.0):
        super().__init__()
        self.dark, self.knock = dark, knock

    def whole(self, m, v, k):
        d = dice(f'piano {m} {k}')
        own = dice(f'piano string {m}')
        f0 = note(m) * cents((m - 62) * 0.05)
        stiff = np.exp(0.0926 * m - 13.64) + np.exp(-0.0847 * m - 5.82)
        n = np.arange(1, 1 + min(48, int(7000 / f0)))
        f = f0 * n * np.sqrt((1 + stiff * n ** 2) / (1 + stiff))
        # Where the hammer lands, what the felt swallows, what so small a board cannot push.
        at = np.interp(m, [36, 60, 96], [0.125, 0.118, 0.075])
        a = np.maximum(np.abs(np.sin(np.pi * n * at)), 0.10) / np.sin(np.pi * at)
        edge = (260 + 1050 * v ** 1.5) * (f0 / 261.6) ** 0.36 * self.dark
        a = a / (1 + (f / edge) ** 2) ** 1.05 * (f ** 2 / (f ** 2 + 82 ** 2))
        a *= d.uniform(0.9, 1.1, len(n))
        keep = a > a.max() * 3e-4
        f, a = f[keep], a[keep]
        t0 = np.interp(m, [21, 36, 48, 60, 72, 84, 96, 108], [17, 15, 13, 10.5, 7.4, 4.2, 1.7, 0.7])
        t = 1 / (1 / t0 + (f / 1000) ** 1.55 / 4.6)
        strings = 1 if m < 34 else 2 if m < 47 else 3
        off = own.normal(0, 0.55, strings)
        off -= off.mean()
        size = secs(min(self.span, t0 * 0.95))
        x = np.zeros(size)
        for s in range(strings):
            # At first the strings push the board together and tire quickly; what is left sings on across it.
            x += ring(size, f * cents(off[s]), a * 0.68 / strings, t / 2.5)
            x += ring(size, f * cents(off[s] * 1.4 + 0.12), a * 0.32 / strings, t, 0.35 * s)
        g = v ** 1.5
        x *= (1 - np.exp(-np.arange(size) / SR / (0.0011 + 0.0016 * (1 - v)))) * g / (np.abs(x[:secs(0.25)]).max() + 1e-9)
        # The action: a key bottoms out, felt meets felt.
        w = struck(0.22, [84, 131, 189, 267, 410], [0.5, 0.8, 0.9, 0.8, 0.5], [0.05, 0.05, 0.04, 0.03, 0.02], 4.0, d, 0.4)
        x[:len(w)] += w * float(np.interp(m, [40, 60, 84], [0.085, 0.05, 0.026])) * (0.25 + 0.75 * v) * self.knock
        h = tone(air(secs(0.07), d), {200: -14, 700: 0, 1600: -2, 4000: -12, 9000: -30}) * bump(secs(0.07), 0.008, 0.0045, 2.6)
        x[:len(h)] += h * 0.050 * (0.3 + 0.7 * v) * self.knock
        return pan(x, np.clip((m - 62) / 70, -0.42, 0.42))

    def release(self, m):
        return None if m > 91 else float(np.interp(m, [30, 60, 90], [0.42, 0.24, 0.13]))

    def body(self, x):
        y = through(x, self.box)
        y = tone(y, {40: -3, 90: -0.5, 220: -2.0, 420: -1.5, 900: 0, 2600: 2.5, 5000: 0, 9000: -8, 15000: -22})
        return warm(y * 1.15, 1.0)


class Nylon(Player):
    """A small guitar with nylon strings, played with the flesh of the finger."""

    long = 4.0
    box = wood([(101, 1.0, 0.16), (196, 1.1, 0.11), (268, 0.6, 0.09), (376, 0.7, 0.07), (442, 0.5, 0.06), (553, 0.5, 0.05), (702, 0.4, 0.04)], 190, 150, 5200, 0.09, 0.02, -5.5, 'guitar wood', 0.3)

    def whole(self, m, v, k):
        d = dice(f'nylon {m} {k}')
        f0 = note(m) * cents(dice(f'fret {m}').normal(0, 1.2))
        n = np.arange(1, 1 + min(40, int(9000 / f0)))
        f = f0 * n * np.sqrt(1 + 3.2e-5 * n ** 2)
        at = 0.205 + 0.03 * k
        a = np.maximum(np.abs(np.sin(np.pi * n * at)), 0.05) / n ** 0.95 * np.exp(-n / (5.5 + 9 * v))
        t0 = np.interp(m, [40, 52, 64, 76, 88], [3.9, 3.2, 2.3, 1.4, 0.8])
        t = 1 / (1 / t0 + (f / 1000) ** 1.25 / 1.15)
        size = secs(min(self.span, t0 * 1.1))
        x = ring(size, f, a * 0.62, t * 0.42) + ring(size, f * cents(0.7), a * 0.38, t, 0.4)
        x /= np.abs(x[:secs(0.1)]).max() + 1e-9
        flesh = band(air(secs(0.03), d), 500, 4200, 1) * bump(secs(0.03), 0.004, 0.0022, 2.0) * 0.30
        x[:len(flesh)] += flesh * (0.4 + 0.6 * v)
        x *= (1 - np.exp(-np.arange(size) / SR / 0.0006)) * v ** 1.3
        return x

    def release(self, m):
        return 0.10

    def body(self, x):
        return tone(through(x, self.box), {60: -8, 110: -1, 250: 0, 1500: 0, 3500: 1.5, 8000: -5, 14000: -18})


class Bass(Player):
    """An upright bass, plucked with the side of the finger."""

    long = 3.4
    box = wood([(59, 0.8, 0.30), (97, 1.2, 0.20), (114, 0.8, 0.16), (166, 0.7, 0.12), (203, 0.7, 0.10), (287, 0.5, 0.08), (392, 0.4, 0.06), (540, 0.3, 0.05)], 120, 90, 2600, 0.14, 0.03, -9.0, 'bass wood', 0.5)

    def whole(self, m, v, k):
        d = dice(f'bass {m} {k}')
        f0 = note(m)
        n = np.arange(1, 1 + min(30, int(3800 / f0)))
        f = f0 * n * np.sqrt(1 + 6e-5 * n ** 2)
        a = np.maximum(np.abs(np.sin(np.pi * n * (0.27 + 0.02 * k))), 0.06) / n ** 0.55 * np.exp(-n / (5.0 + 9 * v))
        a[0] *= np.interp(m, [28, 36, 43], [0.55, 0.8, 1.0])
        t0 = np.interp(m, [28, 36, 45, 55], [3.0, 2.5, 1.9, 1.3])
        t = 1 / (1 / t0 + (f / 1000) ** 1.1 / 0.8)
        size = secs(self.span)
        s = np.arange(size) / SR
        # Pulled aside a string is tighter, so the note begins a shade too high; and it growls while it is wide.
        x = ring(size, f, a, t * [0.9, 1.0][k], 0.0, cents((9 + 15 * v) * np.exp(-s / 0.045)))
        x += 0.35 * ring(size, f * cents(1.2), a, t * 1.35, 0.5)
        x /= np.abs(x[:secs(0.2)]).max() + 1e-9
        x = warm(x * (1 + 0.9 * v), 1.0, 0.18)
        x *= 1 - np.exp(-s / 0.0022)
        skin = tone(air(secs(0.09), d), {80: -6, 220: 0, 700: -3, 1800: -9, 5000: -24}) * bump(secs(0.09), 0.010, 0.006, 2.4)
        x[:len(skin)] += skin * 0.42 * (0.4 + 0.6 * v)
        click = struck(0.05, [1350, 2180, 3100], [0.6, 0.4, 0.2], [0.012, 0.008, 0.005], 0.4, d) * 0.10 * max(0, v - 0.45) * 2
        add(x, click, 0.013)
        return x * v ** 1.2

    def release(self, m):
        return 0.14

    def body(self, x):
        return tone(through(x, self.box), {35: -10, 60: -2, 110: 0, 250: 0, 700: 2, 1500: 2, 4000: -8, 9000: -30})


class Bars(Player):
    """Bars that are struck: `kind` is one of marimba, vibes, bells."""

    KINDS = {
        # ratio, loudness, share of the time, and how long a C4 rings
        'marimba': (np.array([1, 3.93, 9.24, 15.8]), np.array([1, 0.24, 0.07, 0.03]), np.array([1, 0.22, 0.09, 0.05]), [(36, 2.0), (48, 1.35), (60, 0.8), (72, 0.42), (84, 0.2), (96, 0.1)]),
        'vibes': (np.array([1, 3.99, 10.1, 17.2]), np.array([1, 0.13, 0.03, 0.01]), np.array([1, 0.30, 0.08, 0.03]), [(48, 9.0), (60, 7.5), (72, 5.5), (84, 3.6), (96, 2.2)]),
        'bells': (np.array([1, 2.756, 5.404, 8.933]), np.array([1, 0.30, 0.14, 0.05]), np.array([1, 0.45, 0.2, 0.1]), [(72, 3.6), (84, 2.6), (96, 1.7), (108, 1.0)]),
    }

    def __init__(self, kind='marimba', soft=1.0, motor=5.1):
        super().__init__()
        self.kind, self.soft, self.motor = kind, soft, motor
        self.long = self.span = 6.5 if kind != 'marimba' else 2.4

    def whole(self, m, v, k):
        d = dice(f'{self.kind} {m} {k}')
        r, a, u, times = self.KINDS[self.kind]
        f0 = note(m) * cents(dice(f'{self.kind} bar {m}').normal(0, 1.0))
        t = np.interp(m, *zip(*times)) * u
        size = secs(min(self.span, t[0] * 1.05 + 0.1))
        a = a * np.array([1, 0.45 + 1.1 * v, 0.2 + 1.8 * v, 0.1 + 2 * v]) / self.soft ** np.arange(4)
        f = f0 * r * np.concatenate([[1], d.normal(1, 0.004, 3)])
        x = ring(size, f, a, t) + 0.30 * ring(size, f * cents(1.6), a, t * 1.1, 0.7)
        # The head of the mallet.
        h = tone(air(secs(0.06), d), {90: -10, 260: 0, 800: -2, 2200: -10 / self.soft, 6000: -26}) * bump(secs(0.06), 0.005, 0.003, 2.6)
        x[:len(h)] += h * (0.28 if self.kind == 'marimba' else 0.13) * (0.3 + 0.7 * v)
        x *= (1 - np.exp(-np.arange(size) / SR / (0.0008 * self.soft))) * v ** 1.25
        return pan(x, np.clip((m - 66) / 60, -0.4, 0.4))

    def release(self, m):
        return None if self.kind != 'vibes' else 0.30

    def body(self, x):
        if self.kind == 'vibes' and self.motor:
            t = np.arange(x.shape[-1]) / SR
            x = np.stack([x[0] * (1 - 0.16 * (1 + np.sin(TAU * self.motor * t))), x[1] * (1 - 0.16 * (1 + np.sin(TAU * self.motor * t - 0.9)))])
        return tone(x, {60: -10, 160: -1, 500: 0, 2500: 0, 7000: -3, 14000: -14})


class Thumbs(Player):
    """A kalimba: tongues of steel on a small box, played with both thumbs."""

    long = 2.6
    box = wood([(172, 1.0, 0.09), (287, 0.9, 0.07), (451, 0.6, 0.05), (690, 0.5, 0.04)], 120, 200, 4200, 0.06, 0.015, -6.0, 'kalimba box', 0.25)

    def whole(self, m, v, k):
        d, own = dice(f'kalimba {m} {k}'), dice(f'kalimba tongue {m}')
        f0 = note(m) * cents(own.normal(0, 2.0))
        r = np.array([1, own.normal(5.75, 0.25), own.normal(15.6, 0.7)])
        t0 = np.interp(m, [55, 67, 79, 91], [2.6, 2.0, 1.3, 0.8])
        size = secs(self.long)
        x = ring(size, f0 * r, [1, 0.20 * (0.4 + v), 0.05 * v], [t0, 0.16, 0.05]) + ring(size, f0 * cents(2.0), 0.22, t0 * 0.8, 1.0)
        x += ring(size, f0 * 2, 0.05, t0 * 0.4)
        nail = struck(0.06, [f0 * 2.4, 1900, 3300], [0.3, 0.4, 0.25], [0.012, 0.008, 0.005], 0.5, d, 0.4) * 0.35
        x[:len(nail)] += nail * (0.3 + 0.7 * v)
        x *= (1 - np.exp(-np.arange(size) / SR / 0.0007)) * v ** 1.2
        return pan(x, np.clip((m - 74) / 40, -0.35, 0.35))

    def release(self, m):
        return None

    def body(self, x):
        return tone(through(x, self.box), {90: -14, 180: -2, 400: 0, 2000: 0, 6000: -2, 12000: -12})


class Box(Player):
    """A music box: a comb of steel, a cylinder with pins, a wooden bottom. One tongue is broken, see `gap`."""

    long = 4.6
    turns = 2
    box = wood([(233, 0.8, 0.08), (377, 1.0, 0.07), (602, 0.9, 0.05), (948, 0.6, 0.04), (1480, 0.5, 0.03)], 150, 300, 7000, 0.06, 0.012, -7.0, 'music box bottom', 0.25)

    def whole(self, m, v, k):
        d, own = dice(f'box {m} {k}'), dice(f'box tongue {m}')
        # Tuned once, by somebody with a file, ninety years ago.
        f0 = note(m) * cents(own.normal(0, 2.6))
        r = np.array([1, own.normal(6.24, 0.10), own.normal(17.3, 0.3)])
        t0 = np.interp(m, [60, 72, 84, 96, 103], [4.6, 3.4, 2.1, 1.15, 0.8])
        size = secs(self.long)
        x = ring(size, f0 * r, [1, 0.115, 0.03], [t0, 0.24, 0.06])
        x += ring(size, f0 * cents(1.1), 0.18, t0 * 1.15, 1.2) + ring(size, f0 * 2.005, 0.035, t0 * 0.45)
        # The neighbours in the comb are not deaf.
        for q in own.choice([-7, -5, -3, 2, 4, 5, 7], 2, replace=False):
            x += ring(size, note(m + q) * cents(own.normal(0, 2.6)), 0.006, t0 * 0.8, own.uniform(0, TAU)) * np.minimum(1, np.arange(size) / secs(0.06))
        x[:secs(0.05)] += self.pin(d)[:secs(0.05)] * 0.5
        x *= (1 - np.exp(-np.arange(size) / SR / 0.0005)) * v ** 1.1
        return pan(x, np.clip((m - 81) / 50, -0.4, 0.4))

    def pin(self, d):
        """A pin lets go of a tongue."""
        x = struck(0.05, *spread(d, 14, 2300, 11000, -2, 0.008, 0.003), 0.10, d) * 0.5
        return x + struck(0.05, [610, 1480], [0.10, 0.08], [0.012, 0.008], 0.6, d)

    def gap(self, vel):
        """Where a tongue is missing the pin still comes round."""
        self.turn += 1
        d = dice(f'gap {self.turn}')
        x = np.zeros(secs(0.12))
        x[:secs(0.05)] += self.pin(d) * 0.55
        x += struck(0.12, [377, 602, 948, 1910], [0.10, 0.12, 0.10, 0.05], [0.05, 0.035, 0.025, 0.015], 0.8, d, 0.3)
        return pan(x * vel, 0.25)

    def release(self, m):
        return None

    def body(self, x):
        return tone(through(x, self.box), {120: -20, 300: -4, 700: 0, 3000: 0, 8000: 0, 14000: -6})


class Glass(Player):
    """Wine glasses, or a bowl that turns, and wet fingers. Slow to come and slow to go."""

    long = 30.0
    turns = 3

    def __init__(self, rise=0.9, rub_=1.0, trem=0.16):
        super().__init__()
        self.rise, self.rub, self.trem = rise, rub_, trem

    def note(self, m, sec, vel):
        self.turn += 1
        d = dice(f'glass {m} {sec:.2f} {self.turn}')
        after = float(np.interp(m, [48, 72, 96], [2.6, 1.7, 0.9]))
        n = secs(sec + after)
        t = np.arange(n) / SR
        rise = min(self.rise * np.interp(m, [48, 72, 96], [1.3, 1.0, 0.7]), sec * 0.6)
        e = np.clip(t / rise, 0, 1) ** 1.6 * (3 - 2 * np.clip(t / rise, 0, 1)) ** 0.5 / 1.0
        e = np.where(t > sec, 10 ** (-3 * (t - sec) / after / 1.05), e) * np.where(t > sec, 1, 1)
        drift = low(air(n, d), 2.2, 1) * 60
        f0 = note(m) * (1 + 0.0007 * drift) * (1 - 0.0016 * np.exp(-t / rise))
        turn_ = 1 + self.trem * np.sin(TAU * np.cumsum(4.1 + 0.5 * low(air(n, d), 0.7, 1) * 100) / SR + d.uniform(0, 6)) * np.clip(t / (rise * 1.5), 0, 1)

        def amp(s):
            q = np.interp(s, t, e)
            return np.stack([q, 0.45 * q, 0.030 * q ** 1.5, 0.060 * q ** 2, 0.016 * q ** 2, 0.006 * q ** 2], 1)

        x = chorus(n, f0, [1, 1.00075, 2.0, 2.32, 4.25, 6.63], amp, [0, 1, 2, 3, 4, 5]) * turn_
        finger = moving(air(n, d), f0 * 1.0, 24, 'band') * e * 0.10 + band(air(n, d), 1800, 5200, 1) * e ** 2 * 0.0035
        x = (x + finger * self.rub) * vel
        return pan(x, np.clip((m - 70) / 45, -0.5, 0.5) + d.uniform(-0.12, 0.12))

    def body(self, x):
        return tone(x, {80: -6, 200: 0, 3000: 0, 9000: -8})


class Organ(Player):
    """Pipes. `stops`: which ranks are drawn, as (feet, kind, loudness)."""

    long = 30.0
    FEET = {16: -12, 8: 0, 4: 12, 2.67: 19, 2: 24, 1.33: 31, 1: 36}
    KIND = {
        'flute': np.array([1, 0.10, 0.07, 0.02, 0.012]),
        'principal': np.array([1, 0.52, 0.36, 0.21, 0.16, 0.09, 0.07, 0.04, 0.03]),
        'reed': np.array([0.62, 0.86, 1.0, 0.92, 0.78, 0.66, 0.52, 0.43, 0.34, 0.27, 0.21, 0.16, 0.12, 0.09, 0.07, 0.05]),
        'string': np.array([0.8, 1.0, 0.75, 0.62, 0.45, 0.36, 0.25, 0.19, 0.13, 0.10, 0.07]),
    }

    def __init__(self, stops=((8, 'principal', 1.0), (4, 'principal', 0.6), (2, 'principal', 0.3)), chiff=1.0, trem=0.0, slow=0.0):
        """`slow`: seconds in which the wind is let in and out by hand."""
        super().__init__()
        self.stops, self.chiff, self.trem, self.slow = stops, chiff, trem, slow

    def note(self, m, sec, vel):
        self.turn += 1
        d = dice(f'organ {m} {self.turn % 6}')
        after = 0.055 + self.slow
        n = secs(sec + after)
        t = np.arange(n) / SR
        out = np.zeros((2, n))
        for feet, kind, g in self.stops:
            key = m + self.FEET[feet]
            own = dice(f'pipe {feet} {kind} {key}')
            f0 = note(key) * cents(own.normal(0, 1.7))
            h = self.KIND[kind]
            h = h[np.arange(1, len(h) + 1) * f0 < 11000]
            if not len(h):
                continue
            speak = np.interp(key, [36, 60, 96], [0.075, 0.038, 0.014]) * (0.5 if kind == 'reed' else 1)
            wind = 1 + 0.0004 * low(air(n, d), 7, 1) * 60 + (0.0032 * np.sin(TAU * 5.6 * t) * self.trem if self.trem else 0)

            def amp(s, h=h, speak=speak):
                up = 1 - np.exp(-s[:, None] / (speak * (0.35 + 0.65 / np.arange(1, len(h) + 1) ** 0.4)))
                off = np.clip(1 - (s[:, None] - sec) / after, 0, 1)
                return h * up * off * g

            x = chorus(n, f0 * wind, np.arange(1, len(h) + 1), amp, own.uniform(0, TAU, len(h)))
            spit = moving(air(min(n, secs(0.12)), d), min(9000, f0 * 3.1), 2.2, 'band') * bump(min(n, secs(0.12)), speak * 0.5, speak * 0.35, 1.6)
            x[:len(spit)] += spit * 0.35 * self.chiff * g * (0.2 if kind == 'reed' else 1)
            # Pipes stand to the left and to the right by turns.
            add(out, pan(x, (0.55 if key % 2 else -0.55) * (0.4 + 0.6 * abs(key - 60) / 36)))
        if self.trem:
            out *= 1 + 0.10 * self.trem * np.sin(TAU * 5.6 * t - 0.6)
        if self.slow:
            out *= np.sin(0.5 * np.pi * np.clip(t / min(self.slow, sec * 0.6), 0, 1)) ** 2 * np.cos(0.5 * np.pi * np.clip((t - sec) / after, 0, 1)) ** 2
        return out * vel * 0.4

    def body(self, x):
        return tone(x, {30: -2, 70: 0, 300: 0, 2500: 0, 6000: -4, 12000: -16})


# ---------------------------------------------------------------- What has no pitch, or not much of one


class Drums(Player):
    """Everything one hits. Notes are words: `kit.hit('kick', 0.7)`."""

    def __init__(self, name='drums'):
        super().__init__()
        self.name = name

    def hit(self, what, vel):
        v = max(1, round(vel * 5)) / 5
        self.turn = (self.turn + 1) % 4
        key = (what, v, self.turn)
        if key not in self.kept:
            self.kept[key] = np.atleast_2d(getattr(self, what)(v, dice(f'{self.name} {what} {self.turn}'))).astype(np.float32)
        return self.kept[key] * (vel / v)

    def skin(self, d, sec, f0, t60, v, bend=0.10, stick=1.0, pop=0.7):
        """A round skin over a barrel."""
        r = np.array([1, 1.594, 2.136, 2.296, 2.653, 2.918, 3.156, 3.501, 3.6, 4.06])
        a = np.array([1, 0.72, 0.45, 0.42, 0.30, 0.26, 0.2, 0.15, 0.14, 0.1]) * (0.35 + 0.65 * v) ** np.arange(10)
        n = secs(sec)
        s = np.arange(n) / SR
        x = ring(n, f0 * r * d.normal(1, 0.006, 10), a, t60 * np.array([1, 0.7, 0.5, 0.45, 0.4, 0.35, 0.3, 0.25, 0.25, 0.2]), d.uniform(0, 0.6, 10), 1 + bend * v * np.exp(-s / 0.028))
        x += tone(air(n, d), {120: -6, 400: 0, 1400: -3, 4000: -12, 9000: -26}) * fall(n, 0.075, 0.0012) * 0.9 * stick * (0.4 + 0.6 * v)
        x += tone(air(n, d), {60: -6, 160: 0, 420: -6, 1200: -20}) * fall(n, t60 * 0.5, 0.003) * 0.35
        return warm(x * (0.8 + pop * v), 1.0, 0.1)

    def taiko(self, v, d):
        return wide(self.skin(d, 1.5, 63, 0.75, v), d, 0.25, 250) * v ** 1.3

    def taiko_high(self, v, d):
        return wide(self.skin(d, 0.9, 104, 0.38, v, 0.08, 1.3), d, 0.25, 300) * v ** 1.3 * 0.8

    def odaiko(self, v, d):
        """The one that needs a cart."""
        return wide(self.skin(d, 2.6, 41, 1.5, v, 0.14, 0.8) + 0.5 * thump(2.6, 82, 40, 0.7, 0.05), d, 0.25, 200) * v ** 1.3 * 1.15

    def rim(self, v, d):
        x = struck(0.25, [512, 870, 1390, 2240, 3480], [0.6, 0.9, 0.7, 0.4, 0.2], [0.05, 0.04, 0.028, 0.018, 0.01], 0.35, d, 0.3) * 3
        return pan(x * v ** 1.2, 0.3)

    def kick(self, v, d):
        x = self.skin(d, 0.6, 54, 0.24, v, 0.22, 0.5) + 0.7 * thump(0.6, 96, 48, 0.17, 0.02)
        return pan(low(x, 3200), 0) * v ** 1.2 * 0.8

    def brush(self, v, d):
        """A slap with a brush: forty wires that do not arrive together."""
        n = secs(0.42)
        x = np.zeros(n)
        for at in np.abs(d.normal(0, 0.0045, 16)):
            add(x, high(air(secs(0.05), d), 900) * fall(secs(0.05), 0.022, 0.0004), at, 0.28)
        x += tone(air(n, d), {200: -18, 900: -7, 2600: 0, 6500: -1, 11000: -7, 16000: -20}) * fall(n, 0.17, 0.002) * 0.45
        x += ring(n, [186, 279, 402, 566], [0.32, 0.22, 0.14, 0.08], [0.13, 0.10, 0.07, 0.05]) * 0.7
        return pan(tone(x, {150: 0, 1000: 0, 9000: -2, 15000: -14}) * v ** 1.2, 0.08) * 0.8

    def chick(self, v, d):
        """Two cymbals shake hands under the left foot."""
        n = secs(0.16)
        f, a, t = spread(d, 60, 2600, 13500, 0.5, 0.06, 0.03, 0.5)
        x = struck(0.16, f, a * 3, t, 0.12, d, 0.3) + high(air(n, d), 5000) * fall(n, 0.045, 0.002) * 0.35
        x += struck(0.16, [390, 610], [0.2, 0.15], [0.02, 0.015], 1.2, d)
        return pan(low(x, 11500), -0.35) * v ** 1.2 * 0.5

    def ride(self, v, d):
        """A large old cymbal: the point of the stick, and then the sea."""
        n = secs(3.2)
        f, a, t = spread(d, 260, 330, 13000, -1.2, 3.4, 0.7, 0.8)
        x = struck(3.2, f, a * 2.0, t, 0.10, d, 0.2)
        x *= 1 - 0.45 * np.exp(-np.arange(n) / SR / 0.02)
        x += struck(3.2, [2380, 3190, 4470, 5120], [0.5, 0.45, 0.35, 0.25], [0.5, 0.4, 0.3, 0.22], 0.08, d) * 0.8
        return wide(tone(x, {200: -14, 600: -5, 3000: 0, 9000: -5, 14000: -16}), d, 0.4, 500) * v ** 1.2 * 0.42

    def crash(self, v, d):
        n = secs(3.6)
        f, a, t = spread(d, 420, 260, 14500, -0.6, 3.0, 0.9, 0.8)
        x = struck(3.6, f, a * 2.4, t, 0.14, d, 0.3)
        s = np.arange(n) / SR
        x = x * (1 - np.exp(-s / 0.006)) + high(air(n, d), 3500) * (1 - np.exp(-s / 0.012)) * np.exp(-s / 0.35) * 0.30
        return wide(tone(x, {200: -10, 800: -3, 3000: 0, 9000: -3, 15000: -14}), d, 0.5, 400) * v ** 1.2 * 0.5

    def iron(self, v, d):
        """A lamp post is struck: one note of it is a D that nobody has asked for."""
        f = 293.66 * FREE[:7] / FREE[1] * 2
        x = struck(1.9, np.concatenate([f, f * 1.0035]), np.tile([0.35, 0.8, 0.6, 0.45, 0.3, 0.2, 0.1], 2) * 0.6, np.tile([1.5, 1.1, 0.6, 0.35, 0.2, 0.12, 0.08], 2), 0.20, d, 0.3)
        x += struck(1.9, *spread(d, 30, 1800, 10000, -2, 0.09, 0.02), 0.1, d)
        return wide(x, d, 0.3, 700) * v ** 1.2 * 0.7

    def snap(self, v, d):
        """Fingers in a glove."""
        x = np.zeros(secs(0.2))
        for at, g in ((0, 0.4), (0.011, 1.0)):
            add(x, struck(0.1, [1180, 1720, 2650, 3900], [0.5, 0.9, 0.5, 0.25], [0.022, 0.016, 0.010, 0.006], 0.30, d, 0.5) * 3 + band(air(secs(0.1), d), 900, 3800) * fall(secs(0.1), 0.022) * 0.5, at, g)
        return pan(low(x, 5200), -0.12) * v ** 1.1 * 0.7

    def wood_low(self, v, d):
        return pan(struck(0.3, [392, 1010, 1890], [1, 0.4, 0.15], [0.07, 0.03, 0.015], 0.55, d) * 1.6, -0.2) * v

    def wood_high(self, v, d):
        return pan(struck(0.3, [588, 1505, 2790], [1, 0.4, 0.15], [0.06, 0.026, 0.013], 0.45, d) * 1.6, 0.2) * v

    def tock(self, v, d):
        """A metronome: a pendulum in a pyramid of cherry wood."""
        x = struck(0.25, [742, 1385, 2260, 3890], [0.9, 0.7, 0.35, 0.15], [0.045, 0.028, 0.016, 0.008], 0.22, d, 0.2) * 2 + struck(0.25, [241, 397], [0.5, 0.4], [0.06, 0.045], 1.2, d)
        return pan(x, 0) * v

    def tick(self, v, d):
        x = struck(0.2, [1010, 1890, 3120, 4900], [0.9, 0.7, 0.35, 0.15], [0.035, 0.022, 0.012, 0.007], 0.18, d, 0.2) * 2 + struck(0.2, [297, 480], [0.4, 0.3], [0.05, 0.035], 1.0, d)
        return pan(x, 0) * v

    def key(self, v, d):
        """A typewriter: a lever, a letter, the roller behind the paper."""
        f = d.uniform(1450, 2050)
        x = struck(0.14, np.array([1, 1.63, 2.41, 3.7, 5.3]) * f, [0.6, 0.8, 0.5, 0.3, 0.15], [0.016, 0.012, 0.008, 0.005, 0.003], 0.14, d, 0.4) * 2.6
        add(x, struck(0.12, [188, 312, 540, 910], [0.8, 0.8, 0.5, 0.3], [0.04, 0.03, 0.02, 0.012], 0.9, d, 0.3) * 1.6, 0.004)
        add(x, struck(0.05, [f * 0.8, f * 1.9], [0.4, 0.3], [0.008, 0.005], 0.2, d), 0.052, 0.4)
        return pan(x, 0.22) * v

    def space(self, v, d):
        x = struck(0.16, [142, 233, 391, 655, 1090], [1, 0.9, 0.6, 0.4, 0.2], [0.06, 0.045, 0.03, 0.02, 0.012], 1.3, d, 0.3) * 2.4
        add(x, struck(0.08, [1700, 2900], [0.4, 0.2], [0.008, 0.005], 0.2, d), 0.018, 0.6)
        return pan(x, 0.15) * v

    def margin(self, v, d):
        """The little bell at the end of a line: F."""
        f = note(101)
        x = struck(1.8, f * np.array([1, 1.0021, 2.71, 5.1, 7.9]), [0.7, 0.3, 0.3, 0.12, 0.05], [1.5, 1.3, 0.6, 0.2, 0.08], 0.14, d)
        return pan(x, 0.35) * v * 0.8

    def carriage(self, v, d):
        """And back to the beginning: a ratchet, faster and faster, and a stop."""
        x = np.zeros(secs(0.62))
        t, gap = 0.0, 0.019
        while t < 0.34:
            add(x, struck(0.03, [d.normal(2300, 60), 3900, 5600], [0.6, 0.4, 0.2], [0.006, 0.004, 0.003], 0.12, d, 0.4) * 1.6, t, 0.4 + 0.5 * t)
            t += gap
            gap = max(0.0085, gap * 0.965)
        x[:secs(0.36)] += band(air(secs(0.36), d), 900, 5200) * line(secs(0.36), [(0, 0.2), (0.32, 1), (0.36, 0)]) * 0.10
        add(x, struck(0.25, [176, 291, 480, 820, 1450], [1, 0.9, 0.6, 0.4, 0.25], [0.07, 0.05, 0.035, 0.02, 0.012], 1.0, d, 0.3) * 2.4, 0.352)
        p = np.linspace(0.6, -0.35, len(x))
        return np.stack([x * np.sqrt(0.5 - p / 2), x * np.sqrt(0.5 + p / 2)]) * v


def swirl(sec, d, beats, accents):
    """Brushes that go round on a skin. `beats`: the seconds of the beats, `accents`: how strongly each is leaned on."""
    n = secs(sec)
    t = np.arange(n) / SR
    beats = np.asarray(beats)
    i = np.clip(np.searchsorted(beats, t, 'right') - 1, 0, len(beats) - 1)
    span = np.append(np.diff(beats), np.diff(beats)[-1])
    q = np.clip((t - beats[i]) / span[i], 0, 1)
    acc = np.asarray(accents, float)[i]
    # Every beat is half a circle: it swells towards the next one and turns.
    e = 0.10 + 0.62 * np.sin(np.pi * q ** 0.8) ** 1.8 * (0.45 + 0.55 * acc) + 0.60 * acc * np.exp(-((q - 0.05) / 0.09) ** 2)
    x = tone(air(n, d), {150: -20, 500: -11, 1500: -4, 3600: 0, 7000: -2, 11000: -9, 16000: -22})
    grain = low(np.abs(air(n, d)), 240)
    x = x * e * (0.45 + 0.55 * grain / grain.mean())
    x += tone(air(n, d), {100: -10, 190: 0, 320: -5, 700: -18}) * e * 0.10
    p = 0.30 * np.sin(np.pi * np.cumsum(1 / span[i]) / SR)
    return np.stack([x * np.sqrt(0.5 - p / 2), x * np.sqrt(0.5 + p / 2)]) * 0.10
