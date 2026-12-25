"""What every sound here is made of: noise, things that ring, filters, rooms. No recording goes in.

A sound is a numpy array: one row of samples, or two for left and right. Times are seconds, pitches hertz, levels
decibels where the name says `db`. Chance comes from `dice(name)`, so that everything can be made again exactly.
"""
import ctypes
import hashlib
import os
import subprocess
import zlib

import numpy as np
from scipy import signal

SR = 44100
HERE = os.path.dirname(os.path.abspath(__file__))
MADE = os.path.join(HERE, 'made')
TAU = 2 * np.pi


def _kernel():
    src = os.path.join(HERE, 'kernel.c')
    mark = hashlib.md5(open(src, 'rb').read()).hexdigest()[:10]
    lib = os.path.join(MADE, f'kernel-{mark}.so')
    if not os.path.exists(lib):
        os.makedirs(MADE, exist_ok=True)
        subprocess.run([os.environ.get('CC', 'cc'), '-O3', '-march=native', '-ffast-math', '-shared', '-fPIC', src, '-o', lib + '~', '-lm'], check=True)
        os.replace(lib + '~', lib)
    return ctypes.CDLL(lib)


_C = _kernel()
_D, _L = ctypes.c_double, ctypes.c_long


def _p(a, kind=np.float64):
    return np.ascontiguousarray(a, kind).ctypes.data_as(ctypes.c_void_p)


def _all(m, *rows):
    return [np.ascontiguousarray(np.broadcast_to(np.asarray(r, float), (m,)).copy()) for r in rows]


def dice(name):
    return np.random.default_rng(zlib.crc32(str(name).encode()))


def secs(t):
    return max(1, int(round(t * SR)))


def db(x):
    return 10 ** (np.asarray(x) / 20)


def note(m):
    """Hertz of a key of the piano; 69 is A4."""
    return 440 * 2 ** ((np.asarray(m, float) - 69) / 12)


def cents(c):
    return 2 ** (np.asarray(c, float) / 1200)


# ---------------------------------------------------------------- Noise and curves


def air(n, d):
    """White noise at about -10 dB."""
    return d.standard_normal(int(n)) * 0.3


def line(n, points, kind='lin'):
    """A curve through (second, value). `exp` goes evenly for the ear and must not touch zero."""
    t, v = zip(*points)
    x = np.arange(int(n)) / SR
    return np.exp(np.interp(x, t, np.log(np.maximum(v, 1e-6)))) if kind == 'exp' else np.interp(x, t, v)


def fall(n, t60, rise=0.001, hold=0.0):
    """Up within `rise`, then down by 60 dB in `t60`."""
    t = np.arange(int(n)) / SR
    return np.where(t < rise, np.sin(0.5 * np.pi * np.minimum(1, t / max(rise, 1e-9))) ** 2, 10 ** (-3 * np.maximum(0, t - rise - hold) / t60))


def bump(n, at, wide, skew=1.0):
    """A soft hill around the second `at`. `skew` above 1 lets it fall more slowly than it rose."""
    t = np.arange(int(n)) / SR - at
    return np.exp(-0.5 * (t / np.where(t < 0, wide, wide * skew)) ** 2)


def curve_fir(points, taps=2048):
    """A short filter with the loudness given as {hertz: decibels}, without a sound before the sound."""
    f, g = zip(*sorted(points.items()))
    x = np.fft.rfftfreq(taps * 4, 1 / SR)
    want = np.interp(np.log2(np.maximum(x, 5)), np.log2(np.maximum(f, 5)), g) * np.log(10) / 20
    # The least delay that has this loudness: fold the cepstrum.
    c = np.fft.irfft(want)
    m = len(c)
    c[1:m // 2] *= 2
    c[m // 2 + 1:] = 0
    h = np.fft.irfft(np.exp(np.fft.rfft(c)))[:taps]
    return h * np.hanning(taps * 2)[taps:]


def tone(x, points, taps=2048):
    """Bends the loudness of the pitches along a curve {hertz: decibels}."""
    return over(x, lambda y: signal.oaconvolve(y, curve_fir(points, taps))[:len(y)])


def over(x, f):
    """Does something to every row, one after the other, and leaves long things as small as they came."""
    x = np.asarray(x)
    small = x.dtype == np.float32
    if x.ndim == 1:
        y = f(x.astype(float))
        return y.astype(np.float32) if small else y
    out = np.empty(x.shape, np.float32 if small else float)
    for i, r in enumerate(x):
        out[i] = f(r.astype(float))
    return out


def _butter(x, f, kind, order):
    f = np.clip(f, 5, SR * 0.49)
    return over(x, lambda y: signal.sosfilt(signal.butter(order, f, kind, fs=SR, output='sos'), y))


def low(x, f, order=2):
    return _butter(x, f, 'low', order)


def high(x, f, order=2):
    return _butter(x, f, 'high', order)


def band(x, a, b, order=2):
    return _butter(x, (a, b), 'band', order)


def peak(x, f, gain, q=1.0):
    """A hill or a hole of `gain` decibels around `f`."""
    a, w = 10 ** (gain / 40), TAU * f / SR
    al = np.sin(w) / (2 * q)
    b = np.array([1 + al * a, -2 * np.cos(w), 1 - al * a])
    c = np.array([1 + al / a, -2 * np.cos(w), 1 - al / a])
    return over(x, lambda y: signal.lfilter(b / c[0], c / c[0], y))


def moving(x, f, q=0.7, kind='low'):
    """A filter whose corner moves: `f` is a curve with a value for every sample."""
    k = {'low': 0, 'band': 1, 'high': 2}[kind]
    f = np.ascontiguousarray(np.broadcast_to(np.asarray(f, float), (np.shape(x)[-1],)).copy())

    def go(y):
        y = np.ascontiguousarray(y, float).copy()
        _C.sweep(_p(y), _L(len(y)), _D(SR), _p(f), _D(q), k)
        return y

    return over(x, go)


def warm(x, much=1.0, even=0.0):
    """Drives it into something soft, at four times the speed so that nothing folds back. Small sounds pass unchanged."""

    def go(y):
        z = signal.resample_poly(y, 4, 1) * much
        z = np.tanh(z + even) - np.tanh(even)
        return signal.resample_poly(z, 1, 4)[:len(y)] / much

    return over(x, go)


# ---------------------------------------------------------------- Things that ring


def ring(n, f, a, t60, ph=0.0, bend=None):
    """Modes that are struck once. `bend`: a curve of factors, one for every sample, for pitches that glide."""
    f = np.atleast_1d(np.asarray(f, float))
    f, a, t60, ph = _all(len(f), f, a, t60, ph)
    out = np.zeros(int(n))
    b = None if bend is None else _p(keep := np.ascontiguousarray(np.broadcast_to(bend, (int(n),))[::32], float))
    _C.ring(_p(out), _L(len(out)), _D(SR), _L(len(f)), _p(f), _p(a), _p(t60), _p(ph), b)
    return out


def drive(n, f, a, t60, x):
    """The same modes, moved by a force `x` for as long as it lasts."""
    f = np.atleast_1d(np.asarray(f, float))
    f, a, t60 = _all(len(f), f, a, t60)
    out, x = np.zeros(int(n)), np.ascontiguousarray(x, float)
    _C.drive(_p(out), _L(len(out)), _D(SR), _L(len(f)), _p(f), _p(a), _p(t60), _p(x), _L(len(x)))
    return out


def pings(n, at, f, a, t60, d=None):
    """Many tiny damped tones that begin at the seconds `at`."""
    at = np.atleast_1d(np.asarray(at, float))
    f, a, t60 = _all(len(at), f, a, t60)
    ph = np.zeros(len(at)) if d is None else d.uniform(0, TAU, len(at))
    out, s = np.zeros(int(n)), np.ascontiguousarray(np.round(at * SR), np.int64)
    _C.pings(_p(out), _L(len(out)), _D(SR), _L(len(at)), _p(s, np.int64), _p(f), _p(a), _p(t60), _p(ph))
    return out


def chorus(n, f0, ratio, amp, ph=0.0, hop=64):
    """Tones in step with a moving pitch `f0` (one value for every sample). `amp(seconds)` gives a row of loudnesses."""
    f0 = np.broadcast_to(np.asarray(f0, float), (int(n),))
    phase = np.ascontiguousarray(np.cumsum(f0) / SR)
    ratio, ph = _all(len(ratio), ratio, ph)
    hops = len(phase) // hop + 1
    a = np.ascontiguousarray(amp(np.arange(hops) * hop / SR), float)
    out = np.zeros(len(phase))
    _C.chorus(_p(out), _L(len(out)), _p(phase), _L(len(ratio)), _p(ratio), _p(ph), _p(a), _L(hops), _L(hop))
    return out


def follow(x, up=0.002, down=0.05):
    out, x = np.zeros(len(x)), np.ascontiguousarray(x, float)
    _C.follow(_p(x), _p(out), _L(len(x)), _D(SR), _D(up), _D(down))
    return out


def tape(x, speed):
    """Plays `x` at a speed that may change with every sample: 1 is as it was, 0.5 an octave lower and twice as long."""
    at = np.ascontiguousarray(np.cumsum(speed) - speed[0], float)
    out, x = np.zeros(len(at)), np.ascontiguousarray(x, float)
    _C.tape(_p(x), _L(len(x)), _p(at), _p(out), _L(len(at)))
    return out


def throat(n, f0, loud, form, open=0.6, seed=1):
    """A voice, see kernel.c. `form`: a row of sixteen numbers for every 32 samples."""
    f0, loud = (np.ascontiguousarray(np.broadcast_to(np.asarray(v, float), (int(n),)).copy()) for v in (f0, loud))
    out, form = np.zeros(int(n)), np.ascontiguousarray(form, float)
    _C.throat(_p(out), _L(len(out)), _D(SR), _p(f0), _p(loud), _D(open), _p(form), ctypes.c_uint(seed))
    return out


def scatter(d, rate, sec, least=0.0):
    """Moments that come by chance, `rate` a second on average; a function of the second or a number."""
    top = max(rate(t) for t in np.linspace(0, sec, 200)) if callable(rate) else rate
    at, t = [], 0.0
    while top > 0:
        t += max(least, d.exponential(1 / top))
        if t >= sec:
            break
        if not callable(rate) or d.random() * top < rate(t):
            at.append(t)
    return np.array(at)


# ---------------------------------------------------------------- Putting together


def add(out, x, at=0.0, gain=1.0):
    """Lays `x` into `out` from the second `at` on, and says how much of it was lost at the end."""
    i, x = int(round(at * SR)), np.asarray(x, float)
    if out.ndim == 2 and x.ndim == 1:
        x = np.stack([x, x])
    if i < 0:
        x, i = x[..., -i:], 0
    k = min(x.shape[-1], out.shape[-1] - i)
    if k > 0:
        out[..., i:i + k] += x[..., :k] * gain
    return out


def mix(sec, *parts):
    """Parts are (second, gain in dB, sound) or (second, gain, sound, place from -1 to 1)."""
    two = any(np.ndim(p[2]) == 2 or len(p) > 3 for p in parts)
    out = np.zeros((2, secs(sec)) if two else secs(sec))
    for p in parts:
        x = pan(p[2], p[3]) if len(p) > 3 else p[2]
        add(out, x, p[0], db(p[1]))
    return out


def pan(x, p):
    """Left -1, right 1, equally loud everywhere. Something that has two sides already is leaned."""
    a = (np.clip(p, -1, 1) + 1) * np.pi / 4
    l, r = np.cos(a), np.sin(a)
    return np.stack([x * l, x * r]) if np.ndim(x) == 1 else np.stack([x[0] * l, x[1] * r]) * np.sqrt(2)


def wide(x, d, much=0.5, f=500):
    """Gives a sound of one row two sides above `f`, without a comb when both are added again."""
    n = 1024
    a, b = (np.fft.irfft(np.exp(1j * TAU * d.random(n // 2 + 1) * much * 0.5 * np.clip(np.log2(np.maximum(np.fft.rfftfreq(n, 1 / SR), 1) / f), 0, 1))) for _ in range(2))
    w = np.roll(np.hanning(n), 0)
    fir = [np.roll(h, n // 2) * w for h in (a, b)]
    return np.stack([signal.oaconvolve(x, h)[n // 2:n // 2 + len(x)] for h in fir])


def ends(x, up=0.0, down=0.01):
    """No click at either end."""
    x = np.array(x, float)
    n = x.shape[-1]
    if up > 0:
        k = min(n, secs(up))
        x[..., :k] *= np.sin(0.5 * np.pi * np.arange(k) / k) ** 2
    if down > 0:
        k = min(n, secs(down))
        x[..., n - k:] *= np.cos(0.5 * np.pi * np.arange(k) / k) ** 2
    return x


def top(x, to=1.0):
    """The highest point at `to`."""
    return x * (to / (np.abs(x).max() + 1e-12))


def back(x):
    return x[..., ::-1]


def longer(x, sec):
    """Silence behind it."""
    n = secs(sec) - x.shape[-1]
    return x if n <= 0 else np.concatenate([x, np.zeros(x.shape[:-1] + (n,))], axis=-1)


# ---------------------------------------------------------------- Rooms

_OCT = [125, 250, 500, 1000, 2000, 4000, 8000]


def _split(n):
    """Soft walls between the octaves; the parts add up to the whole."""
    x = np.log2(np.maximum(np.fft.rfftfreq(n, 1 / SR), 1) / _OCT[0])
    k = np.clip(x, 0, len(_OCT) - 1)
    return [np.where(np.abs(k - i) < 1, 0.5 + 0.5 * np.cos(np.pi * np.clip(k - i, -1, 1)), 0) for i in range(len(_OCT))]


_rooms = {}


def room(size, t60, source, ear, apart=0.34, mingle=0.03, seed=1, rough=1.0):
    """How a room answers a clap, left and right, without the clap itself. `size` and places in metres (width, height,
    length), `t60` for the octaves from 125 Hz to 8 kHz. The first echoes come from mirrored rooms, the rest is a cloud."""
    key = repr((size, t60, source, ear, apart, mingle, seed, rough))
    if key in _rooms:
        return _rooms[key]
    d = np.random.default_rng(seed)
    n = secs(max(t60) * 1.05)
    size, source, ear, t60 = (np.array(v, float) for v in (size, source, ear, t60))
    vol, wall = size.prod(), 2 * (size[0] * size[1] + size[1] * size[2] + size[0] * size[2])
    keep = np.exp(-0.161 * vol / (wall * t60) / 2)
    sharp = [np.zeros((len(_OCT), n + 64)) for _ in range(2)]
    reach = 5
    line0 = np.linalg.norm(source - ear)
    for i in range(-reach, reach + 1):
        for j in range(-reach, reach + 1):
            for k in range(-reach, reach + 1):
                turns = abs(i) + abs(j) + abs(k)
                if turns == 0 or turns > 7:
                    continue
                img = np.array([(m * s + (p if m % 2 == 0 else s - p)) for m, s, p in zip((i, j, k), size, source)])
                img = img + d.normal(0, 0.05 * rough * turns, 3)
                way = img - ear
                for c, side in enumerate((-1, 1)):
                    r = np.linalg.norm(way - np.array([side * apart / 2, 0, 0]))
                    t = (r - line0) / 343 * SR
                    if t < 1 or t > 0.11 * SR:
                        continue
                    lean = 1 + 0.35 * side * way[0] / (np.linalg.norm(way) + 1e-6)
                    g = line0 / r * lean * keep ** turns * (1 if d.random() > 0.0 else -1)
                    a = int(t)
                    sharp[c][:, a] += g * (1 - t + a)
                    sharp[c][:, a + 1] += g * (t - a)
    m = 1 << int(np.ceil(np.log2(n + 64 + 2048)))
    parts = _split(m)
    t = np.arange(n) / SR
    start = np.clip(t / mingle, 0, 1) ** 1.5
    out = np.zeros((2, n))
    both = d.standard_normal(n)
    own = [d.standard_normal(n) for _ in range(2)]
    # How loud the cloud is where it takes over from the mirrors.
    q = 4 * np.pi * vol / 343
    cloud = line0 * np.sqrt(4 * np.pi / vol * 343 / SR)
    for c in range(2):
        spec = np.zeros(m // 2 + 1, complex)
        for b, part in enumerate(parts):
            same = [0.8, 0.6, 0.35, 0.15, 0.05, 0, 0][b]
            haze = (same * both + np.sqrt(1 - same ** 2) * own[c]) * 10 ** (-3 * t / t60[b]) * start * cloud
            spec += np.fft.rfft(sharp[c][b][:n] * np.clip(1.4 - t / (mingle * 2.5), 0, 1) + haze, m) * part
        out[c] = np.fft.irfft(spec, m)[:n]
    out *= 1 / np.sqrt((out ** 2).sum() / 2)
    _rooms[key] = out = ends(out, 0, 0.05 * max(t60))
    return out


def within(x, r, gain=-12.0, dry=0.0, tail=None):
    """The sound and what the room says to it. `gain` is how loud the answer is as a whole."""
    x = np.asarray(x)
    n = x.shape[-1] + (r.shape[-1] if tail is None else secs(tail))
    out = np.zeros((2, n), np.float32 if x.dtype == np.float32 else float)
    for c in range(2):
        y = x[c].astype(float) if x.ndim == 2 else x * np.sqrt(0.5)
        wet = signal.oaconvolve(y, r[c])[:n]
        out[c, :len(wet)] = wet * db(gain)
        out[c, :len(y)] += y * db(dry)
    return out


def studio():
    """A small room with wood and a carpet: where the music of the day is played."""
    return room((5.2, 3.1, 7.4), (0.42, 0.44, 0.40, 0.36, 0.33, 0.29, 0.22), (1.9, 1.2, 2.2), (2.9, 1.5, 4.8), seed=11)


def salon():
    """A larger one with a wooden floor and high windows."""
    return room((11, 5.4, 17), (1.5, 1.45, 1.35, 1.25, 1.1, 0.85, 0.55), (4.6, 1.3, 5), (6.1, 1.8, 10.5), mingle=0.045, seed=12)


def church():
    return room((19, 17, 46), (3.6, 3.5, 3.3, 3.0, 2.5, 1.7, 0.9), (8, 4, 12), (10.5, 2.5, 26), mingle=0.09, seed=13)


def office():
    """Low ceiling, carpet, a lot of paper."""
    return room((14, 2.7, 24), (0.62, 0.55, 0.45, 0.40, 0.36, 0.31, 0.23), (6, 1.0, 9), (7.4, 1.5, 11.2), mingle=0.03, seed=14)


def cabin():
    """The inside of a tram."""
    return room((2.4, 2.3, 13), (0.34, 0.30, 0.27, 0.25, 0.23, 0.2, 0.15), (0.9, 1.4, 5), (1.5, 1.5, 6.6), mingle=0.018, seed=15)


def stairs():
    return room((3.1, 21, 5.6), (2.9, 2.9, 2.8, 2.5, 2.1, 1.5, 0.8), (1.0, 8, 2), (2.0, 9.5, 3.6), mingle=0.05, seed=16)


def halls():
    """The Archive: shelves like streets, far below."""
    return room((28, 15, 70), (4.6, 4.5, 4.2, 3.6, 2.8, 1.8, 0.9), (12, 2, 30), (15, 2, 41), mingle=0.12, seed=17)


def land():
    """Open land: hardly any echo, and what there is comes from far away."""
    r = room((70, 60, 160), (2.6, 2.4, 2.1, 1.7, 1.2, 0.7, 0.35), (30, 2, 60), (39, 2, 84), mingle=0.35, seed=18, rough=4.0)
    return r


# ---------------------------------------------------------------- Files


def encode(x, kbps=None, vbr=None, rate=None):
    """The bytes of an mp3."""
    x = np.atleast_2d(np.asarray(x, np.float32))
    how = ['-b:a', f'{kbps}k'] if kbps else ['-q:a', str(vbr if vbr is not None else 5)]
    cmd = ['ffmpeg', '-v', 'error', '-f', 'f32le', '-ac', str(len(x)), '-ar', str(SR), '-i', '-', *(['-ar', str(rate)] if rate else []), '-c:a', 'libmp3lame', *how,
           '-map_metadata', '-1', '-id3v2_version', '0', '-f', 'mp3', '-']
    return subprocess.run(cmd, input=x.T.tobytes(), capture_output=True, check=True).stdout


def decode(data, channels=2):
    """The other way, from bytes or from a path."""
    raw = isinstance(data, bytes)
    cmd = ['ffmpeg', '-v', 'error', '-i', '-' if raw else data, '-f', 'f32le', '-ac', str(channels), '-ar', str(SR), '-']
    out = subprocess.run(cmd, input=data if raw else None, capture_output=True, check=True).stdout
    return np.frombuffer(out, np.float32).reshape(-1, channels).T.astype(float)
