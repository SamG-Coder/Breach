// The score. Every mood has a piece, a piece has layers, and one makes way for another on a bar line.
// web/audio/index.json knows of each how long it is, how long a bar is, and where it goes on after its end.

/**
 * What is played for a mood. `wait`: so many seconds of nothing come first; `least` and `most`: between which layers the heat
 * of the moment may choose; `box`: played by the music box that lives in this file; `quick`: a fight does not wait for a bar.
 */
const MOODS = {
  title: { play: 'title' },
  clip: { play: 'raid1', least: 2, quick: true },
  tram: { play: 'tram' },
  office: { play: 'office' },
  meeting: { play: 'meeting', least: 1 },
  outage: { play: 'flat', gain: 0.5, wait: 9 },
  flat: { play: 'flat' },
  ante: { play: 'ante' },
  landfall: { play: 'wild' },
  battle: { play: 'battle', quick: true },
  toll: { play: 'boss', wait: 2.5 },
  dogear: { play: 'boss', wait: 2.5 },
  registrar: { play: 'boss', wait: 2.5 },
  // Monday: the tune is there, but it is hidden in what runs along underneath.
  hal: { play: 'raid1', most: 1, wait: 2.5 },
  town: { play: 'village' },
  wood: { play: 'wood' },
  cut: { play: 'duel', most: 0, gain: 0.8 },
  duel: { play: 'duel', least: 1, wait: 2.5 },
  dawnfight: { play: 'duel', most: 1, gain: 0.85 },
  supper: { play: 'supper' },
  // Wednesday night. Nothing for a long time, and then somebody winds up a box.
  empty: { box: { from: 84, to: 84, over: 1, rest: 16 }, wait: 22, gain: 0.8 },
  roof: { play: 'tram' },
  archive: { play: 'crypt' },
  rush: { play: 'rush', quick: true },
  raid1: { play: 'raid1', wait: 2.5 },
  raid2: { play: 'raid2' },
  // The spring runs down, and then the last seventy seconds have no music at all.
  raid3: { box: { from: 82, to: 30, over: 105, stops: true }, gain: 1 },
  dawn: { play: 'dawn' },
  // The only time the tune of the night is heard by day.
  sunday: { play: 'sunday' },
  credits: { play: 'sunday' },
};
/** Some pieces should carry a scene, others only lie under it. The seconds in which one leaves are in `FADE`. */
const GAIN = { battle: 1.05, boss: 1.1, crypt: 0.9, wild: 0.95 };
const FADE = { battle: 0.35, boss: 0.35, raid1: 0.3, duel: 0.3, raid2: 1.2, dawn: 0.6 };
/** How many unpacked pieces are kept. A minute takes about 20 MB. */
const KEPT = 2;
/** How loud a tongue of the box is beside the pieces that are packed. */
const LOUD = 0.5;
/** How far ahead things are handed to the loudspeakers, in seconds. A frame may well take that long. */
const AHEAD = 0.6;

const half = (up) => Float32Array.from({ length: 33 }, (_, i) => Math.sin(((up ? i : 32 - i) / 32) * (Math.PI / 2)));
const [UP, DOWN] = [half(true), half(false)];
const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));

/** Plays a bed of noise for ever: its end runs into its beginning for `lap` seconds. */
export class Ring {
  constructor(ctx, out, buffer, lap, from = 0) {
    Object.assign(this, { ctx, out, buffer, live: new Set(), speed: 1 });
    this.lap = Math.min(lap, buffer.duration / 3);
    this.next = ctx.currentTime + 0.03;
    this.turn(from, 0.05);
  }
  turn(from, rise) {
    const { ctx, buffer, lap } = this;
    const at = Math.max(ctx.currentTime, this.next);
    const long = buffer.duration - from;
    const src = ctx.createBufferSource();
    src.buffer = buffer;
    src.playbackRate.value = this.speed;
    const g = ctx.createGain();
    g.gain.setValueCurveAtTime(UP, at, rise);
    g.gain.setValueCurveAtTime(DOWN, at + long - lap, lap);
    src.connect(g).connect(this.out);
    src.start(at, from);
    src.stop(at + long + 0.05);
    this.live.add(src);
    src.onended = () => {
      this.live.delete(src);
      g.disconnect();
    };
    this.next = at + long - lap;
  }
  /** Slower time is lower time. */
  pace(k) {
    if (k === this.speed) return;
    this.speed = k;
    for (const s of this.live) s.playbackRate.setTargetAtTime(k, this.ctx.currentTime, 0.12);
  }
  tick() {
    if (this.ctx.currentTime > this.next - 1.5) this.turn(0, this.lap);
  }
  stop() {
    for (const s of this.live) s.stop();
  }
}

/** A piece that is being played: all its layers, in step. What rings on after the last bar rings on under the first. */
class Score {
  /** `at`: when it begins to be heard, `from`: how far into the piece it is then. */
  constructor(ctx, out, buffers, info, at, from) {
    Object.assign(this, { ctx, info, buffers, live: new Set() });
    this.gains = buffers.map((_, i) => {
      const g = ctx.createGain();
      g.gain.value = i ? 0 : 1;
      g.connect(out);
      return g;
    });
    // Some browsers cut off what packing has put in front, others do not.
    this.lead = info.n && buffers[0].length > info.n + 900 ? 1105 / 44100 : 0;
    this.turn(at, from);
  }
  turn(at, from) {
    const { ctx, info } = this;
    const lap = info.lap ?? 0;
    this.buffers.forEach((buffer, i) => {
      const src = ctx.createBufferSource();
      src.buffer = buffer;
      const g = ctx.createGain();
      if (from > 0 || lap) {
        g.gain.setValueAtTime(0, at);
        g.gain.linearRampToValueAtTime(1, at + (lap || 0.012));
      }
      if (lap) {
        g.gain.setValueAtTime(1, at + info.long - from);
        g.gain.linearRampToValueAtTime(0, at + info.long - from + lap);
      }
      src.connect(g).connect(this.gains[i]);
      src.start(at, this.lead + from);
      this.live.add(src);
      src.onended = () => {
        this.live.delete(src);
        g.disconnect();
      };
    });
    this.began = at - from;
    this.next = at + info.long - from;
  }
  /** How far into the piece it is, in seconds. */
  get place() {
    const t = this.ctx.currentTime - this.began;
    // Just after the end the old turn still counts; `began` has already moved on.
    return t < 0 ? t + this.info.long - (this.info.again ?? 0) : t;
  }
  /** The next bar line that is at least a moment away and at most `most` seconds; if there is none, the next beat, or now. */
  line(most) {
    const now = this.ctx.currentTime + 0.06;
    const { bar, beat } = this.info;
    for (const step of [bar, beat]) {
      if (!step) continue;
      const at = this.began + Math.ceil((now - this.began) / step) * step;
      if (at - now <= most) return at;
    }
    return now;
  }
  /** How much is played of every layer: 0 is the first alone, 1 two of them. */
  heat(x, slow) {
    this.gains.forEach((g, i) => i && g.gain.setTargetAtTime(clamp(x - i + 1), this.ctx.currentTime, slow));
  }
  tick() {
    if (this.ctx.currentTime > this.next - 1.5) this.turn(this.next, this.info.again ?? 0);
  }
  stop(at) {
    for (const s of this.live) s.stop(at);
  }
}

/**
 * The music box. It is not a recording but the thing itself: a comb of steel tongues, a cylinder with pins, and a spring that can
 * run down. The tongue for the highest D is broken; where it would sound one hears the pin.
 */
class Box {
  constructor(ctx, out, tines, score, how) {
    Object.assign(this, { ctx, tines, score, how, out, live: new Set() });
    this.i = 0;
    this.at = ctx.currentTime + 0.12;
    this.beat = 0;
    this.from = this.at;
    this.over = false;
  }
  /** Beats a minute at this moment. */
  tempo(t) {
    const { from, to, over } = this.how;
    const k = clamp((t - this.from) / over);
    return from + (to - from) * k ** 0.8;
  }
  tick() {
    const { ctx, score } = this;
    while (!this.over && this.at < ctx.currentTime + AHEAD) {
      const n = score.notes[this.i];
      if (!n) {
        // Round again, after a while.
        this.i = 0;
        this.at += ((score.beats + (this.how.rest ?? 0) - this.beat) * 60) / this.tempo(this.at);
        this.beat = 0;
        continue;
      }
      const [beat, key, vel] = n;
      this.at += ((beat - this.beat) * 60) / this.tempo(this.at);
      this.beat = beat;
      if (this.at > ctx.currentTime + AHEAD) {
        break;
      }
      this.pluck(key, vel, this.at);
      this.i++;
      // A spring that is almost out stops in the middle of a step.
      if (this.how.stops && beat >= score.halt && this.tempo(this.at) < this.how.to * 1.15) this.over = true;
    }
  }
  pluck(key, vel, at) {
    if (!(this.comb?.size > 12)) this.comb = this.tines();
    // Every second tongue is kept; its neighbour is the same one, a little shorter.
    const near = key ? [0, -1, 1].map((d) => [this.comb.get(key + d), -d]).find(([b]) => b) : [this.comb.get(0), 0];
    if (!near?.[0]) return;
    const { ctx } = this;
    const src = ctx.createBufferSource();
    src.buffer = near[0].buffer;
    src.playbackRate.value = 2 ** (near[1] / 12);
    const g = ctx.createGain();
    g.gain.value = vel * LOUD * (0.94 + 0.12 * Math.random());
    const p = ctx.createStereoPanner();
    p.pan.value = key ? clamp((key - 80) / 50, -0.4, 0.4) : 0.25;
    src.connect(g).connect(p).connect(this.out);
    src.start(Math.max(ctx.currentTime, at), near[0].skip);
    this.live.add(src);
    src.onended = () => {
      this.live.delete(src);
      p.disconnect();
    };
  }
  /** The climb once more, slower with every step, and then nothing. */
  finish() {
    if (this.over) return 0;
    this.over = true;
    let t = Math.max(this.ctx.currentTime + 0.25, this.at);
    let gap = 60 / this.tempo(t);
    for (const [i, key] of this.score.climb.entries()) {
      this.pluck(key, 0.62 - 0.05 * i, t);
      t += gap;
      gap *= 1.22;
    }
    this.pluck(0, 0.6, t);
    return t - this.ctx.currentTime;
  }
  line() {
    return this.ctx.currentTime + 0.06;
  }
  get place() {
    return 0;
  }
  heat() {}
  stop(at) {
    this.over = true;
    for (const s of this.live) s.stop(at);
  }
}

export class Music {
  /** `load` brings a file by its name, ready to be played; `wet` is the way into the room for what is cut off. */
  constructor(ctx, out, wet, load, index, tines) {
    Object.assign(this, { ctx, out, wet, load, index, tines, now: null, want: null, old: [], level: 0, silent: -9 });
    this.ready = new Map();
    /** Where each piece was left. After a fight the village goes on where it stopped. */
    this.left = new Map();
  }

  /** The word of the moment. `none` is silence. */
  mood(name) {
    // Before the list of all pieces is there, nobody can want one.
    if (this.want === name || !this.index) return;
    this.want = name;
    const m = MOODS[name];
    if (!m) return this.silence();
    if (m.play && !this.index.music[m.play]) return this.silence();
    if (m.play && this.now?.piece === m.play) {
      // The same piece in another light.
      this.now.mood = m;
      this.now.g.gain.setTargetAtTime((GAIN[m.play] ?? 1) * (m.gain ?? 1), this.ctx.currentTime, 0.6);
      return this.warm(this.level);
    }
    // Before somebody great there is nothing at all, and that begins at once.
    if (m.wait) this.leave(this.ctx.currentTime + 0.02, 0.25);
    this.due = Math.max(this.ctx.currentTime, this.silent + (m.wait ?? 0));
    this.pieces(m.play ?? null).then(
      (b) => {
        this.coming = b && this.want === name ? { name, m, b } : null;
        this.tick();
      },
      (e) => console.warn('No music:', e.message)
    );
  }
  /** Unpacks a piece before it is needed. */
  soon(mood) {
    const m = MOODS[mood];
    if (m?.play && this.index?.music[m.play]) this.pieces(m.play).catch(() => {});
  }
  pieces(name) {
    if (!name) return Promise.resolve([]);
    let p = this.ready.get(name);
    if (!p) {
      const { layers } = this.index.music[name];
      p = Promise.all(layers > 1 ? Array.from({ length: layers }, (_, i) => this.load(`${name}.${i}`)) : [this.load(name)]);
      p.catch(() => this.ready.delete(name));
    }
    // The latest stand last, and the first go.
    this.ready.delete(name);
    this.ready.set(name, p);
    for (const n of this.ready.keys()) {
      if (this.ready.size <= KEPT) break;
      if (n !== this.now?.piece && n !== name) this.ready.delete(n);
    }
    return p;
  }
  begin({ name, m, b }) {
    const { ctx } = this;
    const was = this.now;
    const fade = FADE[m.play] ?? (was ? 1.6 : 0.5);
    // On the next bar line, or on the next beat if somebody has drawn a sword.
    const at = was ? was.score.line(m.quick ? 0.7 : 2.6) : ctx.currentTime + 0.05;
    this.leave(at, fade);
    const g = ctx.createGain();
    g.gain.value = (GAIN[m.play] ?? 1) * (m.gain ?? 1);
    g.connect(this.out);
    const send = ctx.createGain();
    send.gain.value = m.box ? 0.5 : 0;
    g.connect(send).connect(this.wet);
    let score;
    if (m.box) score = new Box(ctx, g, this.tines, this.index.box, m.box);
    else {
      const info = this.index.music[m.play];
      const left = this.left.get(m.play);
      // Fights and great moments begin at their beginning. The others go on where they were, but on a bar.
      const again = left && !m.quick && !m.wait && !FADE[m.play] && ctx.currentTime - left.t < 240 && left.at < info.long - 12;
      const from = again ? (info.bar ? Math.floor(left.at / info.bar) * info.bar : left.at) : 0;
      if (from) {
        g.gain.setValueAtTime(0, at);
        g.gain.linearRampToValueAtTime((GAIN[m.play] ?? 1) * (m.gain ?? 1), at + 0.5);
      }
      score = new Score(ctx, g, b, info, at, from);
    }
    this.now = { name, piece: m.play ?? name, mood: m, g, send, score };
    this.warm(this.level, 0.02);
  }
  /** What plays now makes room at the moment `at`. The room keeps its last bar for a while. */
  leave(at, fade) {
    const d = this.now;
    if (!d) return;
    const { ctx } = this;
    this.left.set(d.piece, { at: d.score.place, t: ctx.currentTime });
    const v = d.g.gain.value;
    if (fade < 1 && !d.mood.box) {
      d.send.gain.setValueAtTime(0, Math.max(ctx.currentTime, at - 0.35));
      d.send.gain.linearRampToValueAtTime(0.9, at);
    }
    d.g.gain.cancelScheduledValues(ctx.currentTime);
    d.g.gain.setValueAtTime(v, Math.max(ctx.currentTime, at));
    d.g.gain.setTargetAtTime(0, Math.max(ctx.currentTime, at), fade / 3);
    d.end = at + fade * 2;
    d.score.stop(d.end);
    this.old.push(d);
    this.now = null;
    this.silent = at;
  }
  silence() {
    this.coming = null;
    const s = this.now?.score;
    if (this.now?.mood.box?.stops && !s.over) {
      // It is not switched off. It runs out.
      const d = this.now;
      d.end = this.ctx.currentTime + s.finish() + 5;
      this.old.push(d);
      this.now = null;
      this.silent = this.ctx.currentTime;
      return;
    }
    this.leave(this.ctx.currentTime + 0.02, 1.2);
  }
  /** Nothing, now, for as long as it is asked for: `hush(true)`, and `hush(false)` when it is over. */
  hush(on) {
    if (on === this.hushed) return;
    this.hushed = on;
    if (on) this.leave(this.ctx.currentTime + 0.02, 0.25);
    else if (!this.now) {
      // Whatever should play has waited long enough.
      const w = this.want;
      this.want = null;
      this.silent = -9;
      if (w) this.mood(w);
    }
  }
  /** How hot it is: 0 calm, 1 engaged, 2 critical. It gets hot at once and cools down slowly. */
  warm(x, slow) {
    const up = x > this.level;
    this.level = x;
    const n = this.now;
    n?.score.heat(clamp(x, n.mood.least ?? 0, n.mood.most ?? 9), slow ?? (up ? 0.35 : 2.2));
  }
  /** The meeting tells how far it is, and the music follows. */
  keep(piece, t) {
    const s = this.now;
    if (s?.piece !== piece || !(s.score instanceof Score)) return;
    const off = s.score.place - t;
    if (Math.abs(off) < 0.045 || t > s.score.info.long - 0.5 || t < 0) return;
    for (const x of s.score.live) x.stop(this.ctx.currentTime + 0.03);
    s.score.turn(this.ctx.currentTime + 0.03, t + 0.03);
  }
  tick() {
    const t = this.ctx.currentTime;
    if (this.coming && t >= this.due - 0.05 && !this.hushed) {
      const c = this.coming;
      this.coming = null;
      if (this.want === c.name) this.begin(c);
    }
    this.old = this.old.filter((d) => {
      if (t < d.end) return true;
      d.score.stop();
      d.g.disconnect();
      return false;
    });
    this.now?.score.tick();
  }
}
