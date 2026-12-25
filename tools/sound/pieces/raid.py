"""The waltz with a weapon in its hand.

    raid1    as a battle. Three layers: what walks (drums, bass, a marimba that hides the tune in its running), what pushes
             (pipes on two and three, iron, low piano), and the tune itself, on all pipes. Monday's fight has only the first
             two: the tune is there, but one has to know it to hear it. The clip and Friday have all three.
    raid2    in the dark: a bass, a breath. Then the lanterns come.
"""
import numpy as np

from band import Bars, Bass, Drums, Felt, Glass, Nylon, Organ, Thumbs
from kit import SR, add, air, band, bump, church, db, dice, ends, fall, halls, high, line, low, moving, note, pan, salon, secs, tone, wide, within
from score import NOTE, Piece, key, read

from . import music
from .waltz import A1, A2, B1, B2, missing, whole

#: The harmony, bar by bar: the lowest note and what stands above it. `-` is where everybody stops.
HA1 = ['d d f a', 'd d f a', 'g g bb d', 'g g bb d', 'c c e g bb', 'f f a c', 'bb g bb d', 'a a c# e g']
HA2 = ['d d f a', 'c d f a', 'bb bb d f a', 'g g bb d e', 'a d f a', 'a a c# e g', '-', '-']
HB1 = ['bb bb d f a', 'bb c e g', 'a f a c', 'd d f a', 'g g bb d f', 'c c e g bb', 'f f a c e', 'c# a c# e g']
HB2 = ['bb bb d f a', 'c c e g bb', 'g g bb d f', 'e e g bb d', 'a d f a', 'a a c# e g', '-', '-']
#: Up the ladder with nothing under it but more ladder: every chord leans, none of them falls.
HC = ['f f a c#', 'f f a c#', 'g g b d#', 'g g b d#', 'a a c# f', 'a a c# f', 'b b d# g', 'b b d# g', 'c# c# f a', 'c# c# f a', 'c# a c# e g', 'c# a c# e g', 'a a c# e bb', 'a a c# e bb', '-', '-']


def classes(chord):
    return sorted({key(n + '4') % 12 for n in chord.split()[1:]})


def nearest(pc, under):
    """The highest key of that name that is not above `under`."""
    return under - (under - pc) % 12


def hidden(tune, chords, top=0):
    """Running eighths in which the tune is every note that is leaned on, and the rest is only there to run."""
    out = []
    notes, _ = read(missing(tune), 3)
    at = {round(b * 2): (k[0], l) for b, l, k, _, _ in notes}
    last = 65
    for i in range(len(chords) * 6):
        c = chords[i // 6]
        if c == '-':
            continue
        if i in at:
            last = at[i][0] + top
            out.append((i / 2, last, 0.30 if i % 2 == 0 else 0.16))
        else:
            tones = classes(c)
            steps = sorted({nearest(pc, last - 3) for pc in tones} | {nearest(pc, last - 12) for pc in tones})
            out.append((i / 2, steps[[-1, 1, -2, 2, -1, 0][i % 6] % len(steps)], 0.0))
    return out


@music('raid1', vbr=5, layers=('calm', 'engaged', 'critical'), use='the clip, Monday (without its last layer), Friday by lamplight')
def raid1():
    """The waltz of the Avenue as a battle, sixty-four bars: whoever fights in it finds the hole where the last note should be"""
    p = Piece('raid1', 172, 3, 64, ring=3.6, room=church(), loud=-17.5)
    # Layer 0: what walks.
    marimba = p.part('marimba', Bars('marimba', 0.8), -8.5, pan=-0.15, room=-15, loose=0.003)
    bass = p.part('bass', Bass(), -7.0, room=-30, loose=0.003)
    pedal = p.part('pedal', Organ(((16, 'flute', 1.0), (8, 'principal', 0.35), (16, 'reed', 0.16)), 0.6), -11.0, room=-12)
    drums = p.part('drums', Drums('raid'), -5.5, room=-14, loose=0.003)
    # Layer 1: what pushes.
    pipes = p.part('pipes', Organ(((8, 'principal', 1.0), (4, 'principal', 0.6), (8, 'reed', 0.22)), 1.0), -8.5, room=-10, layer=1)
    piano = p.part('piano', Felt(2.4, 1.4), -4.0, room=-18, layer=1, loose=0.003)
    metal = p.part('metal', Drums('raid iron'), -6.5, room=-10, layer=1, loose=0.003)
    # Layer 2: the tune.
    tune = p.part('tune', Organ(((8, 'principal', 1.0), (4, 'principal', 0.8), (2, 'principal', 0.42), (2.67, 'flute', 0.22), (8, 'reed', 0.55), (1.33, 'principal', 0.14)), 1.0), -11.5, room=-8, layer=2, width=1.1)
    second = p.part('second', Organ(((8, 'principal', 0.9), (8, 'reed', 0.35), (4, 'flute', 0.5)), 1.0), -13.0, room=-9, layer=2)
    bells = p.part('bells', Bars('bells', 0.9), -14.5, room=-9, layer=2, loose=0.003)
    storm = p.part('storm', Drums('raid storm'), -7.5, room=-12, layer=2, loose=0.003)

    plan = [(1, A1 + ' | ' + A2, HA1 + HA2, 'a'), (17, B1 + ' | ' + B2, HB1 + HB2, 'b'), (33, A1 + ' | ' + A2, HA1 + HA2, 'c')]
    for bar, text, chords, which in plan:
        for at, k, lean in hidden(text, chords, -12):
            marimba.events.append(((bar - 1) * 3 + at, 0.45, k, 0.42 + lean, 0.0))
        if which == 'c':
            for at, k, lean in hidden(text, chords, 0):
                if lean:
                    marimba.events.append(((bar - 1) * 3 + at, 0.45, k, 0.40, 0.0))
        for i, c in enumerate(chords):
            if c == '-':
                continue
            root = key(c.split()[0] + '2')
            root -= 12 if root > 45 else 0
            five = [x for x in classes(c) if (x - root) % 12 in (6, 7)] or [root % 12]
            up = root + (five[0] - root) % 12
            v = 0.72 if i % 2 == 0 else 0.62
            for at, k, w, l in ((0, root, v, 0.9), (1, up, v - 0.12, 0.45), (1.5, root + 12 if root < 40 else root, v - 0.2, 0.45), (2, up, v - 0.08, 0.9)):
                bass.events.append(((bar - 1 + i) * 3 + at, l, k, w, 0.0))
            stop = i + 1 < len(chords) and chords[i + 1] == '-'
            pedal.events.append(((bar - 1 + i) * 3, 2.92 if stop else 3.02, root, 0.62, 0.0))
            chord = [nearest(x, 64) for x in classes(c)]
            for at, w in ((1, 0.52), (2, 0.60)):
                for k in chord:
                    pipes.events.append(((bar - 1 + i) * 3 + at, 0.42 if at == 1 else 0.55, k, w, 0.0))
            piano.events.append(((bar - 1 + i) * 3, 1.4, root, 0.80, 0.0))
            piano.events.append(((bar - 1 + i) * 3, 1.4, root + 12, 0.62, 0.0))
    # The ladder, sixteen bars of it.
    for i, c in enumerate(HC):
        if c == '-':
            continue
        t = (48 + i) * 3
        root = key(c.split()[0] + '2')
        root -= 12 if root > 45 else 0
        v = 0.62 + 0.018 * i
        for q in range(6):
            bass.events.append((t + q / 2, 0.4, root + (12 if q in (3,) and root < 40 else 0), v - (0.0 if q in (0, 3) else 0.16), 0.0))
        pedal.events.append((t, 3.02 if HC[i + 1] != '-' else 2.9, root, 0.58 + 0.014 * i, 0.0))
        chord = classes(c)
        for q in range(6):
            tones = sorted(nearest(x, 77 + i // 2 * (1 if i < 10 else 0)) for x in chord) + sorted(nearest(x, 65 + i // 2 * (1 if i < 10 else 0)) for x in chord)
            marimba.events.append((t + q / 2, 0.45, sorted(tones)[[0, 2, 4, 1, 3, 5][q] % len(tones)], 0.42 + 0.02 * i + (0.16 if q in (0, 3) else 0), 0.0))
        for at in (0, 1, 2):
            for x in chord:
                pipes.events.append((t + at, 0.40, nearest(x, 64 + i // 3), 0.44 + 0.018 * i, 0.0))
        piano.events += [(t, 2.4, root, 0.72 + 0.015 * i, 0.0), (t, 2.4, root + 12, 0.6 + 0.015 * i, 0.0)]
    # Drums. They walk like somebody who is five metres tall, and they stop where he does.
    walk = ['odaiko:1.5 taiko?:.5 taiko:1', 'taiko:1 taiko?:.5 taiko?:.5 taiko:1', 'odaiko:1.5 taiko?:.5 taiko:1', 'taiko:1 taiko_high?:.5 taiko?:.5 taiko:.5 taiko?:.5']
    for bar in range(1, 65):
        k = (bar - 1) % 16
        if k >= 14:
            continue
        drums.play(bar, walk[k % 4], 0.62 if bar < 49 else 0.62 + 0.012 * (bar - 48))
        if k == 13:
            continue
    for bar in (16, 32, 48):
        # The way back in.
        drums.play(bar, 'r:1.5 taiko_high:.5 taiko:.5 taiko:.5', 0.66)
    drums.play(64, 'r:2 taiko:.5 taiko:.5', 0.6)
    for bar in range(1, 65):
        k = (bar - 1) % 16
        if k >= 14:
            continue
        metal.play(bar, 'r:1 chick:1 chick:1' if bar % 2 else 'r:1 chick:.5 chick?:.5 chick:1', 0.62)
        if bar % 4 == 2:
            metal.play(bar, 'r:2 iron:1', 0.55)
        if bar % 8 == 0:
            metal.play(bar, 'r:1 iron?:1 iron:1', 0.6)
    for bar in (15, 31, 47, 63):
        # Where home would be, somebody strikes a lamp post, a long way off.
        metal.play(bar, 'r:1.5 iron??:1.5', 0.46)
    # The tune.
    full = dict(legato=0.97)
    tune.play(1, missing(A1), 0.62, **full)
    tune.play(9, missing(A2), 0.66, **full)
    second.play(9, 'd5:2 c5:.5 d5:.5 | a4:2 f5:1 | f5:2 f5:.5 f5:.5 | d5:2 bb4:1 | d5:1 e5:1 f5:1 | g5:1 a5:2 | r:3 | r:3', 0.62, **full)
    tune.play(17, missing(B1), 0.62, up=-12, **full)
    tune.play(25, missing(B2), 0.68, up=-12, **full)
    second.play(17, 'f4:2 d4:.5 f4:.5 | e4:3 | f4:2 f4:.5 f4:.5 | f4:3 | d5:1 c5:1 bb4:1 | g4:1 r:1 e4:1 | e4:3 | e4:1 c#4:1 a3:1', 0.58, **full)
    second.play(25, 'f4:2 d4:.5 f4:.5 | e4:2 g4:1 | f4:3 | d4:2 bb3:1 | d4:1 e4:1 f4:1 | g4:1 a4:2 | r:3 | r:3', 0.60, **full)
    bells.play(17, missing(B1), 0.50, up=12)
    bells.play(25, missing(B2), 0.52, up=12)
    tune.play(33, missing(A1), 0.70, **full)
    tune.play(41, missing(A2), 0.74, **full)
    second.play(33, 'a4:3 | f4:3 | d5:3 | d5:1 c5:1 bb4:1 | g4:3 | f4:1 g4:1 a4:1 | g4:2 bb4:1 | c#5:3', 0.62, **full)
    second.play(41, 'd5:2 c5:.5 d5:.5 | a4:2 f5:1 | f5:2 f5:.5 f5:.5 | d5:2 bb4:1 | d5:1 e5:1 f5:1 | g5:1 a5:2 | r:3 | r:3', 0.70, **full)
    bells.play(41, missing(A2), 0.56, up=12)
    # The same five steps, again and again, each time from where the last one stopped.
    ladder = 'f4 g4 a4 b4 c#5 r | g4 a4 b4 c#5 d#5 r | a4 b4 c#5 d#5 f5 r | b4 c#5 d#5 f5 g5 r | c#5 d#5 f5 g5 a5 r'
    tune.play(49, 'f4:.5 g4 a4 b4 c#5 r | f4:.5 g4 a4 b4 c#5 r | g4:.5 a4 b4 c#5 d#5 r | g4:.5 a4 b4 c#5 d#5 r | a4:.5 b4 c#5 d#5 f5 r | a4:.5 b4 c#5 d#5 f5 r | b4:.5 c#5 d#5 f5 g5 r | b4:.5 c#5 d#5 f5 g5 r | c#5:.5 d#5 f5 g5 a5 r | f5:1 g5:1 a5:1 | b5:1 c#6:2 | c#6:3 | f5:1 g5:1 a5:1 | b5:1 c#6:2 | r:3 | r:3',
              0.62, legato=0.92, swell=(0.95, 1.25))
    bells.play(58, 'f6:1 g6:1 a6:1 | b6:1 c#7:2 | r:3 | f6:1 g6:1 a6:1 | b6:1 c#7:2 | r:3 | r:3', 0.56)
    second.play(57, 'f4:3 | f4:1 f4:1 f4:1 | g4:3 | e4:3 | d5:1 e5:1 f5:1 | g5:1 a5:2 | r:3 | r:3', 0.62, **full)
    run = ['taiko_high:.5 taiko_high?:.5 taiko_high?:.5 taiko_high:.5 taiko_high?:.5 taiko_high?:.5', 'taiko_high?:.5 taiko_high:.5 taiko_high?:.5 taiko_high:.5 taiko_high?:.25 taiko_high?:.25 taiko_high:.5']
    for bar in range(1, 65):
        k = (bar - 1) % 16
        if k >= 14:
            continue
        storm.play(bar, run[bar % 2], 0.52 if bar < 49 else 0.5 + 0.014 * (bar - 48))
        storm.play(bar, 'ride:1 ride?:1 ride?:1', 0.44)
    for bar in (1, 17, 33, 49, 57):
        storm.play(bar, 'crash:3', 0.62)
    storm.play(43, 'crash?:3', 0.55)
    return p


# ---------------------------------------------------------------- In the dark


def breathing(d, sec, inn=2.3, out=3.1, still=0.55, big=1.0):
    """Somebody very large breathes, not far away."""
    n = secs(sec)
    x = np.zeros((2, n))
    t = 0.4
    while t < sec - 1:
        for long, bright, g, late in ((inn, 1.25, 0.62, 0.0), (out, 0.85, 1.0, inn + 0.18)):
            m = secs(long)
            q = np.arange(m) / m
            e = np.sin(np.pi * q ** (0.75 if bright > 1 else 0.55)) ** 1.7
            f = (430 if bright > 1 else 330) * (1 + 0.25 * e) / big
            y = moving(air(m, d), f, 2.4, 'band') * 1.2 + moving(air(m, d), f * 2.9 * bright, 2.8, 'band') * 0.55 + moving(air(m, d), f * 6.3 * bright, 1.8, 'band') * 0.18 + low(air(m, d), 150 / big, 1) * 0.5
            y *= e * (0.8 + 0.4 * low(air(m, d), 9) * 14)
            add(x, wide(y, d, 0.35, 300), t + late, g * d.uniform(0.85, 1.05))
        t += inn + out + still + d.uniform(-0.15, 0.25)
    return x


@music('raid2', vbr=6, layers=('calm', 'engaged', 'critical'), use='Friday, in the dark; the last layer comes with the lanterns')
def raid2():
    """Only a bass and a breath. It has no beat of its own, because one is beaten on a door. Then something low that turns its
    head; and then lights, and every light is a note"""
    p = Piece('raid2', 54, 3, 20, ring=5.0, room=halls(), loud=-21.0)
    bass = p.part('bass', Bass(), -3.0, room=-10, loose=0.010)
    deep = p.part('deep', Organ(((16, 'flute', 1.0), (8, 'string', 0.10)), 0.0, slow=1.1), -8.0, room=-10)
    p.lay(breathing(dice('his breath'), p.length - 0.6), -7.5, room=-13)
    # Layer 1.
    piano = p.part('piano', Felt(1.5, 1.6), 1.5, room=-8, layer=1, loose=0.012)
    glass = p.part('glass', Glass(2.2, 1.6, 0.25), -13.0, room=-4, layer=1, width=1.2)
    skin = p.part('skin', Drums('dark'), -3.0, room=-8, layer=1, loose=0.006)
    # Layer 2.
    pipes = p.part('pipes', Organ(((8, 'flute', 1.0), (4, 'flute', 0.4), (16, 'flute', 0.4)), 0.0, 0.3, slow=1.6), -8.0, room=-5, layer=2, width=1.1)
    lights = p.part('lights', Bars('vibes', 1.4, 0), -10.0, room=-5, layer=2, loose=0.02)
    bells = p.part('bells', Bars('bells', 1.5), -18.0, room=-4, layer=2, loose=0.03)
    hum = p.part('hum', Glass(1.8, 0.8, 0.12), -11.0, room=-5, layer=2, width=1.3)

    # The tune is still there, three octaves down, and it stops in the middle of a step.
    bass.play(1, 'f2:2 e2:.5 f2:.5 | d2:3 | r:3 | bb2:2 a2:.5 bb2:.5 | g2:3 | r:3 | e2:1 f2:1 g2:1 | a2:3 | r:3 | f2:1 g2:1 a2:1 | b2:1 c#3:2 | r:3 | r:3 | a1:3 | r:2 e2:1 | f2:3 | r:3 | g1:2 bb1:1 | a1:3 | r:3', 0.62, legato=1.3)
    for bar, k, long in ((2, 'd1', 6), (5, 'g1', 6), (8, 'f1', 6), (11, 'a1', 8), (14, 'a1', 6), (16, 'd1', 6), (18, 'g1', 3), (19, 'a1', 5)):
        deep.play(bar, f'{k}:{long}', 0.5, legato=1.0) if long <= 3 else deep.events.append(((bar - 1) * 3, long, key(k) + 12, 0.5, 0.0))
    for bar, k, v in ((3, 'd1', .5), (6, 'g1', .45), (9, 'c#2', .4), (12, 'a1', .55), (15, 'bb1', .45), (17, 'd1', .5), (20, 'c#2', .42)):
        piano.events += [((bar - 1) * 3 + 1.0, 5.5, key(k), v, 0.0), ((bar - 1) * 3 + 1.0, 5.5, key(k) + 12, v * 0.7, 0.004)]
    for bar, keys, long in ((3, 'c#5 d5', 5), (7, 'e5 f5', 5), (12, 'a4 bb4', 6), (17, 'c#5 d5', 6)):
        glass.events += [((bar - 1) * 3, long, key(k), 0.26, 0.0) for k in keys.split()]
    for bar in (1, 4, 7, 10, 13, 16, 19):
        skin.play(bar, 'odaiko??:.6 odaiko???:2.4', 0.66)
    # Lights: at first one, then some, then one no longer counts them. It is still the same tune, but nobody plays all of it.
    for i, (keys, long) in enumerate((('d3 a3 d4', 9), ('g3 d4', 9), ('e3 b3 e4', 9), ('a3 c#4 e4', 9), ('d3 a3 f#4', 9), ('g3 b3 d4', 6), ('a3 d4 e4', 9))):
        start = [0, 9, 18, 27, 36, 45, 51][i]
        for k in keys.split():
            pipes.events.append((start, long * 1.01, key(k), 0.42 + 0.03 * i, 0.0))
            hum.events.append((start, long, key(k) + 12, 0.28 + 0.02 * i, 0.0))
    d = dice('lanterns')
    scale = [k for k in range(66, 91) if k % 12 in (2, 4, 6, 9, 11)]
    for i in range(74):
        at = 59 * (i / 74) ** 0.72
        k = int(scale[int(d.integers(len(scale)))])
        if k % 12 == 2 and k > 80:
            k -= 1 + 2 * 0  # Nobody finds that one either: whoever reaches for it stands on C sharp.
        (lights if k < 80 else bells).events.append((at + float(d.uniform(0, 0.3)), 2.5, k, float(d.uniform(0.25, 0.5)), 0.0))
    return p
