"""The waltz of the Long Avenue, which is missing one note.

Twice in its second half the tune climbs five whole steps, F G A B C sharp, and wants to go home to D: half a step. That
note is not there. On the music box the tongue is broken; the piano does not play it, because it has learned the tune from
the box; in the raid the whole band stops. It is written as `HOME`, and it sounds for the first time at sunrise on Friday,
when somebody nods.

    title    the box is wound up; everything starts here
    dawn     Friday, sunrise: in major, and whole
    sunday   Saturday: the band from the tram plays it, by day, the only time
"""
import numpy as np

from band import Bars, Bass, Box, Drums, Felt, Glass, Nylon, Organ, Thumbs, swirl
from kit import SR, add, air, band, db, dice, ends, line, low, pan, pings, salon, secs, studio, tone, wide, within
from matter import struck, spread
from score import Piece

from . import music

# The tune, bar by bar. `H` is where home would be.
A1 = 'f5:2 e5:.5 f5:.5 | d5:2 a4:1 | bb5:2 a5:.5 bb5:.5 | g5:3 | e5:1 f5:1 g5:1 | a5:2 c5:1 | bb4:1 d5:1 g5:1 | f5:1 e5:2'
A2 = 'f5:2 e5:.5 f5:.5 | d5:2 a5:1 | bb5:2 a5:.5 bb5:.5 | g5:2 e5:1 | f5:1 g5:1 a5:1 | b5:1 c#6:2 | H:3 | r:3'
B1 = 'a5:2 g5:.5 a5:.5 | g5:2 c5:1 | c6:2 bb5:.5 c6:.5 | a5:3 | bb5:1 a5:1 g5:1 | e6:1 H:1 c6:1 | a5:2 f5:1 | g5:1 e5:1 c#5:1'
B2 = 'a5:2 g5:.5 a5:.5 | g5:2 c6:1 | bb5:2 a5:.5 bb5:.5 | g5:2 e5:1 | f5:1 g5:1 a5:1 | b5:1 c#6:2 | H:3 | r:3'


def missing(text):
    return text.replace('H', 'r')


def whole(text):
    return text.replace('H', 'd6')


def bright(text):
    """The same tune when the sun is out: every F and B flat is raised, and nothing else has to change."""
    import re

    text = re.sub(r'\bf(\d)', r'f#\1', whole(text))
    text = re.sub(r'\bbb(\d)', r'b\1', text)
    return re.sub(r'\bc(\d)', r'c#\1', text)


def winding(d):
    """The first sound of the game: a key is turned in the back of a small box, three times."""
    x = np.zeros(secs(2.6))
    for turn, start in enumerate((0.10, 0.78, 1.44)):
        n = [9, 8, 7][turn]
        for i in range(n):
            t = start + 0.40 * (i / n) ** 1.15
            y = struck(0.05, [d.normal(1750, 30), 2980, 4600, 7300], [0.5, 0.6, 0.35, 0.2], [0.012, 0.008, 0.005, 0.003], 0.13, d, 0.4)
            y += struck(0.05, [377, 602, 948], [0.25, 0.25, 0.15], [0.02, 0.015, 0.01], 0.7, d)
            add(x, y, t, 0.55 + 0.45 * i / n)
        # The spring takes it.
        m = secs(0.42)
        s = np.arange(m) / SR
        f = 210 + 90 * s / 0.42 + 25 * turn
        add(x, np.sin(2 * np.pi * np.cumsum(f) / SR) * np.sin(np.pi * s / 0.42) * 0.04 + 0.02 * np.sin(2 * np.pi * np.cumsum(f * 2.7) / SR) * np.sin(np.pi * s / 0.42), start)
    add(x, struck(0.2, [420, 910, 1880], [0.5, 0.4, 0.2], [0.05, 0.03, 0.015], 0.6, d), 2.08, 0.7)
    return pan(x, 0.22)


def works(d, sec, much=1.0):
    """While it plays, its works can be heard: a fly that brakes, a wheel with a mark on it."""
    n = secs(sec)
    x = band(air(n, d), 1400, 5200, 1) * 0.010
    at = np.arange(0.05, sec - 0.05, 0.0633) + d.normal(0, 0.0018, len(np.arange(0.05, sec - 0.05, 0.0633)))
    x += pings(n, at, d.normal(2600, 90, len(at)), 0.0045 * (1 + 0.8 * np.sin(2 * np.pi * at / 1.02)), 0.006, d)
    return pan(ends(x, 0.05, 0.4) * much, 0.22)


#: What the lower tongues of the box play under its tune: one, and a small two and three.
def box_under(part, bar, roots, vel=0.34):
    """`roots`: for every bar (low, two upper notes)."""
    for i, (a, b, c) in enumerate(roots):
        part.play(bar + i, f'{a}:1 {b}:1 {c}:1', vel)


UNDER_A2 = [('d4', 'a4', 'f4'), ('c4', 'a4', 'f4'), ('bb3', 'f4', 'd4'), ('g4', 'bb4', 'e4'), ('a3', 'd4', 'f4'), ('a3', 'g4', 'e4'), ('d4', 'a4', 'f4'), ('d4', 'a4', 'f4')]


def gaps(part, box, bar, text, vel=0.5):
    """The pin that comes round where the tongue is missing."""
    from score import read

    piece = part.piece
    notes, _ = read(text.replace('H', 'gap'), piece.meter)
    for at, long, keys, accent, grace in notes:
        if keys == ['gap']:
            part.events.append(((bar - 1) * piece.meter + at, 0.1, 'gap', vel, 0.0))


class BoxWithGap(Box):
    def hit(self, what, vel):
        return self.gap(vel)


@music('title', vbr=5, use='the title: 0 of 6')
def title():
    """The box is wound up and plays the second half of its tune alone, with the hole in it. Then the felt piano, which has
    learned it from the box, hole and all, with glass behind it"""
    p = Piece('title', [(1, 88), (2.9, 88), (3, 95), (9, 88), (10.5, 82), (11, 84), (17, 88), (18.4, 78), (19, 86), (23, 88), (25, 74), (27, 84), (31, 92), (34.4, 80), (35, 88), (39, 92), (41, 74), (43, 88), (47, 86), (49, 70), (53, 62)],
              3, 52, ring=4.0, room=salon(), loud=-20.0)
    box = BoxWithGap()
    b = p.part('box', box, -8.0, room=-9, loose=0.003, lean=0.0)
    piano = p.part('piano', Felt(), 2.0, room=-13, loose=0.007)
    left = p.part('left', Felt(), 0.0, room=-13, loose=0.007)
    glass = p.part('glass', Glass(1.6), -13.5, room=-5, width=1.2)
    bass = p.part('bass', Bass(), -10.0, room=-20, loose=0.006)
    p.lay(winding(dice('winding')), -15.5, room=-8)
    w = np.zeros((2, secs(p.sec(10 * 3) + 1)))
    add(w, works(dice('works'), p.sec(9 * 3 + 2) - p.sec(5.4)), p.sec(5.4))
    p.lay(w, 0, room=-14)

    # 3: the box, alone.
    b.play(3, missing(A2), 0.62)
    gaps(b, box, 3, A2, 0.8)
    box_under(b, 3, UNDER_A2)

    # 11: the piano, an octave lower, where a voice would be.
    sing = dict(legato=1.02, pedal=3)
    piano.play(11, missing(A1), 0.54, up=-12, **sing, swell=(0.95, 1.05))
    piano.play(19, missing(A2), 0.56, up=-12, **sing, swell=(0.95, 1.2))
    left.play(11, 'd2:1 a2:1 f3:1 | c#2:1 a2:1 f3:1 | bb1:1 g2:1 d3:1 | a1:1 g2:1 d3:1 | g1:1 bb2:1 e3:1 | f1:1 c3:1 a3:1 | bb1:1 g2:1 d3:1 | a1:1 g2:1 c#3:1', 0.36, pedal=3)
    left.play(19, 'd2:1 a2:1 f3:1 | c2:1 a2:1 f3:1 | bb1:1 a2:1 d3:1 | g1:1 bb2:1 e3:1 | a1:1 a2:1 <d3 f3>:1 | a1:1 g2:1 c#3:1 | d2:1 a2:1 f3:1 | a3:3', 0.37, pedal=3)
    for bar, long, keys, v in ((11, 6, 'a3 f4', .22), (13, 6, 'g3 d4', .24), (15, 3, 'g3 e4', .24), (16, 3, 'a3 c4', .26), (17, 3, 'bb3 d4', .26), (18, 3, 'g3 c#4', .24),
                               (19, 3, 'a3 f4', .30), (20, 3, 'c4 a4', .30), (21, 3, 'bb3 f4', .32), (22, 3, 'bb3 e4', .32), (23, 3, 'a3 d4', .34), (24, 3, 'g3 c#4 e4', .36), (25, 6, 'a3 f4 a4', .34)):
        glass.play(bar, f'<{keys}>:{long}', v, legato=1.0)

    # 27: the other half, which remembers that there was somebody else.
    piano.play(27, missing(B1), 0.62, **sing, swell=(1.0, 1.05))
    piano.play(35, missing(B2), 0.64, **sing, swell=(1.0, 1.15))
    left.play(27, 'bb2:1 <f3 d4>:1 <a3 d4>:1 | bb2:1 <e3 c4>:1 <g3 c4>:1 | a2:1 <f3 c4>:1 <a3 c4>:1 | d3:1 <a3 d4>:1 <a3 f4>:1 | g2:1 <f3 bb3>:1 <bb3 d4>:1 | c3:1 <g3 bb3>:1 <bb3 e4>:1 | f2:1 <e3 a3>:1 <a3 c4>:1 | c#3:1 <g3 a3>:1 <a3 e4>:1',
              0.36, pedal=3, roll=0.009)
    left.play(35, 'bb2:1 <f3 d4>:1 <a3 d4>:1 | c3:1 <e3 bb3>:1 <g3 c4>:1 | g2:1 <f3 bb3>:1 <bb3 d4>:1 | e2:1 <d3 bb3>:1 <g3 d4>:1 | a2:1 <f3 d4>:2 | a2:1 <g3 c#4>:1 <a3 e4>:1 | d2:1 <a2 f3>:1 <d3 a3>:1 | <a3 f4>:3',
              0.37, pedal=3, roll=0.009)
    bass.play(27, 'bb1:3 | bb1:3 | a1:3 | d2:2 c2:1 | g1:3 | c2:3 | f1:3 | c#2:3 | bb1:3 | c2:3 | g1:3 | e1:3 | a1:3 | a1:2 a1?:1 | d2:3', 0.42, legato=0.92)
    for bar, long, keys, v in ((27, 3, 'a3 d4 f4', .34), (28, 3, 'g3 c4 e4', .34), (29, 3, 'a3 c4 f4', .36), (30, 3, 'a3 d4 f4', .36), (31, 3, 'bb3 d4 f4', .36), (32, 3, 'bb3 e4 g4', .38), (33, 3, 'a3 c4 e4', .36),
                               (34, 3, 'a3 c#4 g4', .34), (35, 3, 'a3 d4 f4', .38), (36, 3, 'bb3 c4 e4', .38), (37, 3, 'bb3 d4 f4', .38), (38, 3, 'bb3 d4 g4', .36), (39, 3, 'a3 d4 f4', .38), (40, 3, 'g3 c#4 e4', .42),
                               (41, 6, 'a3 d4 a4', .36)):
        glass.play(bar, f'<{keys}>:{long}', v, legato=1.0)
    # The box listens to the end of it, an octave higher where it can.
    b.play(39, 'f5:1 g5:1 a5:1 | b5:1 c#6:2', 0.34)

    # 43: both together, once more, and then only what stands under it.
    b.play(43, missing(A2), 0.52)
    gaps(b, box, 43, A2, 0.75)
    piano.play(43, 'f4:2 e4:.5 f4:.5 | d4:2 a4:1 | bb4:2 a4:.5 bb4:.5 | g4:2 e4:1 | f4:1 g4:1 a4:1 | b4:1 c#5:2 | r:3 | r:3', 0.40, **sing)
    left.play(43, 'd3:1 a3:1 f3:1 | c3:1 a3:1 f3:1 | bb2:1 f3:1 d3:1 | g2:1 e3:1 bb3:1 | a2:1 f3:1 d3:1 | a2:1 g3:1 e3:1 | d2:1 a2:1 f3:1 | d3:1 a3:1 f3:1 | d2:1 a2:1 f3:1 | <d3 a3>:3', 0.30, pedal=3, swell=(1, .8))
    for bar, long, keys, v in ((43, 3, 'a3 f4', .26), (44, 3, 'c4 f4', .26), (45, 3, 'bb3 f4', .28), (46, 3, 'bb3 e4', .28), (47, 3, 'a3 d4', .28), (48, 3, 'g3 c#4', .30), (49, 9, 'a3 f4 a4', .30)):
        glass.play(bar, f'<{keys}>:{long}', v, legato=1.0)
    return p


# ---------------------------------------------------------------- Friday, sunrise


@music('dawn', vbr=4, again=11, use='Friday: the sun comes up over the Avenue')
def dawn():
    """It begins with the one note that was missing, on the box, alone. Then the same tune in the light: every F and every B
    flat half a step higher, felt piano, glass, a guitar, bells, pipes; and at the end of each climb it is home"""
    p = Piece('dawn', [(1, 58), (3.5, 58), (4, 84), (9, 84), (10.7, 74), (11, 88), (17, 90), (18.6, 78), (19, 90), (24, 92), (25, 80), (27, 92), (34.5, 84), (35, 94), (40, 92), (41, 84), (43, 94), (47, 96), (48.7, 74), (49, 86), (51, 78), (52, 70), (53, 66)],
              3, 52, ring=5.0, room=salon(), loud=-18.5)
    box = Box()
    b = p.part('box', box, -9.0, room=-8, loose=0.003)
    piano = p.part('piano', Felt(1.25), 0.5, room=-14, loose=0.006)
    left = p.part('left', Felt(1.1), -1.0, room=-14, loose=0.006)
    glass = p.part('glass', Glass(1.4), -14.0, room=-6, width=1.2)
    bass = p.part('bass', Bass(), -8.0, room=-20, loose=0.005)
    guitar = p.part('guitar', Nylon(), -8.5, pan=-0.25, room=-13, loose=0.006)
    vibes = p.part('vibes', Bars('vibes', 1.3, 4.2), -13.0, pan=0.2, room=-10, loose=0.006)
    bells = p.part('bells', Bars('bells', 1.2), -16.5, pan=0.1, room=-6)
    pipes = p.part('pipes', Organ(((8, 'flute', 1.0), (4, 'flute', 0.45), (16, 'flute', 0.5)), 0.5, 0.4), -14.0, room=-7, width=1.1)

    # Home. And for a while nothing else, because nothing else is needed.
    b.play(1, 'd6:9', 0.80, legato=1.0)
    b.play(1, 'd5:9', 0.34, legato=1.0)
    glass.play(1, 'r:1 <d4 a4>:11', 0.30, legato=1.0)
    glass.play(3, 'r:0.5 f#4:8.5', 0.24, legato=1.0) if False else None
    glass.play(3, 'f#4:6', 0.26, legato=1.0)
    glass.play(5, '<g4 b4 d5>:6 | <e4 g4 a4>:3 | <e4 g4 c#5>:3 | <f#4 a4 d5>:6'.replace(':6 |', ':3 | r:0 |', 0), 0.30, legato=1.0) if False else None
    for bar, long, keys, v in ((5, 3, 'd4 g4 b4', .28), (6, 3, 'd4 f#4 b4', .28), (7, 3, 'e4 g4 b4', .30), (8, 3, 'e4 g4 c#5', .32), (9, 6, 'd4 f#4 a4', .30)):
        glass.play(bar, f'<{keys}>:{long}', v, legato=1.0)
    # The first light: one note after the other finds out that it may.
    piano.play(4, 'r:2 a3:1 | <b3 d4>:3 | f#4:2 d4:1 | e4:3 | <a3 c#4>:2 g4:1 | f#4:3 | r:3', 0.42, pedal=3)
    left.play(4, 'd2:3 | g2:1 d3:1 g3:1 | b1:1 f#2:1 d3:1 | e2:1 b2:1 g3:1 | a1:1 e2:1 g3:1 | d2:1 a2:1 f#3:1 | a3:3', 0.36, pedal=3)

    # 11: the tune, and the room it had been waiting for.
    sing = dict(legato=1.02, pedal=3)
    piano.play(11, bright(A1), 0.62, up=-12, **sing, swell=(0.95, 1.08))
    piano.play(19, bright(A2), 0.66, up=-12, **sing, swell=(0.95, 1.2))
    b.play(19, bright(A2), 0.36)
    left.play(11, 'd2:1 a2:1 f#3:1 | f#1:1 a2:1 d3:1 | g1:1 b2:1 d3:1 | g1:1 d3:1 g3:1 | a1:1 g2:1 c#3:1 | f#1:1 c#3:1 a3:1 | e2:1 b2:1 g3:1 | a1:1 g2:1 c#3:1', 0.42, pedal=3)
    left.play(19, 'd2:1 a2:1 f#3:1 | b1:1 a2:1 d3:1 | g1:1 b2:1 f#3:1 | e2:1 b2:1 g3:1 | a1:1 a2:1 <d3 f#3>:1 | a1:1 g2:1 c#3:1 | d2:1 a2:1 f#3:1 | d3:1 a3:1 d4:1', 0.43, pedal=3)
    bass.play(11, 'd2:3 | f#1:3 | g1:3 | g1:2 b1:1 | a1:3 | f#1:3 | e1:3 | a1:3 | d2:3 | b1:3 | g1:3 | e1:3 | a1:3 | a1:2 a1:1 | d2:3 | d2:2 c#2:1', 0.52, legato=0.94)
    guitar.play(19, 'd3:.5 a3 d4 f#4 a4 f#4 | b2:.5 f#3 a3 d4 f#4 d4 | g2:.5 d3 f#3 b3 d4 b3 | e3:.5 b3 d4 g4 b4 g4 | a2:.5 f#3 a3 d4 f#4 d4 | a2:.5 g3 c#4 e4 g4 e4 | d3:.5 a3 d4 f#4 a4 d5 | a4:.5 f#4 d4 a3 f#3 d3', 0.40, pedal=3)
    for bar, long, keys, v in ((11, 3, 'a3 d4 f#4', .30), (12, 3, 'a3 d4', .28), (13, 3, 'b3 d4 g4', .30), (14, 3, 'b3 d4 g4', .30), (15, 3, 'a3 c#4 g4', .30), (16, 3, 'a3 c#4 e4', .32), (17, 3, 'b3 e4 g4', .32),
                               (18, 3, 'a3 c#4 g4', .32), (19, 3, 'a3 d4 f#4', .34), (20, 3, 'b3 d4 a4', .34), (21, 3, 'b3 d4 f#4', .36), (22, 3, 'b3 e4 g4', .36), (23, 3, 'a3 d4 f#4', .38), (24, 3, 'g3 c#4 e4', .42),
                               (25, 6, 'a3 d4 f#4 a4', .42)):
        glass.play(bar, f'<{keys}>:{long}', v, legato=1.0)
    bells.play(25, 'd6:1 a6:1 d7:1 | r:3', 0.42)

    # 27: somebody else, whom nobody has seen.
    piano.play(27, bright(B1), 0.68, **sing, swell=(1.0, 1.05))
    piano.play(35, bright(B2), 0.70, **sing, swell=(1.0, 1.2))
    vibes.play(27, 'r:1 f#4:1 b4:1 | r:1 e4:1 a4:1 | r:1 g4:1 c#5:1 | r:1 f#4:1 d5:1 | r:1 d4:1 g4:1 | r:1 e4:1 g4:1 | r:1 f#4:1 a4:1 | r:1 e4:1 g4:1', 0.42, pedal=3)
    vibes.play(35, 'r:1 f#4:1 b4:1 | r:1 e4:1 a4:1 | r:1 d4:1 g4:1 | r:1 d4:1 b4:1 | r:1 f#4:1 a4:1 | r:1 e4:1 g4:1 | f#4:1 a4:1 d5:1 | f#5:3', 0.44, pedal=3)
    left.play(27, 'g2:1 <d3 f#3>:1 <b3 d4>:1 | a2:1 <e3 a3>:1 <c#4 e4>:1 | f#2:1 <c#3 a3>:1 <c#4 e4>:1 | b2:1 <f#3 a3>:1 <d4 f#4>:1 | e2:1 <d3 g3>:1 <b3 d4>:1 | a2:1 <g3 b3>:1 <c#4 e4>:1 | d2:1 <c#3 f#3>:1 <a3 c#4>:1 | c#3:1 <g3 a3>:1 <a3 e4>:1',
              0.42, pedal=3, roll=0.008)
    left.play(35, 'g2:1 <d3 f#3>:1 <b3 d4>:1 | a2:1 <e3 g3>:1 <c#4 e4>:1 | g2:1 <d3 f#3>:1 <b3 d4>:1 | e2:1 <d3 g3>:1 <b3 d4>:1 | a2:1 <f#3 d4>:2 | a2:1 <g3 c#4>:1 <a3 e4>:1 | d2:1 <a2 f#3>:1 <d3 a3>:1 | <a3 f#4>:3',
              0.44, pedal=3, roll=0.008)
    bass.play(27, 'g1:3 | a1:3 | f#1:3 | b1:2 a1:1 | e1:3 | a1:3 | d2:3 | c#2:3 | g1:3 | a1:3 | g1:3 | e1:3 | a1:3 | a1:2 a1:1 | d2:3 | d2:2 a1:1', 0.56, legato=0.94)
    pipes.play(27, '<g3 d4 f#4>:3 | <a3 e4>:3 | <f#3 c#4 e4>:3 | <b3 d4 f#4>:3 | <e3 b3 d4>:3 | <a3 c#4 g4>:3 | <d3 a3 c#4>:3 | <c#3 g3 e4>:3 | <g3 d4 f#4>:3 | <a3 e4 g4>:3 | <g3 d4 b4>:3 | <e3 b3 g4>:3 | <a3 d4 f#4>:3 | <a3 c#4 g4>:3 | <d3 a3 f#4 d5>:6', 0.50, legato=1.02) if False else None
    for i, keys in enumerate(('g3 d4 f#4', 'a3 e4 a4', 'f#3 c#4 e4', 'b3 d4 f#4', 'e3 b3 d4', 'a3 c#4 g4', 'd3 a3 c#4', 'c#3 g3 e4', 'g3 d4 f#4', 'a3 e4 g4', 'g3 d4 b4', 'e3 b3 g4', 'a3 d4 f#4', 'a3 c#4 g4')):
        pipes.play(27 + i, f'<{keys}>:3', 0.36 + 0.016 * i, legato=1.01)
    pipes.play(41, '<d3 a3 d4 f#4>:3', 0.60, legato=2.0)
    bells.play(35, 'r:9 | r:3 | f#5:1 g5:1 a5:1 | b5:1 c#6:2 | d6:3 | a6:1 d7:2'.replace('r:9 | r:3 |', 'r:3 | r:3 | r:3 | r:3 |'), 0.50)

    # 43: everybody.
    piano.play(43, bright(A2), 0.74, **sing, swell=(0.95, 1.15))
    piano.play(43, bright(A2), 0.50, up=-12, **sing)
    b.play(43, bright(A2), 0.50)
    left.play(43, 'd2:1 <a2 f#3>:1 <d3 a3>:1 | b1:1 <a2 f#3>:1 <d3 a3>:1 | g1:1 <b2 f#3>:1 <d3 b3>:1 | e2:1 <b2 g3>:1 <e3 b3>:1 | a1:1 <a2 f#3>:1 <d3 a3>:1 | a1:1 <g2 e3>:1 <c#3 a3>:1 | d2:1 a2:1 d3:1 | f#3:1 a3:1 d4:1 | <d2 a2>:3 | <d3 a3 f#4>:3',
              0.50, pedal=3)
    guitar.play(43, 'd3:.5 a3 d4 f#4 a4 f#4 | b2:.5 f#3 a3 d4 f#4 d4 | g2:.5 d3 f#3 b3 d4 b3 | e3:.5 b3 d4 g4 b4 g4 | a2:.5 f#3 a3 d4 f#4 d4 | a2:.5 g3 c#4 e4 g4 e4 | d3:.5 a3 d4 f#4 a4 d5 | f#5:3', 0.46, pedal=3)
    bass.play(43, 'd2:3 | b1:3 | g1:3 | e1:3 | a1:3 | a1:2 a1:1 | d2:3 | d2:3 | d2:6'.replace(' | d2:6', ' | d2:3'), 0.58, legato=0.95)
    for i, keys in enumerate(('d3 a3 d4 f#4', 'b2 a3 d4 f#4', 'g2 b3 d4 f#4', 'e3 b3 e4 g4', 'a2 a3 d4 f#4', 'a2 g3 c#4 e4')):
        pipes.play(43 + i, f'<{keys}>:3', 0.46 + 0.03 * i, legato=1.01)
    pipes.play(49, '<d3 a3 d4 f#4 a4>:3', 0.60, legato=2.6)
    bells.play(47, 'f#5:1 g5:1 a5:1 | b5:1 c#6:2 | d6:1 a6:1 d7:1 | r:3', 0.55)
    vibes.play(43, 'r:1 a4:1 d5:1 | r:1 a4:1 f#4:1 | r:1 f#4:1 b4:1 | r:1 g4:1 b4:1 | r:1 a4:1 d5:1 | r:1 e4:1 g4:1 | f#4:1 a4:1 d5:1 | f#5:3', 0.48, pedal=3)
    for bar, long, keys, v in ((43, 3, 'a3 d4 f#4', .36), (44, 3, 'b3 d4 a4', .36), (45, 3, 'b3 d4 f#4', .38), (46, 3, 'b3 e4 g4', .38), (47, 3, 'a3 d4 f#4', .42), (48, 3, 'g3 c#4 e4', .46), (49, 11, 'a3 d4 f#4 a4', .44)):
        glass.play(bar, f'<{keys}>:{long}', v, legato=1.0)
    # And the box has the last word, very small.
    b.play(51, 'r:1 a5:1 d6:1 | r:3', 0.34)
    return p


# ---------------------------------------------------------------- Saturday


@music('sunday', vbr=5, use='Saturday, the roof, the credits: the night\'s tune by day')
def sunday():
    """The band from the tram has heard it somewhere. A jazz waltz with sleepy brushes, whole, and nobody makes anything of it"""
    bars = 68
    p = Piece('sunday', 126, 3, bars, swing=0.60, ring=3.5, room=studio(), loud=-20.0)
    piano = p.part('piano', Felt(1.35), 0.0, room=-15, loose=0.008, lean=0.006)
    left = p.part('left', Felt(1.2), -4.0, room=-15, loose=0.007)
    vibes = p.part('vibes', Bars('vibes', 1.2), -7.5, pan=0.28, room=-12, loose=0.009, lean=0.010)
    bass = p.part('bass', Bass(), -8.0, room=-22, loose=0.006, lean=-0.004)
    kit = p.part('kit', Drums(), -4.5, room=-16, loose=0.005)
    guitar = p.part('guitar', Nylon(), -10.0, pan=-0.32, room=-14, loose=0.009)

    A = ['d2:2 a2:1 | b1:2 f#2:1 | g1:2 d2:1 | e2:2 b1:1 | a1:2 e2:1 | f#1:2 b1:1 | e2:2 b1:1 | a1:1 b1:1 c#2:1',
         'd2:2 a2:1 | b1:2 f#2:1 | g1:2 d2:1 | e2:1 f#2:1 g2:1 | a1:2 a2:1 | a1:1 b1:1 c#2:1 | d2:2 a1:1 | d2:1 c#2:1 b1:1']
    B = ['g1:2 d2:1 | a1:2 e2:1 | f#1:2 c#2:1 | b1:2 f#2:1 | e2:2 b1:1 | a1:2 e2:1 | d2:2 a1:1 | c#2:1 b1:1 a1:1',
         'g1:2 d2:1 | a1:2 e2:1 | g1:2 b1:1 | e2:1 d2:1 b1:1 | a1:2 a2:1 | a1:1 b1:1 c#2:1 | d2:2 a1:1 | d2:3']
    # Hands that know where the next chord is and are in no hurry: one on two-and, or on two and three.
    CA = ['r:1.5 <f#3 a3 c#4 e4>:1.5 | r:1.5 <f#3 a3 d4>:1.5 | r:1.5 <f#3 b3 d4>:1.5 | r:1 <g3 b3 d4>:2 | r:1.5 <g3 c#4 e4>:1.5 | r:1.5 <e3 a3 c#4>:1.5 | r:1 <g3 b3 d4>:2 | r:1.5 <g3 b3 c#4>:1.5',
          'r:1.5 <f#3 a3 c#4 e4>:1.5 | r:1.5 <f#3 a3 d4>:1.5 | r:1.5 <f#3 b3 d4>:1.5 | r:1 <g3 b3 d4>:2 | r:1.5 <f#3 b3 d4>:1.5 | r:1.5 <g3 c#4 e4>:1.5 | r:1.5 <f#3 a3 c#4 e4>:1.5 | r:3']
    CB = ['r:1.5 <f#3 b3 d4>:1.5 | r:1.5 <g3 c#4 e4>:1.5 | r:1.5 <e3 a3 c#4>:1.5 | r:1 <f#3 a3 d4>:2 | r:1.5 <g3 b3 d4>:1.5 | r:1.5 <g3 c#4 e4>:1.5 | r:1.5 <f#3 a3 c#4>:1.5 | r:1 <g3 a3 e4>:2',
          'r:1.5 <f#3 b3 d4>:1.5 | r:1.5 <g3 c#4 e4>:1.5 | r:1.5 <f#3 b3 d4>:1.5 | r:1 <g3 b3 d4>:2 | r:1.5 <f#3 b3 d4>:1.5 | r:1.5 <g3 c#4 e4>:1.5 | r:1.5 <f#3 a3 c#4 e4>:1.5 | r:3']
    # 1: four bars in which they agree on a tempo.
    bass.play(1, 'd2:2 a1:1 | d2:2 a1:1 | d2:2 a1:1 | d2:1 e2:1 f#2:1', 0.62)
    guitar.play(1, 'r:1.5 <f#3 a3 c#4 e4>:1.5 | r:1.5 <g3 b3 d4>:1.5 | r:1.5 <f#3 a3 c#4 e4>:1.5 | r:3', 0.42, roll=0.012)
    t1 = 'f#5:2 e5:.5 f#5:.5 | d5:2 a4:1 | b5:1.5 a5:.5 b5:1 | g5:3 | e5:1.5 f#5:.5 g5:1 | a5:2 c#5:1 | b4:1 d5:1 g5:1 | f#5:1.5 e5:1.5'
    t2 = 'f#5:2 e5:.5 f#5:.5 | d5:2 a5:1 | b5:1.5 a5:.5 b5:1 | g5:2 e5:1 | f#5:1 g5:1 a5:1 | b5:1 c#6:2 | d6:3 | r:3'
    u1 = 'a5:2 g5:.5 a5:.5 | g5:2 c#5:1 | c#6:1.5 b5:.5 c#6:1 | a5:3 | b5:1 a5:1 g5:1 | e6:1 d6:1 c#6:1 | a5:2 f#5:1 | g5:1 e5:1 c#5:1'
    u2 = 'a5:2 g5:.5 a5:.5 | g5:2 c#6:1 | b5:1.5 a5:.5 b5:1 | g5:2 e5:1 | f#5:1 g5:1 a5:1 | b5:1 c#6:2 | d6:3 | r:3'
    for bar, x, y in ((5, A[0], CA[0]), (13, A[1], CA[1]), (21, B[0], CB[0]), (29, B[1], CB[1]), (37, A[0], CA[0]), (45, A[1], CA[1]), (53, B[1], CB[1])):
        bass.play(bar, x, 0.64, legato=0.93)
        left.play(bar, y, 0.40, legato=0.9, roll=0.006)
    piano.play(5, t1, 0.58, up=-12, legato=1.0)
    piano.play(13, t2, 0.60, up=-12, legato=1.0)
    vibes.play(21, u1, 0.52, up=-12, legato=1.0)
    vibes.play(29, u2, 0.54, up=-12, legato=1.0)
    guitar.play(21, 'r:2.5 <b3 d4 f#4>:.5 | r:2.5 <c#4 e4 a4>:.5 | r:2.5 <a3 c#4 e4>:.5 | r:3 | r:2.5 <b3 d4 g4>:.5 | r:2.5 <c#4 e4 g4>:.5 | r:3 | r:3', 0.34)
    # 37: the piano looks for another way through the same street, and finds the same door.
    piano.play(37, 'r:.5 a4:.5 d5:.5 f#5:.5 a5:.5 f#5:.5 | e5:.5 d5:1 b4:.5 a4:1 | r:.5 b4:.5 d5:.5 g5:.5 b5:1 | a5:.5 g5:.5 e5:.5 d5:.5 b4:1 | c#5:.5 e5:.5 g5:.5 b5:.5 a5:.5 g5:.5 | f#5:.5 e5:.5 c#5:1 a4:1 | r:.5 g4:.5 b4:.5 d5:.5 g5:.5 f#5:.5 | e5:1.5 c#5:.5 a4:1',
               0.52, legato=0.95)
    piano.play(45, 'r:.5 f#5:.5 e5:.5 f#5:.5 a5:1 | d5:1.5 e5:.5 f#5:1 | b5:.5 a5:.5 f#5:.5 d5:.5 b4:1 | r:.5 e5:.5 g5:.5 b5:.5 e6:1 | f#5:1 g5:1 a5:1 | b5:1 c#6:2 | d6:3 | r:3', 0.56, legato=0.97)
    vibes.play(37, 'r:3 | r:1 <f#4 a4>:2 | r:3 | r:1 <g4 b4>:2 | r:3 | r:1 <e4 a4>:2 | r:3 | r:1 <g4 c#5>:2', 0.34, legato=1.0)
    # 53: both.
    piano.play(53, u2, 0.56, up=-12, legato=1.0)
    vibes.play(53, u2, 0.46, legato=1.0)
    bass.play(61, 'd2:2 a1:1 | b1:2 f#1:1 | e2:2 b1:1 | a1:1 b1:1 c#2:1 | d2:2 a1:1 | d2:2 a1:1 | d2:3 | r:3', 0.60)
    left.play(61, 'r:1.5 <f#3 a3 c#4 e4>:1.5 | r:1.5 <f#3 a3 d4>:1.5 | r:1.5 <g3 b3 d4>:1.5 | r:1.5 <g3 c#4 e4>:1.5 | r:1.5 <f#3 a3 c#4 e4>:1.5 | r:1.5 <g3 b3 d4>:1.5 | <f#3 a3 c#4 e4>:3 | r:3', 0.38, roll=0.010)
    vibes.play(61, 'r:1 f#5:.5 e5:.5 c#5:1 | a4:3 | r:1 g5:.5 f#5:.5 d5:1 | b4:2 c#5:1 | d5:3 | r:3 | r:1 a5:1 d6:1 | r:3', 0.44, legato=1.0)
    beats, acc = [], []
    for bar in range(1, bars + 1):
        for q in range(3):
            beats.append(p.sec((bar - 1) * 3 + q))
            acc.append([0.15, 0.9, 0.35][q])
    p.lay(swirl(p.length, dice('sunday brushes'), beats, acc), 6.5, room=-14)
    for bar in range(3, bars - 1):
        end = bar % 8 == 4
        kit.play(bar, 'r:1 chick:1 r:.5 brush?:.5' if not end else 'brush?:.5 brush?:.5 chick:1 brush:.5 brush?:.5', 0.55)
        kit.play(bar, 'kick?:1 r:1 r:1' if bar % 2 else 'kick?:1 r:1.5 kick?:.5', 0.40)
    kit.play(bars - 1, 'ride:3', 0.45)
    return p
