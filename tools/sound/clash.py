"""Reads what has been written and looks for notes that rub: half a step, or an octave and a half step, between two parts for longer
than half a beat. Some are meant; the rest are slips of the pen.   python3 tools/sound/clash.py tram"""
import sys

import band
import pieces
import score

NAMES = 'C C# D Eb E F F# G Ab A Bb B'.split()


def name(k):
    return f'{NAMES[k % 12]}{k // 12 - 1}'


def rubs(p, least=0.5):
    ev = sorted((b, b + h, k, q.name, v) for q in p.parts for b, h, k, v, _ in q.events if not isinstance(k, str) and h >= 0.3)
    out = {}
    for i, (a, b, k, n, v) in enumerate(ev):
        for c, d, m, o, w in ev[i + 1:]:
            if c >= b:
                break
            both = min(b, d) - max(a, c)
            if abs(k - m) in (1, 13) and both >= least and (n, k) != (o, m):
                out.setdefault((int(max(a, c) // p.meter) + 1), []).append((round(max(a, c) % p.meter + 1, 2), f'{n} {name(k)}', f'{o} {name(m)}', round(both, 2)))
    return out


if __name__ == '__main__':
    # Only the notes: nobody plays.
    score.Piece.lay = lambda *a, **k: None
    for part in ('swirl',):
        setattr(band, part, lambda *a, **k: __import__('numpy').zeros((2, 10)))
    ms = pieces.load()
    import pieces.day
    import pieces.raid
    import pieces.waltz

    for m in (pieces.day, pieces.waltz):
        m.swirl = band.swirl
    pieces.raid.breathing = lambda *a, **k: None
    for n in sys.argv[1:] or ms:
        r = rubs(ms[n].make())
        print(n, 'rubs in', len(r), 'bars')
        for bar in sorted(r):
            print('  ', bar, '; '.join(f'{b}: {x} / {y} for {l}' for b, x, y, l in r[bar][:4]))
