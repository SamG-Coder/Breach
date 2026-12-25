"""Music as text.

    p = Piece('tram', 104, bars=76, swing=0.62)
    piano = p.part('piano', Felt(), -4, room=-16)
    piano.play(5, "a4:1 {g#4}a4:.5 c5 <f4 a4 c5>:2 | r:2 bb4!:1 g4?:1", vel=0.5)

A note is a name, an octave and after the colon its length in beats; without a colon it is as long as the one before. `r` rests,
`<...>` is a chord, `!` leans on it, `?` hardly touches it, `{..}` is a grace note, `x` a word for the drums (`kick:1`), and `|`
insists that the bar is full: whoever has counted wrongly hears about it before anybody hears it.
"""
import re

import numpy as np

import ear
from kit import SR, add, db, dice, ends, high, low, over, pan, peak, room, secs, tone, warm, within

STEP = {'c': 0, 'd': 2, 'e': 4, 'f': 5, 'g': 7, 'a': 9, 'b': 11}
NOTE = re.compile(r'^([a-g])(#|b)?(-?\d)$')


def key(name):
    m = NOTE.match(name)
    if not m:
        raise ValueError(f'What is {name}?')
    return 12 * (int(m[3]) + 1) + STEP[m[1]] + {'#': 1, 'b': -1, None: 0}[m[2]]


def read(text, meter):
    """Notes as (beat, beats, [keys or a word], accent, grace)."""
    at, long, out = 0.0, 1.0, []
    text = re.sub(r'<([^>]*)>', lambda m: '<' + '+'.join(m[1].split()) + '>', text)
    for w in text.split():
        if w == '|':
            if abs(at / meter - round(at / meter)) > 1e-6 or at == 0:
                raise ValueError(f'A bar does not add up at beat {at} (bar {at / meter + 1:.2f}) of: {text[:90]}')
            continue
        grace = None
        if w[0] == '{':
            g, w = w[1:].split('}')
            grace = key(g)
        w, _, n = w.partition(':')
        if n:
            long = eval(n, {'__builtins__': {}})
        accent = 0.16 * w.count('!') - 0.16 * w.count('?')
        w = w.strip('!?')
        if w != 'r':
            chord = w[1:-1].split('+') if w[0] == '<' else [w]
            out.append((at, long, [key(c) if NOTE.match(c) else c for c in chord], accent, grace))
        at += long
    return out, at


class Part:
    def __init__(self, piece, name, player, gain, pan, room, layer, lean, loose, tone, width):
        self.__dict__.update(locals())
        self.d = dice(f'{piece.name} {name}')
        self.events = []

    def play(self, bar, text, vel=0.6, up=0, legato=0.96, pedal=None, swell=None, roll=0.0, human=0.05):
        """Writes notes from bar `bar` on (the first is 1). `up`: half steps higher. `pedal`: notes ring until the end of
        every so many beats. `swell`: loudness from the first to the last note, as two factors."""
        notes, beats = read(text, self.piece.meter)
        start = (bar - 1) * self.piece.meter
        for at, long, keys, accent, grace in notes:
            v = vel + accent
            if swell:
                v *= swell[0] + (swell[1] - swell[0]) * at / max(1e-9, beats)
            hold = long * legato
            if pedal:
                hold = max(hold, (np.floor(at / pedal + 1e-6) + 1) * pedal - at + 0.12)
            if grace is not None:
                self.events.append((start + at, 0.2, grace + up, v * 0.62, -0.062))
            keys = sorted(keys, key=str) if all(isinstance(k, str) for k in keys) else keys
            for i, k in enumerate(keys):
                late = roll * i
                self.events.append((start + at, hold, k + up if not isinstance(k, str) else k, v * float(self.d.normal(1, human)), late))
        return self

    def render(self):
        p = self.piece
        out = np.zeros((2, p.size), np.float32)
        self.when = []
        wander = 0.0
        for beat, hold, k, v, late in sorted(self.events, key=lambda e: (e[0], str(e[2]))):
            wander = 0.7 * wander + float(self.d.normal(0, self.loose))
            t = p.sec(beat) + self.lean + late + wander
            v = float(np.clip(v, 0.04, 1.0))
            if isinstance(k, str):
                x = self.player.hit(k, v)
            else:
                x = np.atleast_2d(self.player.note(int(k), p.sec(beat + hold) - p.sec(beat), v))
            self.when.append((t, beat, k, v))
            if x.shape[0] == 1:
                x = np.stack([x[0], x[0]]) * np.sqrt(0.5)
            add(out, x, t)
        body = getattr(self.player, 'body', None)
        out = body(out) if body else out
        if self.tone:
            out = tone(out, self.tone)
        if self.width != 1:
            m, s = (out[0] + out[1]) / 2, (out[0] - out[1]) / 2 * self.width
            out = np.stack([m + s, m - s])
        if self.pan:
            out = pan(out, self.pan)
        out *= np.float32(db(self.gain))
        return out


class Piece:
    """A piece. `tempo` may be a number or [(bar, bpm), ...], between which it glides."""

    def __init__(self, name, tempo, meter=4, bars=32, swing=0.5, ring=3.0, room=None, loud=-19.0, loop=True, grid=0.5):
        self.name, self.meter, self.bars, self.swing, self.ring, self.loud, self.loop, self.grid = name, meter, bars, swing, ring, loud, loop, grid
        self.hall = room
        self.parts, self.extra = [], []
        marks = tempo if isinstance(tempo, list) else [(1, tempo), (bars + 1, tempo)]
        b = np.array([(x[0] - 1) * meter for x in marks], float)
        fine = np.linspace(0, bars * meter + 16, int((bars * meter + 16) * 24) + 1)
        bpm = np.interp(fine, b, [x[1] for x in marks])
        self._beats = fine
        self._secs = np.concatenate([[0], np.cumsum(60 / ((bpm[1:] + bpm[:-1]) / 2) * np.diff(fine))])
        self.tempo = marks[0][1]
        self.steady = not isinstance(tempo, list)
        self.length = float(self.sec(bars * meter))
        self.size = secs(self.length + ring)

    def sec(self, beat):
        if self.swing != 0.5:
            # Pairs of short notes are not even: the first is long and lazy.
            g = 2 * self.grid
            w = np.floor(beat / g + 1e-9) * g
            q = (beat - w) / g
            beat = w + g * (q * 2 * self.swing if q < 0.5 else self.swing + (q - 0.5) * 2 * (1 - self.swing))
        return float(np.interp(beat, self._beats, self._secs))

    def part(self, name, player, gain=0.0, pan=0.0, room=-16.0, layer=0, lean=0.0, loose=0.004, tone=None, width=1.0):
        q = Part(self, name, player, gain, pan, room, layer, lean, loose, tone, width)
        self.parts.append(q)
        return q

    def lay(self, x, gain=0.0, room=-20.0, layer=0):
        """Something that is not made of notes, as long as the piece."""
        self.extra.append((x, gain, room, layer))

    def mix(self, only=None):
        """The layers, each with its own room, at the loudness at which all of them together are right."""
        count = 1 + max([q.layer for q in self.parts] + [e[3] for e in self.extra])
        out = np.zeros((count, 2, self.size), np.float32)
        wet = np.zeros((count, 2, self.size), np.float32)
        self.stems = {}
        for q in self.parts:
            if only and q.name not in only:
                continue
            x = q.render().astype(np.float32, copy=False)
            q.player.__dict__.get('kept', {}).clear()
            # Only what one has to know about it is kept: a whole band does not fit into this machine.
            self.stems[q.name] = (ear.lufs(x), ear.octaves(x), ear.picture(x, 740, 90))
            out[q.layer] += x
            wet[q.layer] += x * np.float32(db(q.room))
            del x
        for x, gain, rm, layer in self.extra:
            if only:
                continue
            x = np.pad(x, ((0, 0), (0, max(0, self.size - x.shape[-1]))))[:, :self.size] * db(gain)
            self.stems[f'bed {len(self.stems)}'] = (ear.lufs(x), ear.octaves(x), ear.picture(x, 740, 90))
            out[layer] += x
            wet[layer] += x * db(rm)
        for k in range(count):
            if self.hall is not None and np.abs(wet[k]).max() > 0:
                out[k] += within(high(wet[k], 110, 1), self.hall, 0, -200)[:, :self.size]
        whole = out.sum(0)
        body = whole[:, :secs(self.length)] if self.length > 1 else whole
        g = db(self.loud - ear.lufs(body))
        out *= np.float32(g)
        whole = whole * np.float32(g)
        # Only what would stick out is pressed down, for all layers alike and a moment in advance.
        over_ = np.maximum(1.0, np.abs(whole).max(0) / 0.80)
        if over_.max() > 1:
            from scipy.ndimage import maximum_filter1d, uniform_filter1d

            hold = uniform_filter1d(maximum_filter1d(over_, secs(0.006)), secs(0.006))
            smooth = np.maximum(hold, low(uniform_filter1d(maximum_filter1d(over_, secs(0.05)), secs(0.05)), 20, 1))
            out /= np.maximum(1.0, smooth).astype(np.float32)
        self.pressed = float(20 * np.log10(over_.max()))
        fade = np.ones(self.size)
        k = secs(min(1.5, self.ring * 0.5))
        fade[-k:] = np.cos(0.5 * np.pi * np.arange(k) / k) ** 2
        return out * fade.astype(np.float32)


def report(p, layers):
    """Loudness, colour and time of a piece, and whether what was written is what sounds."""
    whole = layers.sum(0)
    print(f'{p.name}: {p.length:.2f} s, {p.bars} bars at {p.tempo:g}, {ear.lufs(whole[:, :secs(p.length)]):.1f} LUFS, top {ear.crest(whole):.1f} dB, pressed {p.pressed:.1f}, octaves',
          *[f'{o:.0f}' for o in ear.octaves(whole)])
    for name, (loud, oct_, _) in p.stems.items():
        notes = sum(len(q.events) for q in p.parts if q.name == name)
        print(f'   {name:10s} {loud:6.1f}  {notes} notes, octaves', *[f'{o:.0f}' for o in oct_])


def roll(p, path, w=1500, bars=None):
    """The piano roll, to read what one has written."""
    from PIL import Image, ImageDraw

    ev = [(q, e) for q in p.parts for e in q.events if not isinstance(e[2], str)]
    lo, hi = min(e[2] for _, e in ev) - 2, max(e[2] for _, e in ev) + 2
    rows = int(np.ceil(p.bars / (bars or p.bars)))
    n = (bars or p.bars) * p.meter
    h = (hi - lo) * 5
    img = Image.new('RGB', (w, rows * (h + 14)), (250, 246, 238))
    g = ImageDraw.Draw(img)
    colours = [(20, 21, 31), (255, 75, 46), (40, 120, 200), (230, 150, 30), (60, 150, 90), (150, 80, 180), (120, 120, 120), (0, 160, 160)]
    for r in range(rows):
        y0 = r * (h + 14)
        for m in range(lo, hi):
            if m % 12 in (1, 3, 6, 8, 10):
                y = y0 + (hi - m) * 5
                g.rectangle([0, y, w, y + 4], fill=(240, 233, 220))
            if m % 12 == 0:
                g.text((2, y0 + (hi - m) * 5 - 4), f'C{m // 12 - 1}', fill=(150, 140, 130))
        for b in range(0, n + 1, p.meter):
            g.line([(b / n * w, y0), (b / n * w, y0 + h)], fill=(205, 195, 180))
            g.text((b / n * w + 2, y0 + h), str(r * (bars or p.bars) + b // p.meter + 1), fill=(150, 140, 130))
    for i, q in enumerate(p.parts):
        for beat, hold, k, v, late in q.events:
            if isinstance(k, str):
                continue
            r, x = divmod(beat, n)
            y = int(r) * (h + 14) + (hi - k) * 5
            c = colours[i % len(colours)]
            g.rectangle([x / n * w, y, max(x / n * w + 2, min(w, (x + min(hold, n)) / n * w - 1)), y + 4], fill=tuple(int(250 - (250 - u) * min(1, 0.35 + v)) for u in c))
    img.save(path)
