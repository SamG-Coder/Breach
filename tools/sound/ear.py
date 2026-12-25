"""Nobody here can listen, so everything is measured, and drawn, and looked at."""
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import signal

from kit import SR, over


def loudest(x, window=1 / 12):
    """The loudest twelfth of a second, roughly as an ear weighs it, in decibels: how effects are levelled."""
    x = np.atleast_2d(x)
    kh, ks = 1 - np.exp(-2 * np.pi * 62 / SR), 1 - np.exp(-2 * np.pi * 1500 / SR)
    total = 0
    for y in x:
        h = y - signal.lfilter([kh], [1, kh - 1], y)
        o = h + (h - signal.lfilter([ks], [1, ks - 1], h)) * 0.55
        total = total + o * o
    n = min(len(total), round(SR * window))
    c = np.concatenate([[0], np.cumsum(total)])
    return 10 * np.log10((c[n:] - c[:-n]).max() / (n * len(x)) + 1e-12)


def _weigh(x):
    """The weighting of ITU-R BS.1770 at 44.1 kHz."""
    a = signal.lfilter([1.5308412300498355, -2.6509799951536985, 1.1690790799210682], [1, -1.6636551132560204, 0.7125954280732254], x)
    return signal.lfilter([1, -2, 1], [1, -1.9891696736297957, 0.9891990357870394], a)


def lufs(x, momentary=False):
    """How loud a piece is as a whole, with its quiet moments left out as the norm wants it."""
    x = np.atleast_2d(x)
    n, h = int(0.4 * SR), int(0.1 * SR)
    p = sum(over(y, _weigh) ** 2 for y in (x if len(x) == 2 else [x[0], x[0]]))
    c = np.concatenate([[0], np.cumsum(p)])
    i = np.arange(0, max(1, len(p) - n), h)
    z = (c[np.minimum(i + n, len(p))] - c[i]) / n
    l = -0.691 + 10 * np.log10(z + 1e-12)
    if momentary:
        return l
    k = z[l > -70]
    if not len(k):
        return -99.0
    g = -0.691 + 10 * np.log10(k.mean()) - 10
    return float(-0.691 + 10 * np.log10(z[l > max(-70, g)].mean()))


def crest(x):
    return 20 * np.log10(np.abs(x).max() + 1e-9)


def centre(x):
    """Where the middle of the spectrum lies."""
    x = np.atleast_2d(x).mean(0)
    s = np.abs(np.fft.rfft(x)) ** 2
    return float((s * np.fft.rfftfreq(len(x), 1 / SR)).sum() / (s.sum() + 1e-20))


def octaves(x, of=(63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000)):
    """Loudness in every octave, in decibels under the whole."""
    x = np.atleast_2d(x)
    s = sum(np.abs(np.fft.rfft(y)) ** 2 for y in x)
    f = np.fft.rfftfreq(x.shape[-1], 1 / SR)
    return np.array([10 * np.log10(s[(f >= c / 2 ** 0.5) & (f < c * 2 ** 0.5)].sum() / s.sum() + 1e-12) for c in of])


def pitch(x, near, wide=0.06):
    """The exact pitch of the strongest partial near `near`."""
    x = np.atleast_2d(x).mean(0)
    n = max(len(x), SR) * 4
    s = np.abs(np.fft.rfft(x * np.hanning(len(x)), n))
    a, b = (int(near * k * n / SR) for k in (1 - wide, 1 + wide))
    i = a + int(np.argmax(s[a:b + 1]))
    u, v, w = np.log(s[i - 1:i + 2] + 1e-20)
    return (i + 0.5 * (u - w) / (u - 2 * v + w)) * SR / n


def onsets(x, hop=128, size=1024):
    """How much new sound comes in, moment by moment, and the seconds that belong to it."""
    x = np.atleast_2d(x).mean(0)
    f, t, z = signal.stft(x, SR, nperseg=size, noverlap=size - hop, padded=False, boundary=None)
    m = np.log1p(200 * np.abs(z))
    return t[1:], np.maximum(0, np.diff(m, axis=1)).sum(0)


# ---------------------------------------------------------------- Pictures

_MAP = np.array([(11, 12, 24), (38, 24, 74), (92, 30, 110), (164, 44, 96), (226, 84, 58), (250, 160, 48), (252, 236, 150)], float)


def _font(size):
    for p in ('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',):
        try:
            return ImageFont.truetype(p, size)
        except OSError:
            pass
    return ImageFont.load_default()


def picture(x, w=300, h=150, deep=78, lo=40, hi=20000, sec=None):
    """Time to the right, pitch upwards (evenly for the ear), loudness as heat."""
    x = np.atleast_2d(x).mean(0)
    if sec:
        x = np.pad(x, (0, max(0, int(sec * SR) - len(x))))[:int(sec * SR)]
    rows = np.geomspace(lo, hi, h)[::-1]
    out = np.zeros((h, w))
    # Long windows for the low notes, short ones for the high.
    for size, a, b in ((8192, 0, 260), (2048, 260, 2000), (512, 2000, 1e9)):
        hop = max(1, len(x) // w)
        y = np.pad(x, (size // 2, size))
        i = np.clip((np.arange(w) + 0.5) * len(x) / w, 0, len(x) - 1).astype(int)
        s = np.zeros((w, size // 2 + 1))
        for shift in np.linspace(-hop / 2, hop / 2, 3).astype(int):
            j = np.clip(i + shift, 0, len(y) - size)
            s = np.maximum(s, np.abs(np.fft.rfft(y[j[:, None] + np.arange(size)] * np.hanning(size), axis=1)) * 4 / size)
        f = np.fft.rfftfreq(size, 1 / SR)
        for r, c in enumerate(rows):
            if a <= c < b:
                k = c * (hi / lo) ** (0.5 / h)
                m = (f >= c * c / k) & (f <= k)
                out[r] = s[:, m].max(1) if m.any() else s[:, min(len(f) - 1, int(round(c * size / SR)))]
    v = np.clip((20 * np.log10(out + 1e-9) + deep) / deep, 0, 1) * (len(_MAP) - 1)
    i = np.minimum(v.astype(int), len(_MAP) - 2)
    return (_MAP[i] + (_MAP[i + 1] - _MAP[i]) * (v - i)[..., None]).astype(np.uint8)


def sheet(items, path, across=5, w=300, h=150, sec=None, same=False, level=True, waves=True):
    """Many pictures with their names underneath. `items`: (name, sound). `same`: all with the same length of time."""
    small, tiny = _font(12), _font(10)
    wave = 34 if waves else 0
    rows = (len(items) + across - 1) // across
    img = Image.new('RGB', (across * (w + 8) + 8, rows * (h + wave + 34) + 8), (244, 237, 224))
    g = ImageDraw.Draw(img)
    long = max(np.shape(x)[-1] for _, x in items) / SR if same else None
    for k, (name, x) in enumerate(items):
        x = np.atleast_2d(np.asarray(x, float))
        px, py = 8 + (k % across) * (w + 8), 8 + (k // across) * (h + wave + 34)
        t = sec or long or x.shape[-1] / SR
        img.paste(Image.fromarray(picture(x / (np.abs(x).max() + 1e-9) * 0.7 if level else x, w, h, sec=t)), (px, py))
        for f in (100, 1000, 10000):
            y = py + int(h * (1 - np.log(f / 40) / np.log(500)))
            g.line([(px, y), (px + 4, y)], fill=(255, 255, 255))
        if waves:
            m = np.pad(np.abs(x).max(0), (0, max(0, int(t * SR) - x.shape[-1])))[:int(t * SR)]
            e = [m[int(i * len(m) / w):max(int(i * len(m) / w) + 1, int((i + 1) * len(m) / w))].max() for i in range(w)]
            z = max(e) + 1e-9
            for i, v in enumerate(e):
                q = max(0, 1 + 20 * np.log10(v / z + 1e-9) / 60)
                g.line([(px + i, py + h + wave), (px + i, py + h + wave - int(q * (wave - 2)))], fill=(20, 21, 31))
        g.text((px, py + h + wave + 2), name, fill=(20, 21, 31), font=small)
        g.text((px, py + h + wave + 17), f'{x.shape[-1] / SR:.2f} s  {loudest(x):.0f} dB  top {crest(x):.0f}  middle {centre(x):.0f} Hz', fill=(110, 90, 80), font=tiny)
    img.save(path)
