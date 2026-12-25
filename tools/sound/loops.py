"""Finds out where a finished recording can run into itself without anybody noticing, and cuts it there without packing it anew:

    python3 tools/sound/loops.py battle 40 60      a loop of between 40 and 60 seconds

A place is good if the five seconds after it sound like the five seconds after another one. The pieces of the previous game
go through this once; what comes out lies in made/music and is packed by make.py.
"""
import json
import os
import subprocess
import sys

import numpy as np
from scipy import signal

import ear
from kit import HERE, MADE, SR, decode, secs

AUDIO = os.path.join(HERE, '../../web/audio/')
FRAME = 1152 / SR


def eyes(x, hop=1024):
    """What an ear would compare: forty bands, twenty-one times in half a second."""
    f, t, z = signal.stft(x, SR, nperseg=4096, noverlap=4096 - hop, boundary=None, padded=False)
    edges = np.geomspace(55, 9000, 41)
    m = np.log1p(60 * np.abs(z))
    y = np.stack([m[(f >= a) & (f < max(b, a + 12))].mean(0) for a, b in zip(edges[:-1], edges[1:])], 1)
    y -= y.mean(0)
    return (y / (np.linalg.norm(y, axis=1, keepdims=True) + 1e-9)).astype(np.float32), hop / SR


def find(x, lo, hi, window=5.0, first=0.0):
    v, dt = eyes(x.mean(0))
    w = int(window / dt)
    best = (-9, 0, 0)
    for lag in range(int(lo / dt), int(hi / dt)):
        if len(v) - lag < w + 40:
            break
        s = np.concatenate([[0], np.cumsum((v[:-lag] * v[lag:]).sum(1))])
        like = (s[w:] - s[:-w]) / w
        i0 = int(first / dt)
        like = like[i0:max(i0 + 1, len(v) - lag - w - int(1.5 / dt))]
        if not len(like):
            continue
        i = int(np.argmax(like))
        score = like[i] + 0.0006 * lag * dt
        if score > best[0]:
            best = (score, (i + i0) * dt, lag * dt, like[i])
    _, a, long, like = best
    # To the sample: slide one over the other.
    m = x.mean(0)
    p, q, r = secs(a + 0.4), secs(a + long + 0.4), secs(0.06)
    u = m[p:p + secs(1.6)]
    c = signal.correlate(m[q - r:q + secs(1.6) + r], u, 'valid')
    e = np.sqrt(np.convolve(m[q - r:q + secs(1.6) + r] ** 2, np.ones(len(u)), 'valid') * (u ** 2).sum()) + 1e-9
    k = int(np.argmax(c / e))
    return a, long + (k - r) / SR, float(like), float((c / e)[k])


def pulse(x, lo, hi):
    """Seconds between beats, and where the first of them is."""
    t, o = ear.onsets(x, 256, 1024)
    dt = t[1] - t[0]
    o = o - np.convolve(o, np.ones(int(0.5 / dt)) / int(0.5 / dt), 'same')
    o = np.maximum(0, o)
    best = (0, 0, 0)
    for bpm in np.arange(lo, hi, 0.02):
        b = 60 / bpm
        z = np.exp(-2j * np.pi * t / b) @ o
        if abs(z) > best[0]:
            best = (abs(z), b, (-np.angle(z) / (2 * np.pi) * b) % b)
    return best[1], best[2]


def cut(name, lo, hi, bpm=None, per=4, first=0.0, lap=0.35):
    src = AUDIO + f'music-{name}.mp3'
    x = decode(src).astype(np.float32)
    a, long, like, same = find(x, lo, hi, first=first)
    start = max(0, int(a / FRAME) - 6)
    out = os.path.join(MADE, 'music', f'old-{name}.mp3')
    subprocess.run(['ffmpeg', '-y', '-v', 'error', '-ss', f'{start * FRAME:.6f}', '-i', src, '-t', f'{a + long + lap + 0.12 - start * FRAME:.4f}', '-c', 'copy', '-write_xing', '0', '-id3v2_version', '0', '-map_metadata', '-1', out],
                   check=True)
    y = decode(out).astype(np.float32)
    # Where the beginning of the loop has got to.
    p = secs(a + 0.3)
    u = x.mean(0)[p:p + secs(1.0)]
    c = signal.correlate(y.mean(0)[:secs(2.0)], u, 'valid')
    lead = int(np.argmax(c)) / SR - 0.3
    info = {'long': round(long, 5), 'lap': lap, 'lead': round(lead, 5), 'bar': 0, 'beat': 0}
    beat = 0
    if bpm:
        beat, at = pulse(x, bpm - 2, bpm + 2)
        info['beat'] = round(beat, 5)
        info['bar'] = round(beat * per, 5)
        info['off'] = round((at - a) % beat, 4)
    json.dump(info, open(os.path.join(MADE, 'music', f'old-{name}.json'), 'w'))
    print(f'{name}: from {a:.2f} s for {long:.3f} s, alike {like:.3f}, in step {same:.2f}, lead {lead * 1000:.1f} ms, beat {beat:.4f} s ({60 / beat if beat else 0:.2f}), {long / beat if beat else 0:.2f} beats, {os.path.getsize(out) / 1e6:.2f} MB')
    return info


if __name__ == '__main__':
    n, lo, hi, *rest = sys.argv[1:]
    cut(n, float(lo), float(hi), *(float(r) for r in rest))
