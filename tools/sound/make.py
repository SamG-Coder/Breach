"""Makes the sounds and packs them for the page:

    python3 tools/sound/make.py fx [names or files]      renders effects into made/fx (all of them take three minutes)
    python3 tools/sound/make.py beds [names]             the surroundings
    python3 tools/sound/make.py music [names]            the pieces (a minute or two each)
    python3 tools/sound/make.py pack                     puts everything into web/audio
    python3 tools/sound/make.py list                     writes the tables of docs/SOUND.md

What was there before (kept.txt, and the pieces in OLD) is taken out of web/audio and put back as it is.
"""
import json
import os
import sys
import time

import numpy as np

import ear
from kit import HERE, MADE, SR, db, decode, dice, encode, ends, over, secs

AUDIO = os.path.join(HERE, '../../web/audio/')
DOCS = os.path.join(HERE, '../../docs/SOUND.md')
for d in ('fx', 'loop', 'music'):
    os.makedirs(os.path.join(MADE, d), exist_ok=True)


def bend(x):
    """Whatever would be cut off is bent instead."""
    a = np.abs(x)
    return np.where(a < 0.7, x, np.sign(x) * (0.7 + 0.25 * np.tanh((a - 0.7) / 0.25)))


#: What fills the whole picture keeps its two sides. Everything else has a place in the world and gets its side from there.
WIDE = set("""stamp_sky breach call_open call_close entry relieved home served lamps_out marches_fold tram_wake dive logoff door_split dogear_undone unfold_great
    unmade crowd_hush crowd crowd_far cheer overtime_on overtime_end thunder power_out held_breath heart clock_full level settled caption system tallow cranes vow vow_kept cart
    letter1 letter2 letter3 letter4 letter5 crease1 crease2 crease3 crease4 crease5 page shutter desk_falls tram_stop tram_door registrar crack_sky title_day visor_on""".split())


def kept():
    rows = [l.rstrip('\n').split('|') for l in open(os.path.join(HERE, 'kept.txt')) if l.strip() and l[0] != '#']
    return {r[0]: r[1:] for r in rows}


# ---------------------------------------------------------------- Effects


def small(name, x):
    """An effect as bytes. What is only ever hummed or plucked needs fewer of them than steel."""
    if name.startswith('hal_hum'):
        return encode(x, kbps=40, rate=22050)
    return encode(x, vbr=7 if name.startswith('tine') else 6)


def effects_(names):
    import effects

    for f in os.listdir(os.path.join(MADE, 'fx')) if not names else ():
        os.remove(os.path.join(MADE, 'fx', f))

    todo = [e for e in effects.load().values() if not names or e.name in names or e.make.__module__.split('.')[-1] in names]
    t = time.time()
    for e in todo:
        for k in range(e.takes):
            x = np.atleast_2d(e.make(dice(f'{e.name} {k}'), k))
            if e.level is not None:
                x = x * db(e.level - ear.loudest(x))
            else:
                x = x * 0.55
            # Nothing before the sound, and nothing after it that nobody hears.
            m = np.abs(x).max(0)
            last = np.flatnonzero(m > m.max() * 10 ** (-56 / 20))[-1]
            x = ends(bend(x[:, :min(x.shape[1], last + secs(0.03))]), 0, 0.02)
            if e.name not in WIDE and x.shape[0] == 2:
                x = x.mean(0, keepdims=True)
                x = x if e.level is None else x * db(min(3, e.level - ear.loudest(x)))
            np.save(os.path.join(MADE, 'fx', f'{e.name}.{k}.npy'), (np.clip(x, -1, 1) * 32767).astype(np.int16))
            open(os.path.join(MADE, 'fx', f'{e.name}.{k}.mp3'), 'wb').write(small(e.name, x))
    print(f'{sum(e.takes for e in todo)} takes of {len(todo)} effects in {time.time() - t:.0f} s')


# ---------------------------------------------------------------- Surroundings


def beds_(names):
    import beds

    for n, (make, level, use, sec) in beds.ALL.items():
        if names and n not in names:
            continue
        x = make(dice(f'bed {n}'), sec)
        x = bend(x * db(level - ear.lufs(x)))
        open(os.path.join(MADE, 'loop', f'{n}.mp3'), 'wb').write(encode(x, vbr=6))
        print(f'{n}: {ear.lufs(x):.1f} LUFS, {os.path.getsize(os.path.join(MADE, "loop", n + ".mp3")) / 1000:.0f} kB')


# ---------------------------------------------------------------- Music


def music_(names):
    import hear
    import pieces

    for n, m in pieces.load().items():
        if names and n not in names:
            continue
        m, p, layers, took = hear.render(n, False)
        np.save(os.path.join(MADE, 'music', f'{n}.npy'), (np.clip(layers, -1, 1) * 32767).astype(np.int16))
        beat = 60 / p.tempo
        info = {'long': round(p.length, 4), 'n': p.size, 'bar': round(beat * p.meter, 5) if p.steady else 0, 'beat': round(beat, 5) if p.steady else 0}
        if len(layers) > 1:
            info['layers'] = len(layers)
        if m.again > 1:
            info['again'] = round(p.sec((m.again - 1) * p.meter), 4)
        json.dump(info, open(os.path.join(MADE, 'music', f'{n}.json'), 'w'))
        whole = layers.sum(0)
        print(f'{n}: {p.length:.1f} s, {ear.lufs(whole[:, :secs(p.length)]):.1f} LUFS, {took:.0f} s of work', flush=True)
        squeeze(n, m)


def squeeze(n, m):
    """Packs a piece that has been rendered."""
    layers = np.load(os.path.join(MADE, 'music', f'{n}.npy'), mmap_mode='r')
    size = 0
    for i in range(len(layers)):
        data = encode(np.asarray(layers[i], np.float32) / 32767, vbr=m.vbr)
        size += len(data)
        open(os.path.join(MADE, 'music', f'{n}.{i}.mp3' if len(layers) > 1 else f'{n}.mp3'), 'wb').write(data)
    print(f'   {n}: {size / 1e6:.2f} MB, {size * 8 / (layers.shape[-1] / SR) / len(layers) / 1000:.0f} kbit/s a layer', flush=True)


# ---------------------------------------------------------------- The box


def cylinder():
    """The pins of the music box: [beat, key, how hard], and a key of 0 where the tongue is missing."""
    from pieces.waltz import A1, A2, B1, B2, UNDER_A2
    from score import key, read

    under = {
        'a1': [('d4', 'a4', 'f4'), ('c#4', 'a4', 'f4'), ('bb3', 'g4', 'd4'), ('a3', 'g4', 'd4'), ('g3', 'e4', 'bb3'), ('f4', 'c4', 'a3'), ('bb3', 'g4', 'd4'), ('a3', 'g4', 'c#4')],
        'a2': UNDER_A2,
        'b1': [('bb3', 'f4', 'd4'), ('bb3', 'g4', 'e4'), ('a3', 'f4', 'c4'), ('d4', 'a4', 'f4'), ('g3', 'f4', 'd4'), ('c4', 'bb4', 'e4'), ('f4', 'c4', 'e4'), ('c#4', 'g4', 'e4')],
        'b2': [('bb3', 'f4', 'd4'), ('c4', 'g4', 'e4'), ('g3', 'f4', 'd4'), ('e4', 'bb4', 'g4'), ('a3', 'd4', 'f4'), ('a3', 'g4', 'e4'), ('d4', 'a4', 'f4'), ('d4', 'a4', 'f4')],
    }
    notes, bar = [], 0
    for text, low in ((A2, 'a2'), (A1, 'a1'), (A2, 'a2'), (B1, 'b1'), (B2, 'b2')):
        for at, _, keys, _, _ in read(text.replace('H', 'gap'), 3)[0]:
            notes.append((round(bar * 3 + at, 3), 0 if keys == ['gap'] else keys[0], 0.62))
        for i, three in enumerate(under[low]):
            for q, k in enumerate(three):
                notes.append((bar * 3 + i * 3 + q, key(k), [0.36, 0.26, 0.28][q]))
        bar += 8
    notes.sort()
    # `halt`: from here on it may stop, when the spring is out: on the C sharp of the last climb.
    halt = max(b for b, k, _ in notes if k == key('c#6'))
    return {'beats': bar * 3, 'halt': halt, 'climb': [key(k) for k in ('f5', 'g5', 'a5', 'b5', 'c#6')], 'notes': [[b, k, v] for b, k, v in notes]}


# ---------------------------------------------------------------- Packing

#: Pieces of the previous game that fit the night: how they are called, and where they are cut. See loops.py.
OLD = {'battle': 'every ordinary fight', 'boss': 'the Toll Keeper, Dogear, the Registrar', 'village': 'Threshold', 'wild': 'Landfall and the open Marches', 'wood': 'Paperwood', 'crypt': 'the Archive'}


def slim(data):
    """Most of the old effects are two rows of the same thing. One is enough, and half as large."""
    x = decode(data)
    if len(data) * 8 / (x.shape[1] / SR) < 80e3 or ((x[0] - x[1]) ** 2).sum() > 0.003 * ((x[0] + x[1]) ** 2).sum():
        return data
    return encode(x.mean(0, keepdims=True), kbps=64)


def pack():
    import beds
    import effects
    import pieces

    index = json.load(open(AUDIO + 'index.json'))
    blob = open(AUDIO + 'fx.bin', 'rb').read()
    new, parts, at = {}, [], 0
    made = effects.load()
    missing = [n for n in kept() if n not in index['fx'] and n not in made]
    if missing:
        print('Not in the old pack:', *missing)
    for n in sorted({*kept(), *made}):
        if n in made:
            clips = [open(os.path.join(MADE, 'fx', f'{n}.{k}.mp3'), 'rb').read() for k in range(made[n].takes)]
        elif n in index['fx']:
            clips = [slim(blob[a:a + b]) for a, b in index['fx'][n]]
        else:
            continue
        new[n] = []
        for c in clips:
            new[n].append([at, len(c)])
            parts.append(c)
            at += len(c)
    out = {'fx': new, 'loop': [], 'music': {}, 'box': cylinder()}
    old_loops = {'wind': 'wind', 'birds': 'birds', 'crickets': 'crickets', 'water': 'water', 'fire': 'fire', 'hall': 'crypt', 'leaves': 'leaves', 'rain': 'rain'}
    files = {}
    for n, was in old_loops.items():
        for f in (f'loop-{n}.mp3', f'loop-{was}.mp3'):
            if os.path.exists(AUDIO + f):
                files[f'loop-{n}.mp3'] = open(AUDIO + f, 'rb').read()
                break
        out['loop'].append(n)
    for n in beds.ALL:
        files[f'loop-{n}.mp3'] = open(os.path.join(MADE, 'loop', f'{n}.mp3'), 'rb').read()
        out['loop'].append(n)
    for n, m in pieces.load().items():
        out['music'][n] = json.load(open(os.path.join(MADE, 'music', f'{n}.json')))
        many = out['music'][n].get('layers', 1)
        for i in range(many):
            f = f'{n}.{i}.mp3' if many > 1 else f'{n}.mp3'
            files[f'music-{f}'] = open(os.path.join(MADE, 'music', f), 'rb').read()
    for n in OLD:
        cut = os.path.join(MADE, 'music', f'old-{n}.mp3')
        if os.path.exists(cut):
            files[f'music-{n}.mp3'] = open(cut, 'rb').read()
            out['music'][n] = json.load(open(os.path.join(MADE, 'music', f'old-{n}.json')))
        else:
            files[f'music-{n}.mp3'] = open(AUDIO + f'music-{n}.mp3', 'rb').read()
            out['music'][n] = index['music'][n] if isinstance(index['music'], dict) else {'long': 0}
    out['loop'].sort()
    for f in os.listdir(AUDIO):
        os.remove(AUDIO + f)
    open(AUDIO + 'fx.bin', 'wb').write(b''.join(parts))
    for f, data in files.items():
        open(AUDIO + f, 'wb').write(data)
    json.dump(out, open(AUDIO + 'index.json', 'w'), separators=(',', ':'))
    size = lambda head: sum(os.path.getsize(AUDIO + f) for f in os.listdir(AUDIO) if f.startswith(head)) / 1e6
    print(f'{len(parts)} takes of {len(new)} effects ({at / 1e6:.2f} MB), {len(out["loop"])} surroundings ({size("loop-"):.2f} MB), {len(out["music"])} pieces ({size("music-"):.2f} MB), {size(""):.2f} MB in all')


if __name__ == '__main__':
    what, *names = sys.argv[1:] or ['pack']
    {'fx': effects_, 'beds': beds_, 'music': music_, 'pack': lambda _: pack(), 'list': lambda _: __import__('table').write(DOCS)}[what](names)
