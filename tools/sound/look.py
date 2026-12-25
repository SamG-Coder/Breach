"""Draws effects, beside the recordings they have to stand next to:  python3 look.py out.png parry parry_letter old:parry ..."""
import json
import os
import sys

import numpy as np

import ear
import effects
from kit import HERE, db, decode, dice

AUDIO = os.path.join(HERE, '../../web/audio/')


def made(name, k=0):
    e = effects.ALL[name]
    x = np.atleast_2d(e.make(dice(f'{name} {k}'), k))
    return x if e.level is None else x * db(e.level - ear.loudest(x))


def old(name, k=0):
    index = json.load(open(AUDIO + 'index.json'))
    at, n = index['fx'][name][k][:2]
    with open(AUDIO + 'fx.bin', 'rb') as f:
        f.seek(at)
        return decode(f.read(n))


def get(word):
    """`parry`, `parry.2` for the third take, `old:parry.1` for what lies in the pack."""
    from_pack = word.startswith('old:')
    name, _, k = word.removeprefix('old:').partition('.')
    return (old if from_pack else made)(name, int(k or 0))


if __name__ == '__main__':
    effects.load()
    out, *words = sys.argv[1:]
    how = {w.split('=')[0]: float(w.split('=')[1]) for w in words if '=' in w}
    names = []
    for w in words:
        if '=' not in w:
            names += [f'{w[:-2]}.{k}' for k in range(effects.ALL[w[:-2]].takes)] if w.endswith('.*') else [w]
    items = [(n, get(n)) for n in names]
    ear.sheet(items, out, int(how.get('across', 5)), int(how.get('w', 300)), int(how.get('h', 150)), how.get('sec'), bool(how.get('same')))
    for n, x in items:
        print(f'{n:16s} {np.shape(x)[-1] / 44100:5.2f} s  {ear.loudest(x):6.1f} dB  top {ear.crest(x):6.1f}  middle {ear.centre(x):6.0f} Hz  octaves', *[f'{o:4.0f}' for o in ear.octaves(x)])
