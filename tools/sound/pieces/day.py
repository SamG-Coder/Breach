"""The day: a small band in a small room. Nobody hurries, and nobody plays the tune of the night, not one bar of it.

    tram       three minutes of slightly sleepy swing
    office     dry and light; the percussion is a typewriter
    meeting    a metronome with opinions, at the tempo of the nod
    flat       felt piano, evening
    supper     rain, a guitar, the good chords
    rush       Friday: the office again, but the clock has found out
"""
import numpy as np

from band import Bars, Bass, Drums, Felt, Glass, Nylon, Organ, Thumbs, swirl
from kit import SR, add, db, dice, secs, studio
from score import Piece

from . import music


def brushes(p, seed, gain, accents, first=1, last=None):
    """The brushes that go round under everything, from one bar to another."""
    last = last or p.bars
    beats = [p.sec((b - 1) * p.meter + q) for b in range(first, last + 1) for q in range(p.meter)]
    x = np.zeros((2, secs(p.sec(last * p.meter))))
    y = swirl(p.sec(last * p.meter) - beats[0], dice(seed), np.array(beats) - beats[0], [accents[q] for _ in range(first, last + 1) for q in range(p.meter)])
    add(x, y, beats[0])
    p.lay(x, gain, room=-14)


@music('tram', vbr=6, use='the tram and the lobby; Thursday on the roof')
def tram():
    """Monday, 8:12. Thirty-two bars that somebody has hummed on this line for years, felt piano first, then the vibraphone,
    brushes that have not quite woken up, a bass that knows every stop"""
    p = Piece('tram', 104, 4, 76, swing=0.62, ring=3.2, room=studio(), loud=-21.0)
    piano = p.part('piano', Felt(1.35), 0.0, room=-15, loose=0.009, lean=0.008)
    left = p.part('left', Felt(1.2), -4.5, room=-15, loose=0.008)
    vibes = p.part('vibes', Bars('vibes', 1.2), -7.0, pan=0.28, room=-12, loose=0.010, lean=0.012)
    bass = p.part('bass', Bass(), -8.0, room=-22, loose=0.006, lean=-0.003)
    kit = p.part('kit', Drums(), -4.5, room=-16, loose=0.005)
    bells = p.part('bells', Bars('bells', 1.4), -22.0, pan=-0.3, room=-10)

    two = 'f2:2 c2:1.5 e2:.5 | d2:2 a2:1 f#2:1 | g2:2 d2:1.5 f2:.5 | c2:2 e2:1 g2:1 | a1:2 e2:1.5 g2:.5 | d2:2 a1:1 c2:1 | g1:1 bb1:1 c2:1 e2:1 | f2:2 c2:1.5 c2:.5'
    walk = 'f2:1 a2 c3 a2 | d2:1 f#2 a2 c3 | bb2:1 a2 g2 d2 | c2:1 e2 g2 bb2 | a2:1 g2 e2 c2 | d2:1 c2 a1 f#1 | g1:1 bb1 c2 e2 | f2:1 d2 c2 e2'
    walk2 = 'f2:1 c2 a1 c2 | d2:1 eb2 f#2 a2 | g2:1 bb2 d3 bb2 | c3:1 bb2 g2 e2 | a2:1 c3 b2 e2 | d2:1 a2 f#2 d2 | g2:1 d2 c2 bb1 | f1:1 a1 c2 c#2'
    over = 'bb1:2 f2:1 d2:1 | eb2:2 bb1:1 g1:1 | a1:2 e2:1 c2:1 | d2:2 a1:1 c2:1 | g1:2 d2:1 b1:1 | g1:1 a1:1 b1:1 d2:1 | g1:2 bb1:1 d2:1 | c2:1 g1:1 bb1:1 c2:1'
    comp = 'r:1.5 <e3 a3 c4>:.5 r:2 | <f#3 a3 c4 eb4>:1.5 <f#3 a3 c4>:.5 r:2 | r:1.5 <f3 a3 bb3 d4>:.5 r:1 <f3 a3 d4>:1 | <e3 a3 bb3 d4>:1.5 <e3 bb3 d4>:.5 r:2 | r:1.5 <g3 b3 c4 e4>:.5 r:2 | <f#3 c4 eb4>:1.5 <f#3 c4 eb4>:.5 r:2 | <f3 bb3 d4>:1 r:.5 <e3 bb3 d4>:.5 r:2 | <a3 c4 d4>:2 r:1.5 <bb3 d4 e4>:.5'
    comp2 = '<e3 a3 c4>:1 r:1.5 <e3 a3 c4>:.5 r:1 | r:.5 <f#3 a3 c4 eb4>:1 r:.5 r:2 | <f3 a3 bb3 d4>:1.5 <f3 a3 bb3 d4>:.5 r:2 | r:1 <e3 a3 bb3 d4>:1 r:1.5 <e3 g3 bb3 d4>:.5 | <g3 b3 c4 e4>:1.5 r:.5 r:2 | r:1.5 <f#3 c4 eb4>:.5 r:1 <f#3 a3 eb4>:1 | <f3 bb3 d4>:1.5 <e3 bb3 d4>:.5 r:2 | <a3 c4 d4 g4>:1.5 r:.5 r:2'
    compb = '<a3 c4 d4 f4>:1.5 <a3 d4 f4>:.5 r:2 | <g3 bb3 db4 f4>:1.5 <g3 db4 f4>:.5 r:2 | <g3 b3 c4 e4>:1.5 <g3 c4 e4>:.5 r:2 | <f3 a3 c4 e4>:2 r:2 | <f3 a3 b3 e4>:1.5 <f3 b3 e4>:.5 r:2 | <f3 a3 b3 d4>:2 r:2 | <f3 a3 bb3 d4>:1.5 <f3 bb3 d4>:.5 r:2 | <e3 bb3 d4>:1 <e3 a3 bb3>:1 <e3 bb3 d4>:2'
    a1 = 'r:.5 c5:.5 d5:.5 f5:.5 a5:1.5 g5:.5 | f#5:1 a5:.5 f#5:.5 d5:2 | bb5:1.5 a5:.5 g5:1 d5:1 | e5:1 g5:.5 e5:.5 c5:2 | r:.5 a4:.5 c5:.5 e5:.5 g5:1 e5:1 | f#5:1.5 eb5:.5 d5:1 c5:1 | bb4:1 d5:.5 f5:.5 e5:1 d5:.5 c5:.5 | a4:2 r:2'
    a2 = 'r:.5 c5:.5 d5:.5 f5:.5 a5:1.5 g5:.5 | f#5:1 a5:.5 f#5:.5 d5:2 | bb5:1.5 a5:.5 g5:1 d5:1 | e5:1 g5:.5 e5:.5 c5:2 | r:.5 a4:.5 c5:.5 e5:.5 g5:1 e5:1 | f#5:1.5 eb5:.5 d5:1 c5:1 | bb4:1 d5:.5 f5:.5 a5:1 g5:1 | {e5}f5:3 r:1'
    b = 'd5:1.5 f5:.5 a5:2 | db5:1.5 f5:.5 g5:2 | c5:1.5 e5:.5 g5:2 | f5:1 e5:1 d5:1 a4:1 | b4:1.5 d5:.5 f5:2 | e5:1 d5:1 b4:1 g4:1 | bb4:1 c5:.5 d5:.5 f5:1 bb5:1 | a5:1 g5:1 e5:1 c5:1'

    # 1: the stop. Somebody leans a bicycle against something.
    bass.play(1, 'f2:2 c2:1.5 e2:.5 | d2:2 a1:1 c2:1 | g1:2 d2:1.5 bb1:.5 | c2:2 g1:1 bb1:1', 0.58)
    left.play(1, 'r:1.5 <e3 a3 c4>:.5 r:2 | r:1.5 <f#3 a3 c4 eb4>:.5 r:2 | r:1.5 <f3 a3 bb3 d4>:.5 r:2 | r:1.5 <e3 a3 bb3 d4>:.5 r:2', 0.36, legato=0.8)
    bells.play(4, 'r:2.5 a5:.5 a5?:1', 0.5)
    # 5: the tune, twice, its other half, and home again.
    for bar, tune, low_, chords in ((5, a1, two, comp), (13, a2, two, comp2), (21, b, over, compb), (29, a2, two, comp)):
        piano.play(bar, tune, 0.52 if bar != 21 else 0.56, legato=0.98, up=-12 if bar != 21 else 0)
        bass.play(bar, low_, 0.62, legato=0.93)
        left.play(bar, chords, 0.34, legato=0.75, roll=0.005)
    vibes.play(21, 'r:4 | r:2 bb4:2 | r:4 | r:2 c5:2 | r:4 | r:2 a4:2 | r:2 d5:2 | r:4', 0.34, legato=1.0)
    vibes.play(29, 'r:4 | r:2.5 c5:.5 eb5:1 | r:4 | r:2.5 bb4:.5 d5:1 | r:4 | r:2 a4:.5 c5:.5 eb5:1 | r:4 | r:1 a4:.5 c5:.5 d5:2', 0.36, legato=1.0)
    # 37: the vibraphone has slept badly and thinks aloud.
    vibes.play(37, 'r:.5 c5:.5 e5 g5 a5 g5 e5 c5 | eb5:.5 d5 c5 a4 f#4:1 r:1 | r:.5 g4:.5 bb4 d5 f5:1 d5:.5 bb4:.5 | a4:.5 bb4 c5 d5 e5:1 r:1 | r:1 g5:.5 e5 c5 a4 e5:1 | eb5:1 c5:.5 a4 f#4 a4 c5 eb5 | d5:1 bb4:.5 g4 e4 g4 bb4 d5 | {b4}c5:2 r:2',
               0.50, legato=0.97)
    vibes.play(45, 'r:.5 a5:.5 g5 a5 c6:1 a5:1 | f#5:.5 a5 c6 a5 eb6:1 d6:.5 c6:.5 | bb5:1 r:.5 g5:.5 d5 g5 bb5 d6 | c6:.5 bb5 a5 g5 e5:1 c5:1 | e5:.5 g5 b5 g5 c6:1 b5:.5 g5:.5 | a5:.5 f#5 eb5 c5 a4:1 r:1 | bb4:.5 d5 f5 a5 g5 e5 bb4 g4 | {g#4}a4:3 r:1',
               0.52, legato=0.97)
    for bar, low_, chords in ((37, walk, comp2), (45, walk2, comp)):
        bass.play(bar, low_, 0.62, legato=0.92)
        left.play(bar, chords, 0.32, legato=0.7, roll=0.005)
    piano.play(53, b, 0.56, legato=0.98)
    piano.play(53, b, 0.34, legato=0.98, up=-12)
    bass.play(53, over, 0.64, legato=0.93)
    left.play(53, compb, 0.34, legato=0.75, roll=0.005)
    piano.play(61, a2, 0.56, legato=0.98, up=-12)
    vibes.play(61, a2, 0.42, legato=0.98)
    bass.play(61, two, 0.64, legato=0.93)
    left.play(61, comp, 0.34, legato=0.75, roll=0.005)
    # 69: nobody wants to get off.
    piano.play(69, 'r:1 a4:.5 c5:.5 d5:1 c5:1 | r:1 a4:.5 c5:.5 eb5:1 d5:1 | r:1 bb4:.5 d5:.5 f5:1 d5:1 | r:1 bb4:.5 d5:.5 e5:2 | r:.5 c5:.5 d5:.5 f5:.5 a5:1.5 g5:.5 | f5:1 d5:1 bb4:1 g4:1 | {g#4}a4:3 r:1 | r:4', 0.46, legato=0.98)
    bass.play(69, 'f2:2 c2:2 | d2:2 a1:2 | g1:2 d2:2 | c2:2 g1:1 e1:1 | f1:2 a1:2 | bb1:1 g1:1 c2:1 e2:1 | f2:2 c2:2 | c2:1 d2:1 e2:1 e2?:1', 0.58)
    left.play(69, 'r:1.5 <e3 a3 c4>:.5 r:2 | r:1.5 <f#3 a3 c4>:.5 r:2 | r:1.5 <f3 a3 bb3 d4>:.5 r:2 | r:1.5 <e3 a3 bb3 d4>:.5 r:2 | r:1.5 <e3 a3 c4>:.5 r:2 | <f3 bb3 d4>:2 <e3 bb3 d4>:2 | <e3 a3 c4 g4>:3 r:1 | r:1.5 <e3 bb3 d4>:.5 r:2', 0.33, legato=0.75, roll=0.006)
    vibes.play(75, 'r:1.5 c5:.5 g5:2 | r:4', 0.34, legato=1.2)

    brushes(p, 'tram brushes', 6.0, [0.15, 1.0, 0.2, 1.0], 3)
    for bar in range(3, 77):
        solo = 37 <= bar < 61
        kit.play(bar, 'r:1 chick:1 r:1 chick:1', 0.56)
        kit.play(bar, 'kick??:1 kick??:1 kick??:1 kick??:1', 0.52)
        if bar % 8 == 4:
            kit.play(bar, 'r:2 brush?:.5 brush??:.5 brush:.5 brush?:.5', 0.55)
        else:
            kit.play(bar, 'r:1 brush?:1 r:1 brush?:.5 brush??:.5' if bar % 2 else 'r:1 brush?:1 r:.5 brush??:.5 brush?:1', 0.55)
        if solo:
            kit.play(bar, 'ride?:1 ride:.5 r:.5 ride?:1 ride:.5 ride?:.5', 0.34)
    return p


def clerks(name, bpm, hurry):
    """The office, once at its own speed and once at that of a Friday."""
    bars = 48 if not hurry else 32
    p = Piece(name, bpm, 4, bars, ring=2.6, room=studio(), loud=-22.0 if not hurry else -20.0)
    marimba = p.part('marimba', Bars('marimba', 0.9), -5.0, pan=-0.2, room=-14, loose=0.005)
    thumbs = p.part('thumbs', Thumbs(), -10.0, pan=0.25, room=-13, loose=0.006)
    bass = p.part('bass', Bass(), -8.5, room=-24, loose=0.004)
    piano = p.part('piano', Felt(1.6, 1.3), -5.5, pan=0.1, room=-16, loose=0.005)
    writer = p.part('writer', Drums('typewriter'), -8.0, pan=0.05, room=-13, loose=0.004)
    kit = p.part('kit', Drums(), -4.5, room=-16, loose=0.004)

    a = 'bb4:.5 r:.5 d5:.5 f5:.5 r:.5 g5:.5 f5:1 | r:.5 d5:.5 r:.5 bb4:.5 c5:.5 d5:.5 bb4:1 | eb5:.5 r:.5 g5:.5 bb5:.5 r:.5 c6:.5 bb5:1 | r:.5 g5:.5 r:.5 eb5:.5 f5:.5 g5:.5 eb5:1 | e5:.5 e5:.5 r:1 g5:.5 bb5:.5 r:1 | eb5:.5 eb5:.5 r:1 a5:.5 c6:.5 r:1 | bb5:.5 a5:.5 ab5:.5 g5:.5 f5:1 r:1 | {e4}f4:.5 r:.5 {e4}f4:.5 r:.5 f4:1 r:1'
    low_ = 'bb1:1 f2:1 bb2:.5 r:.5 f2:1 | bb1:1 d2:1 f2:.5 r:.5 d2:1 | eb2:1 bb1:1 eb2:.5 r:.5 g2:1 | eb2:1 g1:1 bb1:.5 r:.5 db2:1 | c2:1 g2:1 e2:.5 r:.5 c2:1 | f1:1 c2:1 a1:.5 r:.5 f1:1 | bb1:1 a1:1 ab1:1 g1:1 | f1:.5 r:.5 f1:.5 r:.5 f1:1 r:1'
    off = 'r:.5 <d4 f4>:.5 r:1 r:.5 <d4 g4>:.5 r:1 | r:.5 <d4 f4>:.5 r:1 r:.5 <d4 f4>:.5 r:1 | r:.5 <g4 bb4>:.5 r:1 r:.5 <g4 c5>:.5 r:1 | r:.5 <g4 bb4>:.5 r:1 r:.5 <g4 bb4>:.5 r:1 | r:1 <e4 bb4>:.5 r:1.5 <e4 bb4>:.5 r:.5 | r:1 <eb4 a4>:.5 r:1.5 <eb4 a4>:.5 r:.5 | <d4 f4>:.5 r:.5 <d4 f4>:.5 r:.5 <db4 f4>:.5 r:1.5 | r:4'
    # The second thought: somebody looks out of the window for eight bars.
    b = 'r:1 d5:.5 g5:.5 bb5:2 | a5:1 g5:.5 f5:.5 e5:2 | r:1 c5:.5 f5:.5 a5:2 | g5:1 f5:.5 e5:.5 d5:2 | r:1 bb4:.5 eb5:.5 g5:2 | f5:1 eb5:.5 d5:.5 c5:2 | r:1 a4:.5 c5:.5 eb5:1 g5:1 | f5:3 r:1'
    bl = 'g1:2 d2:2 | c2:2 g1:2 | f1:2 c2:2 | d2:2 a1:2 | eb2:2 bb1:2 | c2:2 g1:2 | f1:2 c2:2 | f1:1 g1:1 a1:1 c2:1'
    bc = '<bb3 d4 f4>:4 | <bb3 e4 g4>:4 | <a3 c4 e4>:4 | <f#3 c4 f4>:4 | <g3 bb3 d4>:4 | <g3 bb3 eb4>:4 | <a3 eb4 g4>:4 | <a3 c4 eb4>:3 r:1'
    k16 = ['key:.25 key?:.25 key:.25 r:.25 key:.25 key?:.25 r:.5 key:.25 key:.25 key?:.25 key:.25 r:.25 key:.25 key?:.25 r:.25',
           'r:.25 key:.25 key?:.25 key:.25 r:.5 key:.25 key?:.25 key:.25 r:.25 key:.25 key?:.25 space:.5 r:.5',
           'key:.25 r:.25 key?:.25 key:.25 key:.25 r:.25 key:.25 r:.25 key?:.25 key:.25 r:.5 key:.25 key?:.25 key:.25 key?:.25',
           'key:.25 key?:.25 r:.5 r:.25 key:.25 key?:.25 key:.25 space:.5 key:.25 key?:.25 key:.25 r:.75']

    def types(bar, n, vel=0.55, end=True):
        for i in range(n):
            if end and i == n - 1:
                # End of the line.
                writer.play(bar + i, 'key:.25 key?:.25 key:.25 r:.25 key:.25 r:.75 margin:.5 carriage:1.5', vel)
            else:
                writer.play(bar + i, k16[(bar + i) % 4], vel)

    def hands(bar, tune, chords, low, v=1.0):
        marimba.play(bar, tune, 0.56 * v, legato=0.8)
        piano.play(bar, chords, 0.36 * v, legato=0.55)
        bass.play(bar, low, 0.62 * v, legato=0.72)

    if not hurry:
        types(1, 4)
        bass.play(1, 'bb1:1 r:1 f2:.5 r:1.5 | bb1:1 r:1 f2:.5 r:1.5 | bb1:1 r:1 f2:.5 r:.5 d2:1 | f1:.5 r:.5 f1:.5 r:.5 f1:1 r:1', 0.56, legato=0.7)
        hands(5, a, off, low_)
        types(5, 8, 0.50)
        hands(13, a, off, low_)
        types(13, 8, 0.50)
        thumbs.play(13, 'r:2 f5:.5 g5:.5 bb5:1 | r:2 f5:.5 d5:.5 f5:1 | r:2 bb5:.5 c6:.5 eb6:1 | r:2 bb5:.5 g5:.5 bb5:1 | r:1 g5:.5 r:1.5 bb5:.5 r:.5 | r:1 a5:.5 r:1.5 c6:.5 r:.5 | r:4 | r:3 f6:.5 r:.5', 0.46)
        thumbs.play(21, b, 0.52)
        bass.play(21, bl, 0.54, legato=0.9)
        piano.play(21, bc, 0.34, legato=0.98, roll=0.012)
        writer.play(24, 'r:3 key?:.25 key??:.25 r:.5', 0.42)
        writer.play(28, 'r:2 key?:.25 key??:.25 key?:.25 r:.25 margin?:1', 0.45)
        hands(29, a, off, low_)
        types(29, 8, 0.50)
        # 37: the machine has something to say itself.
        writer.play(37, 'key!:.25 key?:.25 key?:.25 key:.25 key?:.25 key?:.25 key:.25 key?:.25 space:.5 key!:.25 key?:.25 key:.5 space:.5 | key:.25 key?:.25 key:.25 key?:.25 r:.5 space:.5 key!:.25 key:.25 key?:.25 key?:.25 key:.5 space:.5 | key?:.25 key?:.25 key:.25 key?:.25 key?:.25 key:.25 key?:.25 key?:.25 key!:.5 space:.5 key!:.5 space:.5 | key:.25 key:.25 key:.25 key:.25 key!:.5 r:.5 margin:.5 carriage:1.5', 0.62)
        bass.play(37, 'bb1:.5 r:3.5 | bb1:.5 r:3.5 | bb1:.5 r:1.5 ab1:.5 r:1.5 | g1:.5 r:.5 gb1:.5 r:.5 f1:.5 r:1.5', 0.56, legato=0.7)
        hands(41, a, off, low_)
        types(41, 8, 0.52)
        thumbs.play(41, 'r:2 f5:.5 g5:.5 bb5:1 | r:2 f5:.5 d5:.5 f5:1 | r:2 bb5:.5 c6:.5 eb6:1 | r:2 bb5:.5 g5:.5 bb5:1 | r:1 g5:.5 r:1.5 bb5:.5 r:.5 | r:1 a5:.5 r:1.5 c6:.5 r:.5 | r:4 | r:4', 0.46)
        for bar in list(range(5, 21)) + list(range(29, 37)) + list(range(41, 49)):
            kit.play(bar, 'kick?:1 snap?:1 kick?:1 snap?:1' if bar % 8 != 4 else 'kick?:.5 r:.5 kick?:.5 r:.5 kick?:1 r:1', 0.62)
        brushes(p, 'office brushes', 1.0, [0.2, 0.9, 0.2, 0.9], 21, 28)
        return p
    # Friday. The same people, the same notes; but every second is now heard twice.
    up = 0
    for bar, tune in ((1, a), (17, a)):
        hands(bar, tune, off, low_, 1.12)
        types(bar, 8, 0.62)
    hands(9, a, off, low_, 1.15)
    thumbs.play(9, 'r:2 f5:.5 g5:.5 bb5:1 | r:2 f5:.5 d5:.5 f5:1 | r:2 bb5:.5 c6:.5 eb6:1 | r:2 bb5:.5 g5:.5 bb5:1 | r:1 g5:.5 r:1.5 bb5:.5 r:.5 | r:1 a5:.5 r:1.5 c6:.5 r:.5 | r:4 | r:4', 0.52)
    types(9, 8, 0.62)
    thumbs.play(17, 'bb5:.5 f5 d5 f5 bb5 f5 d5 f5 | bb5:.5 f5 d5 f5 bb5 f5 d5 f5 | bb5:.5 g5 eb5 g5 bb5 g5 eb5 g5 | bb5:.5 g5 eb5 g5 bb5 g5 eb5 g5 | bb5:.5 g5 e5 g5 bb5 g5 e5 g5 | a5:.5 f5 eb5 f5 a5 f5 eb5 f5 | r:4 | r:4', 0.42)
    marimba.play(25, 'g5:.5 g5 r:1 g5:.5 g5 r:1 | gb5:.5 gb5 r:1 gb5:.5 gb5 r:1 | f5:.5 f5 r:1 f5:.5 f5 r:1 | e5:.5 e5 r:1 e5:.5 e5 r:1 | eb5:.5 f5 g5 a5 bb5 a5 g5 f5 | eb5:.5 f5 g5 a5 bb5 c6 d6 eb6 | f6:.5 r:.5 f6:.5 r:.5 f6:.5 r:.5 f6:.5 r:.5 | f5:.5 r:.5 f5:.5 r:.5 f5:1 r:1', 0.66, legato=0.8)
    bass.play(25, 'g1:.5 g1 d2 g1 g1 d2 g1 d2 | gb1:.5 gb1 db2 gb1 gb1 db2 gb1 db2 | f1:.5 f1 c2 f1 f1 c2 f1 c2 | e1:.5 e1 bb1 e1 e1 bb1 e1 bb1 | eb2:.5 eb2 bb1 eb2 eb2 bb1 eb2 bb1 | c2:.5 c2 g1 c2 c2 g1 c2 g1 | f1:.5 f1 f2 f1 f1 f2 f1 f2 | f1:.5 r:.5 f1:.5 r:.5 f1:1 r:1', 0.68, legato=0.7)
    piano.play(25, 'r:1 <bb3 d4>:.5 r:1.5 <bb3 d4>:.5 r:.5 | r:1 <bb3 db4>:.5 r:1.5 <bb3 db4>:.5 r:.5 | r:1 <a3 c4>:.5 r:1.5 <a3 c4>:.5 r:.5 | r:1 <g3 bb3>:.5 r:1.5 <g3 bb3>:.5 r:.5 | <g3 bb3 eb4>:4 | <g3 bb3 eb4>:4 | <a3 c4 eb4>:2 <a3 c4 eb4 g4>:2 | r:4', 0.44, legato=0.7)
    types(25, 8, 0.66)
    for bar in range(1, 33):
        kit.play(bar, 'kick:1 snap:1 kick:1 snap:1' if bar % 8 else 'kick:.5 r:.5 kick:.5 r:.5 kick:1 r:1', 0.60)
        kit.play(bar, 'tick??:.5 tock??:.5 tick??:.5 tock??:.5 tick??:.5 tock??:.5 tick??:.5 tock??:.5', 0.50)
        if bar % 8:
            kit.play(bar, 'r:.5 chick?:.5 r:.5 chick?:.5 r:.5 chick?:.5 r:.5 chick?:.5', 0.56)
    return p


@music('office', vbr=6, use='the office')
def office():
    """Dry and light: marimba and bass say the same thing in two memos, a kalimba has a second thought, and the percussion is a
    typewriter, with a bell at the end of the line"""
    return clerks('office', 112, False)


@music('rush', vbr=6, use='Friday by day: three cases against the clock, and the run for the tram')
def rush():
    """The office tune at the speed of a Friday; the wall clock has joined the band"""
    return clerks('rush', 146, True)


@music('meeting', vbr=6, layers=('calm', 'engaged'), use='the meeting. The page starts it with the meeting and keeps it in step')
def meeting():
    """A metronome with opinions. One beat is one second; a bar has five, except the seventh, which holds its breath for a
    sixth, because Gwen does. Every bar leads up to its first beat, where the pointer lands and one may nod. The second layer
    knows the story's agenda: it goes quiet and sour before an offer"""
    # Bars of five seconds as in the running order: taps at 5 10 15 20 25 30 36 41 46 51 56.
    downs = [0, 5, 10, 15, 20, 25, 30, 36, 41, 46, 51, 56, 61]
    p = Piece('meeting', 60, 1, 61, ring=3.0, room=studio(), loud=-24.0)
    metro = p.part('metronome', Drums('metronome'), -6.5, room=-13, loose=0.0)
    bass = p.part('bass', Bass(), -8.0, room=-22, loose=0.003)
    marimba = p.part('marimba', Bars('marimba', 1.0), -7.5, pan=-0.2, room=-14, loose=0.003, layer=1)
    piano = p.part('piano', Felt(1.3, 1.2), -7.0, pan=0.15, room=-15, loose=0.003, layer=1)
    thumbs = p.part('thumbs', Thumbs(), -12.0, pan=0.3, room=-12, loose=0.003, layer=1)
    offers = {20, 41, 56}
    held = {36, 46}

    def at(part, when, k, long, v):
        part.events.append((when, long, k if not isinstance(k, str) or k in ('tick', 'tock', 'snap') else __import__('score').key(k), v, 0.0))

    for s in range(61):
        at(metro, s, 'tock' if s in downs else 'tick', 0.3, 0.62 if s in downs else 0.42)
    roots = ['d2', 'g1', 'c2', 'f2', 'bb1', 'e2', 'a1', 'd2', 'g2', 'c2', 'f1', 'bb1', 'a1']
    for i, down in enumerate(downs[:-1]):
        nxt = downs[i + 1]
        r = __import__('score').key(roots[i])
        # Two steps and a hop, and then the way to the next first beat.
        at(bass, down, r, 0.8, 0.60)
        at(bass, down + 1.5, r + 7, 0.4, 0.40)
        at(bass, down + 2, r + 12 if r < 38 else r, 0.7, 0.46)
        to = __import__('score').key(roots[i + 1])
        at(bass, nxt - 1.0, to - 2, 0.42, 0.50)
        at(bass, nxt - 0.5, to - 1, 0.42, 0.56)
    # What the metronome thinks of it, line by line.
    said = {
        5: [('f5', 1.0, .3), ('a5', 1.25, .3), ('c6', 1.5, .6)],                      # Good morning. I've brought slides.
        10: [('g5', 1.0, .3), ('g5', 1.25, .3), ('b5', 1.5, .3), ('d6', 1.75, .6)],     # This line goes up. That's good.
        15: [('e5', 1.0, .4), ('g5', 1.5, .4), ('bb5', 2.0, .8)],                      # We call it Colin.
        20: [('eb5', 1.0, .25), ('d5', 1.25, .25), ('db5', 1.5, .25), ('c5', 1.75, .9)], # Not your Saturday.
        25: [('a5', 1.6, .2), ('c6', 1.8, .2), ('a5', 2.0, .5)],
        30: [('f5', 1.6, .2), ('ab5', 1.8, .2), ('bb5', 2.0, .5)],
        36: [('d5', 1.0, .5), ('d5', 2.0, .5)],                                         # The heart of this company is ... the printer.
        41: [('gb5', 1.0, .25), ('f5', 1.25, .25), ('e5', 1.5, .25), ('eb5', 1.75, .9)],
        46: [('c5', 1.0, .3), ('e5', 1.25, .3), ('g5', 1.5, .3), ('bb5', 1.75, .3), ('d6', 2.0, .8)],
        51: [('f5', 1.0, .4), ('a5', 1.33, .4), ('c6', 1.66, .4), ('f6', 2.0, 1.0)],     # Have a good weekend.
    }
    for down, notes in said.items():
        for k, off, long in notes:
            at(marimba if down not in (15, 46) else thumbs, down + off, k, long, 0.50)
    for down in downs[1:-1]:
        n = down
        if n in offers:
            # Whole steps, and one of them missing: do not.
            for k, off in (('f4', -1.5), ('g4', -1.0), ('a4', -0.5)):
                at(piano, n + off, k, 0.4, 0.34)
            at(piano, n - 1.5, 'b3', 1.4, 0.26)
        elif n in held:
            for k, off in (('a4', -2.0), ('c5', -1.75), ('d5', -1.5)):
                at(marimba, n + off, k, 0.3, 0.46)
            at(piano, n - 0.5, 'e5', 0.3, 0.36)
        else:
            for k, off in (('a4', -1.0), ('c5', -0.75), ('d5', -0.5), ('e5', -0.25)):
                at(marimba, n + off, k, 0.22, 0.40 + 0.1 * (1 + off))
        if n in (25, 30):
            for off in (0.6,):
                at(piano, n + off, 'a4', 0.3, 0.36)
    for i, down in enumerate(downs[:-1]):
        chord = [('c4', 'e4', 'f4'), ('b3', 'd4', 'f4'), ('bb3', 'd4', 'e4'), ('a3', 'c4', 'e4'), ('ab3', 'c4', 'd4'), ('g#3', 'b3', 'd4'), ('g3', 'c#4', 'e4'), ('f3', 'a3', 'c4'), ('f3', 'b3', 'eb4'), ('e3', 'bb3', 'd4'), ('eb3', 'a3', 'c4'), ('ab3', 'c4', 'e4')][i]
        for k in chord:
            at(piano, down + 2.5, k, 0.35, 0.30)
            at(piano, down + 3.0, k, 0.35, 0.24)
    return p


@music('flat', vbr=6, use='the flat; the Wednesday without power')
def flat():
    """Felt piano, close, in the evening; somebody plays for a cat"""
    p = Piece('flat', [(1, 62), (8, 60), (8.9, 52), (9, 62), (16, 60), (16.8, 48), (17, 62), (24, 58), (25, 50)], 4, 24, ring=4.5, room=studio(), loud=-24.0)
    right = p.part('right', Felt(0.95), 0.0, room=-12, loose=0.012)
    left = p.part('left', Felt(0.9), -4.0, room=-12, loose=0.010)
    glass = p.part('glass', Glass(2.0, 0.8), -21.0, room=-6, width=1.2)
    a = 'g4:1.5 bb4:.5 d5:2 | c5:1 bb4:1 f4:2 | eb4:1.5 g4:.5 bb4:2 | a4:1 g4:1 f4:2 | d5:1.5 f5:.5 a5:2 | g5:1 f5:1 d5:2 | eb5:1 d5:1 c5:1 g4:1 | a4:3 r:1'
    a2 = 'g4:1.5 bb4:.5 d5:2 | c5:1 bb4:1 f5:2 | eb5:1 d5:.5 c5:.5 bb4:2 | c5:1 d5:1 f#4:2 | bb4:1.5 a4:.5 g4:2 | r:1 g4:1 a4:1 bb4:1 | d5:1.5 c5:.5 bb4:1 c5:1 | bb4:3 r:1'
    la = 'eb2:1 bb2:1 g3:2 | d2:1 bb2:1 f3:2 | c2:1 g2:1 eb3:2 | f2:1 c3:1 eb3:2 | bb1:1 f2:1 d3:1 a3:1 | g1:1 d2:1 bb2:1 f3:1 | c2:1 g2:1 eb3:1 bb3:1 | f2:1 c3:1 eb3:2'
    la2 = 'eb2:1 bb2:1 g3:2 | d2:1 bb2:1 f3:2 | c2:1 g2:1 eb3:2 | f#1:1 c3:1 d3:2 | g1:1 d2:1 bb2:1 d3:1 | c2:1 bb2:1 e3:2 | f1:1 eb2:1 g2:1 bb2:1 | bb1:1 f2:1 d3:2'
    right.play(1, a, 0.48, legato=1.03, pedal=4)
    left.play(1, la, 0.34, pedal=4)
    right.play(9, a2, 0.50, legato=1.03, pedal=4)
    left.play(9, la2, 0.35, pedal=4)
    right.play(17, 'f5:1.5 d5:.5 c5:1 bb4:1 | <eb5 g5>:2 <d5 f5>:2 | c5:1.5 bb4:.5 g4:1 eb5:1 | d5:2 a4:2 | bb4:1 d5:1 f5:1 a5:1 | g5:1.5 f5:.5 d5:2 | c5:1 bb4:1 g4:1 a4:1 | <bb4 d5>:4', 0.46, legato=1.03, pedal=4)
    left.play(17, 'bb1:1 f2:1 d3:2 | eb2:1 bb2:1 g3:2 | c2:1 g2:1 eb3:2 | d2:1 a2:1 f3:2 | g1:1 d2:1 bb2:2 | c2:1 g2:1 bb2:1 e3:1 | f1:1 c2:1 eb3:2 | bb1:1 f2:1 c3:1 d3:1', 0.34, pedal=4)
    for bar, keys, long in ((5, 'd4 f4', 8), (9, 'bb3 d4', 8), (13, 'bb3 d4', 7), (17, 'd4 f4', 7), (21, 'bb3 f4', 7)):
        glass.events += [((bar - 1) * 4, long, __import__('score').key(k), 0.28, 0.0) for k in keys.split()]
    return p


@music('supper', vbr=6, use='Wednesday, the noodle bar in the rain')
def supper():
    """A guitar with nylon strings and nowhere to be, felt piano, a bass that has taken its coat off. The good chords, and rain"""
    p = Piece('supper', 70, 4, 28, swing=0.56, ring=4.0, room=studio(), loud=-22.0)
    guitar = p.part('guitar', Nylon(), -2.0, pan=-0.22, room=-14, loose=0.008)
    piano = p.part('piano', Felt(1.15), -1.0, pan=0.12, room=-13, loose=0.010, lean=0.008)
    vibes = p.part('vibes', Bars('vibes', 1.5, 3.6), -13.0, pan=0.3, room=-9, loose=0.012)
    bass = p.part('bass', Bass(), -7.5, room=-22, loose=0.006)
    kit = p.part('kit', Drums(), -4.0, room=-15, loose=0.006)
    # Ebmaj9  Cm9  Fm9  Bb13  Gm7  C7b9  Fm9 Bb13  Ebmaj9
    ga = 'eb3:.5 bb3 d4 f4 g4 f4 d4 bb3 | c3:.5 g3 bb3 d4 eb4 d4 bb3 g3 | f3:.5 c4 eb4 g4 ab4 g4 eb4 c4 | bb2:.5 ab3 c4 d4 g4 d4 c4 ab3 | g2:.5 f3 bb3 d4 f4 d4 bb3 f3 | c3:.5 e3 bb3 db4 e4 db4 bb3 e3 | f3:.5 c4 eb4 ab4 bb2 ab3 d4 g4 | eb3:.5 bb3 d4 g4 f4:2'
    gb = 'ab2:.5 eb3 c4 g4 eb4 c4 g3 eb3 | ab2:.5 f3 cb4 eb4 f4 eb4 cb4 f3 | g2:.5 d3 bb3 f4 d4 bb3 f3 d3 | c3:.5 g3 bb3 eb4 d4 bb3 g3 eb3 | f2:.5 eb3 a3 c4 g4 c4 a3 eb3 | f2:.5 eb3 a3 d4 g4 d4 a3 eb3 | f2:.5 eb3 ab3 c4 eb4 c4 ab3 eb3 | bb2:.5 ab3 c4 eb4 d4:2'.replace('cb4', 'b3')
    la = 'eb2:2.5 bb1:.5 eb2:1 | c2:2.5 g1:.5 c2:1 | f1:2.5 c2:.5 f2:1 | bb1:2.5 f1:.5 bb1:1 | g1:2.5 d2:.5 g1:1 | c2:2.5 g1:.5 e1:1 | f1:2 bb1:2 | eb2:3 d2:1'
    lb = 'ab1:3 eb2:1 | ab1:3 b1:1 | g1:3 d2:1 | c2:3 bb1:1 | f1:3 c2:1 | f1:3 a1:1 | f1:3 c2:1 | bb1:2 c2:1 d2:1'
    guitar.play(1, 'eb3:.5 bb3 d4 f4 g4 f4 d4 bb3 | c3:.5 g3 bb3 d4 eb4 d4 bb3 g3 | f3:.5 c4 eb4 g4 ab4 g4 eb4 c4 | bb2:.5 ab3 c4 d4 g4 d4 c4 ab3', 0.42, pedal=4)
    bass.play(3, 'f1:2.5 c2:.5 f2:1 | bb1:2.5 f1:.5 bb1:1', 0.5)
    for bar, g, l in ((5, ga, la), (13, gb, lb), (21, ga, la)):
        guitar.play(bar, g, 0.44, pedal=4)
        bass.play(bar, l, 0.56, legato=0.95)
    piano.play(5, 'r:1 g4:.5 bb4:.5 d5:2 | c5:1.5 bb4:.5 g4:2 | r:1 ab4:.5 c5:.5 eb5:1.5 g5:.5 | f5:1 d5:1 c5:2 | r:1 bb4:.5 d5:.5 f5:2 | e5:1 db5:.5 bb4:.5 g4:2 | ab4:1 c5:1 bb4:1 d5:1 | g4:3 r:1', 0.50, legato=1.05, pedal=4)
    piano.play(13, '{b4}c5:3 eb5:1 | b4:2.5 ab4:.5 f4:1 | bb4:3 d5:1 | g4:1.5 f4:.5 eb4:2 | r:1 a4:.5 c5:.5 g5:2 | f5:1 eb5:.5 d5:.5 c5:1 a4:1 | ab4:1.5 c5:.5 eb5:1 g5:1 | f5:2 {eb5}d5:2', 0.52, legato=1.05, pedal=4)
    piano.play(21, 'r:1 g4:.5 bb4:.5 d5:1 f5:1 | eb5:1.5 d5:.5 bb4:2 | r:1 ab4:.5 c5:.5 eb5:1 g5:1 | {g5}ab5:1 g5:1 d5:2 | f5:1.5 d5:.5 bb4:1 g4:1 | e4:1 bb4:.5 db5:.5 c5:2 | ab4:1 c5:1 d5:1 g4:1 | bb4:2 <g4 d5>:2', 0.50, legato=1.05, pedal=4)
    vibes.play(13, 'r:2 <g4 c5>:2 | r:2 <f4 b4>:2 | r:2 <f4 bb4>:2 | r:2 <eb4 g4>:2 | r:2 <eb4 a4>:2 | r:2 <d4 a4>:2 | r:2 <eb4 ab4>:2 | r:2 <d4 ab4>:2', 0.34, legato=1.0)
    vibes.play(28, 'r:2 f5:.5 g5:.5 bb5:1', 0.30, legato=1.5)
    brushes(p, 'supper brushes', 7.0, [0.2, 0.8, 0.2, 0.8], 5, 28)
    for bar in range(5, 29):
        kit.play(bar, 'kick??:2.5 kick??:.5 r:1', 0.55)
        kit.play(bar, 'r:3 brush??:1' if bar % 4 else 'r:3 brush??:.5 brush??:.5', 0.55)
    return p
