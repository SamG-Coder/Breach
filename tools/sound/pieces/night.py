"""The night without the waltz: the black room, and a man in a grey coat.

    ante    the antechamber: black space, slow glass
    duel    courteous and dangerous. Its first layer alone is the Cut, before anybody has taken off a glove; at dawn on
            Thursday, too, when it is only a lesson
"""
import numpy as np

from band import Bars, Bass, Drums, Felt, Glass, Nylon, Organ, Thumbs
from kit import SR, add, air, dice, halls, line, low, salon, secs, studio, tone, wide
from score import Piece, key

from . import music


@music('ante', vbr=7, use='the antechamber of the game')
def ante():
    """A black floor, white sheets, no walls. Glass that takes its time, a pipe one rather feels, and now and then a drop that
    falls five steps and is not heard to land"""
    p = Piece('ante', 40, 3, 16, ring=6.0, room=halls(), loud=-25.0)
    glass = p.part('glass', Glass(2.6, 0.9, 0.14), -6.0, room=-5, width=1.25, loose=0.05)
    high_ = p.part('high', Glass(2.0, 0.6, 0.2), -15.0, room=-3, width=1.4, loose=0.08)
    deep = p.part('deep', Organ(((16, 'flute', 1.0), (8, 'flute', 0.12)), 0.0, slow=2.4), -6.0, room=-9)
    drops = p.part('drops', Bars('bells', 1.8), -17.0, room=-3, loose=0.02)
    box = p.part('drop', Bars('vibes', 1.6, 0), -13.0, room=-4, loose=0.02)
    for i, (low_, keys, up) in enumerate((('d2', 'd3 a3 e4', 'a4'), ('bb1', 'd3 bb3 e4', 'f4'), ('g1', 'd3 bb3 f4', 'c5'), ('a1', 'e3 a3 d4', 'b4'),
                                          ('f1', 'e3 a3 c4', 'g4'), ('bb1', 'f3 a3 d4', 'c5'), ('e2', 'd3 g3 b3', 'f#4'), ('a1', 'e3 g3 c#4', 'b4'))):
        at = i * 6
        deep.events.append((at, 5.6, key(low_) + 12, 0.55, 0.0))
        for j, k in enumerate(keys.split()):
            glass.events.append((at + 0.35 * j, 5.9 - 0.35 * j, key(k), 0.44 - 0.04 * j, 0.0))
        high_.events.append((at + 2.2, 3.6, key(up), 0.32, 0.0))
    for at, keys in ((9.0, 'a6 g6 f6'), (21.5, 'b5 a5 g5 f5'), (33.0, 'c#6 b5 a5'), (44.0, 'g6 f6')):
        for i, k in enumerate(keys.split()):
            (drops if key(k) > 84 else box).events.append((at + 0.42 * i * (1 + 0.15 * i), 3.0, key(k), 0.42 - 0.07 * i, 0.0))
    # Somewhere a sheet hangs in a draught that does not exist.
    d, n = dice('ante air'), secs(p.length + 4)
    t = np.arange(n) / SR
    p.lay(wide(tone(air(n, d), {60: -4, 180: 0, 500: -9, 1500: -20, 5000: -36}), d, 0.8, 100) * (0.5 + 0.5 * np.sin(2 * np.pi * t / 14.4)) ** 2 * line(n, [(0, 0), (3, 1), (p.length, 1), (p.length + 4, 0)]), -9, room=-16)
    return p


@music('duel', vbr=5, layers=('calm', 'engaged', 'critical'), use='the Cut, the man in the grey coat; Thursday at dawn')
def duel():
    """A tango for two people who have not been introduced. A guitar says something, a vibraphone answers it the other way round;
    fingers snap in a glove. Then low piano and skins; then nobody is polite any more, but everybody still keeps the beat"""
    p = Piece('duel', 118, 4, 36, ring=3.2, room=salon(), loud=-18.5)
    bass = p.part('bass', Bass(), -5.5, room=-24, loose=0.004)
    guitar = p.part('guitar', Nylon(), 0.0, pan=-0.3, room=-15, loose=0.005)
    chop = p.part('chop', Nylon(), -6.5, pan=0.15, room=-16, loose=0.004)
    vibes = p.part('vibes', Bars('vibes', 1.0, 5.4), -5.0, pan=0.32, room=-12, loose=0.005)
    snaps = p.part('snaps', Drums('gloves'), -8.0, room=-13, loose=0.004)
    piano = p.part('piano', Felt(2.6, 1.5), -4.5, room=-17, layer=1, loose=0.003)
    skins = p.part('skins', Drums('duel skins'), -6.5, room=-14, layer=1, loose=0.003)
    glass = p.part('glass', Glass(0.5, 1.4, 0.2), -17.5, room=-8, layer=1)
    steel = p.part('steel', Bars('bells', 0.7), -14.5, room=-11, layer=2, loose=0.003)
    storm = p.part('storm', Drums('duel storm'), -6.5, room=-13, layer=2, loose=0.003)
    pipes = p.part('pipes', Organ(((8, 'principal', 1.0), (4, 'principal', 0.6), (8, 'reed', 0.5), (2, 'principal', 0.2)), 1.0), -9.0, room=-12, layer=2)

    # Dm  Dm  Gm6  A7  Dm  Bb7  Em7b5 A7  Dm A7
    habanera = lambda r, f, o: f'{r}:1.5 {f}:.5 {o}:1 {f}:1'
    A = [('d2', 'a2', 'd3'), ('d2', 'a2', 'd3'), ('g1', 'd2', 'g2'), ('a1', 'e2', 'a2'), ('d2', 'a2', 'd3'), ('bb1', 'f2', 'bb2'), None, None]
    al = [habanera(*x) if x else y for x, y in zip(A, [''] * 6 + ['e2:1.5 bb1:.5 a1:1 e2:1', 'd2:1.5 a1:.5 d2:1 c#2:1'])]
    B = [('d2', 'a2', 'd3'), ('c#2', 'a2', 'd3'), ('c2', 'a2', 'd3'), ('b1', 'f2', 'd3'), ('bb1', 'f2', 'd3'), ('bb1', 'f2', 'ab2'), ('a1', 'e2', 'a2'), ('a1', 'e2', 'g2')]
    bl = [habanera(*x) for x in B]
    ch = 'r:1 <a3 d4 f4>:.5 r:1 <a3 d4>:.5 <a3 d4 f4>:.5 r:.5 | r:1 <a3 d4 f4>:.5 r:1 <a3 d4>:.5 <a3 d4 f4>:.5 r:.5 | r:1 <bb3 d4 e4>:.5 r:1 <bb3 d4>:.5 <bb3 d4 e4>:.5 r:.5 | r:1 <g3 c#4 e4>:.5 r:1 <g3 c#4>:.5 <g3 c#4 e4>:.5 r:.5 | r:1 <a3 d4 f4>:.5 r:1 <a3 d4>:.5 <a3 d4 f4>:.5 r:.5 | r:1 <ab3 d4 f4>:.5 r:1 <ab3 d4>:.5 <ab3 d4 f4>:.5 r:.5 | r:1 <g3 bb3 d4>:.5 r:1 <g3 c#4>:.5 <g3 c#4 e4>:.5 r:.5 | r:1 <a3 d4 f4>:.5 r:1.5 <g3 c#4 e4>:.5 r:.5'
    cb = 'r:1 <a3 d4 f4>:.5 r:1 <a3 d4>:.5 <a3 d4 f4>:.5 r:.5 | r:1 <a3 c#4 f4>:.5 r:1 <a3 c#4>:.5 <a3 c#4 f4>:.5 r:.5 | r:1 <a3 d4 f4>:.5 r:1 <a3 d4>:.5 <a3 d4 f4>:.5 r:.5 | r:1 <a3 d4 f4>:.5 r:1 <a3 d4>:.5 <a3 d4 f4>:.5 r:.5 | r:1 <a3 d4 f4>:.5 r:1 <a3 d4>:.5 <a3 d4 f4>:.5 r:.5 | r:1 <ab3 d4 f4>:.5 r:1 <ab3 d4>:.5 <ab3 d4 f4>:.5 r:.5 | r:1 <a3 d4 e4>:.5 r:1 <a3 d4>:.5 <a3 d4 e4>:.5 r:.5 | r:1 <g3 c#4 e4>:.5 r:1 <g3 c#4>:.5 <g3 c#4 e4>:1'
    # 1: two bars of nothing but manners.
    snaps.play(1, 'r:1 snap:1 r:1 snap:1 | r:1 snap:1 r:1 snap:.5 snap?:.5', 0.62)
    bass.play(3, 'd2:1.5 a2:.5 d3:1 a2:1 | d2:1.5 a1:.5 a1:1 c#2:1', 0.62, legato=0.8)
    chop.play(3, 'r:1 <a3 d4 f4>:.5 r:1 <a3 d4>:.5 <a3 d4 f4>:.5 r:.5 | r:1 <g3 c#4 e4>:.5 r:1 <g3 c#4>:.5 <g3 c#4 e4>:.5 r:.5', 0.44, legato=0.5, roll=0.004)
    says = '{c#5}d5:1 r:.5 e5:.5 f5:1 r:1 | {e5}f5:1 r:.5 e5:.5 d5:1 a4:1 | {a4}bb4:1 r:.5 d5:.5 g5:1 r:1 | {g#5}a5:1 g5:.5 f5:.5 e5:1 c#5:1 | {c#5}d5:1 r:.5 f5:.5 a5:1 r:1 | ab5:1 r:.5 f5:.5 d5:1 bb4:1 | e5:.5 g5 bb5 g5 a4 c#5 e5 g5 | f5:1 e5:1 d5:2'
    answers = 'r:2 {a5}a5:1 f5:1 | r:1.5 a5:.5 bb5:1 d5:1 | r:2 {g5}g5:1 bb4:1 | r:1.5 g5:.5 a5:1 e5:1 | r:2 {a5}a5:.5 f5:.5 d5:1 | r:1.5 f5:.5 ab5:1 d6?:1 | r:.5 bb5:.5 g5:1 e5:.5 c#5:1 a4:.5 | r:2 d5:.5 f5:.5 a5:1'
    for bar, low_, chords in ((5, al, ch), (13, al, ch), (21, bl, cb), (29, al, ch)):
        for i, x in enumerate(low_):
            bass.play(bar + i, x, 0.66, legato=0.80)
        chop.play(bar, chords, 0.44, legato=0.45, roll=0.004)
    guitar.play(5, says, 0.62, legato=0.95)
    vibes.play(13, says, 0.46, legato=0.9)
    guitar.play(13, answers, 0.50, up=-12, legato=0.9)
    guitar.play(21, 'a5:3 g5:.5 f5:.5 | a5:3 f5:1 | a5:2.5 g5:.5 f5:.5 e5:.5 | d5:2 f5:2 | {c#5}d5:3 c5:.5 bb4:.5 | ab4:2 bb4:1 d5:1 | e5:3 d5:1 | c#5:1 e5:1 g5:1 bb5:1', 0.62, legato=1.0)
    vibes.play(21, 'r:4 | r:2 f4:1 c#5:1 | r:4 | r:2 a4:1 d5:1 | r:4 | r:2 f4:1 d5:1 | r:2 <a4 d5>:2 | r:2 <g4 c#5>:2', 0.44, legato=0.95)
    guitar.play(29, says, 0.66, legato=0.95)
    vibes.play(29, 'd4:1 r:.5 c#4:.5 a4:1 r:1 | a4:1 r:.5 a4:.5 f4:1 d4:1 | g4:1 r:.5 bb4:.5 d5:1 r:1 | e5:1 e5:.5 d5:.5 c#5:1 a4:1 | f4:1 r:.5 a4:.5 f5:1 r:1 | f5:1 r:.5 d5:.5 bb4:1 f4:1 | g4:.5 bb4 d5 bb4 g4 a4 c#5 e5 | d5:1 c#5:1 a4:2', 0.44, legato=0.9)
    for bar in range(3, 37):
        snaps.play(bar, 'r:1 snap:1 r:1 snap:1' if bar % 4 else 'r:1 snap:1 r:1 snap:.5 snap?:.5', 0.60)
        snaps.play(bar, 'wood_low?:1.5 wood_low??:.5 wood_low?:1 r:1', 0.36)
    # The glove is off.
    for bar, low_ in ((1, None), (5, A), (13, A), (21, B), (29, A)):
        for i in range(8 if low_ else 4):
            r = key(low_[i][0]) if low_ and low_[i] else key(['e2', 'd2'][i - 6]) if low_ else key('d2')
            r -= 12 if r > 40 else 0
            t = (bar - 1 + i) * 4
            for q, v in ((0, .74), (.5, .4), (1, .4), (1.5, .66), (2, .52), (2.5, .4), (3, .62), (3.5, .44)):
                piano.events += [(t + q, 0.34, r + (12 if q in (2, 3) else 0), v, 0.0), (t + q, 0.34, r + 12 + (12 if q in (2, 3) else 0), v * 0.8, 0.0)]
    for bar in range(1, 37):
        skins.play(bar, 'taiko:1.5 taiko?:.5 taiko_high:1 taiko?:.5 taiko_high??:.5', 0.62)
        skins.play(bar, 'r:.5 rim??:.5 rim??:.5 rim?:.5 r:.5 rim??:.5 rim?:.5 rim??:.5', 0.42)
        if bar % 8 == 4:
            skins.play(bar, 'r:3 taiko_high:.25 taiko_high?:.25 taiko:.5', 0.66)
    for bar, k in ((5, 'd5 a5'), (7, 'd5 g5'), (9, 'd5 a5'), (11, 'd5 e5'), (13, 'd5 a5'), (15, 'd5 g5'), (17, 'd5 a5'), (19, 'c#5 g5'), (21, 'd5 a5'), (23, 'd5 a5'), (25, 'd5 ab5'), (27, 'c#5 e5'), (29, 'd5 a5'), (31, 'd5 g5'), (33, 'd5 a5'), (35, 'c#5 g5')):
        glass.play(bar, f'r:1.5 <{k}>:2.5 | r:4', 0.42, legato=0.8)
    # And nobody is polite any more.
    hit = [None] * 4 + [('d4 f4 a4', 'd4 f4 a4'), ('d4 f4 a4', 'd4 f4 a4'), ('d4 g4 bb4', 'd4 g4 bb4'), ('c#4 e4 g4', 'c#4 e4 g4'), ('d4 f4 a4', 'd4 f4 a4'), ('d4 f4 ab4', 'd4 f4 ab4'), ('d4 g4 bb4', 'c#4 e4 g4'), ('d4 f4 a4', 'c#4 e4 g4')] * 2
    hit += [('d4 f4 a4',) * 2, ('c#4 f4 a4',) * 2, ('c4 f4 a4',) * 2, ('b3 f4 a4',) * 2, ('bb3 d4 a4',) * 2, ('bb3 d4 ab4',) * 2, ('a3 d4 e4',) * 2, ('a3 c#4 g4',) * 2]
    hit += hit[4:12]
    for bar, x in enumerate(hit, 1):
        if x:
            pipes.play(bar, f'<{x[0]}>:.5 r:1 <{x[0]}>:.5 r:.5 <{x[1]}>:.5 <{x[1]}>:.5 r:.5' if bar % 4 else f'<{x[0]}>:.5 r:1 <{x[0]}>:.5 <{x[1]}>:2', 0.52, legato=0.75)
    tick = lambda a, b: f'{a}:.25 {b}:.25 {a}:.25 {b}:.25 ' * 4
    for bar in range(5, 37):
        c = hit[bar - 1][0].split()
        steel.play(bar, tick(c[2], c[0]), 0.34, up=24, legato=0.6)
        storm.play(bar, 'taiko_high:.25 taiko_high??:.25 taiko_high?:.25 taiko_high??:.25 r:.5 taiko_high?:.25 taiko_high:.25 taiko_high??:.25 taiko_high?:.25 r:.5 taiko_high:.25 taiko_high??:.25 taiko_high?:.25 taiko_high??:.25', 0.56)
        storm.play(bar, 'r:1 iron?:1 r:1 iron:1' if bar % 2 else 'r:1 iron?:1 r:.5 iron??:.5 iron:1', 0.44)
        if bar % 8 == 5:
            storm.play(bar, 'crash:4', 0.56)
        storm.play(bar, 'ride?:.5 ride??:.5 ride?:.5 ride??:.5 ride?:.5 ride??:.5 ride?:.5 ride??:.5', 0.40)
    storm.play(1, 'r:4 | r:4 | taiko_high??:.5 taiko_high??:.5 taiko_high??:.5 taiko_high??:.5 taiko_high?:.5 taiko_high?:.5 taiko_high?:.5 taiko_high?:.5 | taiko_high:.25 taiko_high?:.25 taiko_high:.25 taiko_high?:.25 taiko_high:.25 taiko_high?:.25 taiko_high:.25 taiko_high?:.25 taiko_high:.25 taiko_high:.25 taiko_high:.25 taiko_high:.25 taiko_high!:.25 taiko_high!:.25 taiko_high!:.25 taiko_high!:.25', 0.50)
    return p
