// The mixing desk: effects, surroundings, music and voices. What it plays lies in web/audio and is made by tools/sound;
// docs/SOUND.md has a list of all names. A name nobody has made yet is silent.
import { Music, Ring } from './music.js';
import { read } from './store.js';
import { Voice } from './voice.js';

/** Surroundings that the core names in `h.hum`, in the order in which it used to count them. */
const HUM = ['wind', 'birds', 'crickets', 'water', 'fire', 'hall', 'leaves', 'rain', 'office', 'tram', 'city', 'sea', 'queue', 'crowd'];
/** By day some things sound different on the page: stationery instead of glass. */
const DAY = { point: 'point_day', pick: 'pick_day' };
/** Other words for the same sound. */
const SAME = { rubbed: 'eraser', nod_good: 'nod', nod_late: 'nod', dot: 'nod_dot', parry_clean: 'parry', breach_sky: 'stamp_sky', map: 'page', buzz: 'phone_buzz', bell: 'bell_toll' };
/** Tuned sounds are never varied: a bell has one note. */
const TUNED = /^(parry|dodge_|nod|letter|home|bell|tram_|alarm|lamp_|crease\d|coin|clock|message|lift|beat|tick|heart|held|tine|vow|relieved|hal_hum|tallow|level|settled)/;
/** Great moments ask everything else to step back: how far, and for how many seconds. */
const HUSH = {
  stamp_sky: [0.06, 1.5], breach: [0.3, 1.2], call_open: [0.12, 1.6], entry: [0.2, 0.7], bell_toll: [0.45, 1.8], bell_close: [0.45, 1.6], relieved: [0.12, 5], home: [0.05, 3.5],
  served: [0.2, 2.4], lamps_out: [0.15, 3.2], marches_fold: [0.1, 6.2], tram_wake: [0.05, 1.6], dive: [0.15, 3.6], door_split: [0.3, 1], dogear_undone: [0.4, 2.5], unfold_great: [0.15, 6],
  unmade: [0.05, 7.6], boss: [0.35, 1.2], boss_down: [0.35, 2.4], death: [0.2, 3], thunder: [0.55, 1.2], sever: [0.35, 1.2], sever_hit: [0.3, 1.2], crowd_hush: [0.5, 1.5], overtime_on: [0.4, 0.8],
};
/** The answers, and what the third stroke is played on. A better grade in a row climbs the ladder; anything else begins again. */
const LETTER = /^(parry|dodge)_letter$|^nod_dot$/;
const ANSWER = /^(parry|dodge_|nod)/;
/** Whoever is hit, or answers, may breathe again. */
const BREATHE = /^(parry|dodge_|hurt|block|impact|pole_hit|door_block|stamp_sky|coin_stone|death|breach)/;
const VOICES = 44;
/** These are unpacked before all others. */
const EARLY = ['pick', 'pick_day', 'point', 'point_day', 'next', 'deny', 'paper', 'tram_wake', 'tram_bell', 'swing', 'parry', 'parry_time', 'parry_letter', 'dodge', 'hurt', 'pole_swing', 'pole_hit', 'hal_step'];

/**
 * Rooms: how long they answer (seconds), how dark, how loud, how soon the cloud of echoes is there, and the first echoes by
 * themselves (milliseconds).
 */
const ROOMS = {
  tram: [0.32, 5200, 0.34, 0.006, [4, 7, 11, 13, 19, 24]],
  office: [0.6, 4300, 0.24, 0.014, [9, 13, 21, 26, 38]],
  small: [0.45, 4600, 0.22, 0.009, [6, 9, 14, 17, 25]],
  stairs: [2.8, 5400, 0.5, 0.03, [9, 16, 28, 41, 57, 73]],
  hall: [4.2, 2500, 0.55, 0.06, [31, 47, 68, 95, 128]],
  land: [1.7, 3300, 0.26, 0.05, [58, 104, 171]],
};
/** Which room belongs to a mood. Everything else is open land. */
const WHERE = { tram: 'tram', office: 'office', meeting: 'office', outage: 'office', rush: 'office', flat: 'small', supper: 'small', ante: 'hall', archive: 'hall', registrar: 'hall' };

export class Sound {
  constructor(settings) {
    this.settings = settings;
    this.sounds = new Map();
    this.loops = new Map();
    /** Files that have arrived, still packed. */
    this.scores = new Map();
    this.voice = new Voice(this);
    this.read = read;
    this.last = new Map();
    this.takes = {};
    /** What of the world is sounding just now: for when time slows down. */
    this.live = new Set();
    this.ctx = null;
    this.quiet = false;
    this.beat = 0;
    /** How many answers to the letter there have been in a row. */
    this.row = 0;
    this.speed = 1;
  }

  /** Fetches the effects and unpacks them, the most urgent first. Everything longer comes when it is needed. */
  async prepare() {
    try {
      const [text, all] = await Promise.all([read('index.json'), read('fx.bin')]);
      this.index = JSON.parse(new TextDecoder().decode(text));
      if (this.music) this.music.index = this.index;
      for (const n of this.index.loop) this.loops.set(n, {});
      const { fx } = this.index;
      const names = Object.keys(fx).filter((n) => !EARLY.includes(n));
      const todo = [...EARLY.filter((n) => fx[n]), ...names].flatMap((n) => fx[n].map((at) => [n, at]));
      const crew = Array.from({ length: 4 }, async () => {
        for (let x; (x = todo.shift()); ) {
          const [name, [at, n]] = x;
          const buffer = await this.decode(all.slice(at, at + n));
          if (!this.sounds.has(name)) this.sounds.set(name, []);
          this.sounds.get(name).push({ buffer, skip: silence(buffer) });
        }
      });
      await Promise.all(crew);
      // A fight does not wait for its music.
      this.score('battle').catch(() => {});
    } catch (e) {
      console.warn('The sounds did not arrive:', e.message);
    }
  }
  /** Unpacks a recording. Where there is nothing that can do so before the browser allows sound, it waits until then. */
  async decode(bytes) {
    this.desk ??= typeof OfflineAudioContext === 'undefined' ? new Promise((ok) => (this.ctx ? ok(this.ctx) : (this.opened = ok))) : new OfflineAudioContext(2, 1, 44100);
    const desk = await this.desk;
    const b = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
    return new Promise((ok, no) => desk.decodeAudioData(b, ok, (e) => no(e ?? new Error('not readable')))?.catch?.(() => {}));
  }
  score(name) {
    if (!this.scores.has(name)) {
      const p = read(`music-${name}.mp3`);
      p.catch(() => this.scores.delete(name));
      this.scores.set(name, p);
    }
    return this.scores.get(name);
  }

  /** Browsers allow sound only after a key or a click. */
  wake() {
    if (this.ctx) {
      // 'interrupted' is what Safari says after a phone call.
      if (!['running', 'closed'].includes(this.ctx.state) && !this.quiet) this.ctx.resume().catch(() => {});
      return;
    }
    this.open(new AudioContext({ latencyHint: 'interactive' }));
  }
  open(ctx) {
    this.ctx = ctx;
    this.opened?.(ctx);
    const gain = (v, to) => {
      const g = ctx.createGain();
      g.gain.value = v;
      if (to) g.connect(to);
      return g;
    };
    const filter = (to, type = 'lowpass', f = 20000) => {
      const b = ctx.createBiquadFilter();
      b.type = type;
      b.frequency.value = f;
      b.Q.value = 0.4;
      b.connect(to);
      return b;
    };
    const limit = ctx.createDynamicsCompressor();
    limit.threshold.value = -9;
    limit.knee.value = 9;
    limit.ratio.value = 9;
    limit.attack.value = 0.003;
    limit.release.value = 0.16;
    limit.connect(ctx.destination);
    this.master = gain(1, limit);
    // The held breath takes hold here: everything that belongs to the world runs through it.
    this.held = gain(1, this.master);
    this.veil = filter(this.held);
    /** While the Unmaker rubs, the world has no bottom. */
    this.thin = filter(this.veil, 'highpass', 10);
    this.effects = gain(1, this.thin);
    this.duck = gain(1, this.effects);
    this.around = gain(1, this.duck);
    this.world = gain(1, this.duck);
    /** What belongs to a great moment itself, and to the page. */
    this.front = gain(1, this.effects);
    this.clear = gain(1, this.master);
    this.mist = filter(this.held);
    this.tune = gain(1, this.mist);
    this.under = gain(1, this.tune);
    this.step = gain(1, this.under);
    // Two places for rooms. Whoever walks from one into the other hears both for a moment.
    this.wet = gain(0.3);
    this.rooms = [0, 1].map(() => {
      const into = ctx.createConvolver();
      into.normalize = false;
      const out = gain(0, this.held);
      into.connect(out);
      this.wet.connect(into);
      return { into, out, name: null };
    });
    this.effects.connect(this.wet);
    this.speech = gain(1, this.held);
    this.wetSpeech = gain(1);
    for (const r of this.rooms) this.wetSpeech.connect(r.into);
    this.wetTune = gain(0.8);
    for (const r of this.rooms) this.wetTune.connect(r.into);
    this.music = new Music(ctx, this.step, this.wetTune, async (name) => this.decode(await this.score(name)), this.index, () => this.tines());
    this.room('land');
    this.volumes();
  }
  volumes() {
    if (!this.ctx) return;
    const { master, music, effects, voices } = this.settings;
    const t = this.ctx.currentTime;
    this.master.gain.setTargetAtTime(master ** 2 * 2, t, 0.03);
    this.tune.gain.setTargetAtTime(music ** 2 * 1.15, t, 0.03);
    this.wetTune.gain.setTargetAtTime(music ** 2 * 0.9, t, 0.03);
    this.effects.gain.setTargetAtTime(effects ** 2 * 1.6, t, 0.03);
    this.clear.gain.setTargetAtTime(effects ** 2 * 1.6, t, 0.03);
    this.speech.gain.setTargetAtTime(voices ** 2 * 1.5, t, 0.03);
    this.wetSpeech.gain.setTargetAtTime(voices ** 2 * 1.5, t, 0.03);
  }

  // ------------------------------------------------------------ Effects

  /** One sound. `over` keeps it out of the world, for windows and buttons. */
  play(name, gain = 1, pan = 0, rate = 1, over = true) {
    if (over && this.day) name = DAY[name] ?? name;
    return this.at(name, this.ctx?.currentTime ?? 0, { gain, pan, rate, over });
  }
  /** The same at a moment on the clock of the loudspeakers. */
  at(name, when, { gain = 1, pan = 0, rate = 1, over = true } = {}) {
    const { ctx } = this;
    if (!this.sounds.has(name)) name = SAME[name] ?? name;
    const all = this.sounds.get(name);
    if (!ctx || !all || gain < 0.004) return null;
    const now = ctx.currentTime;
    // Two of the same at once would only be louder.
    if (when <= now + 0.001 && now - (this.last.get(name) ?? -1) < 0.028) return null;
    if (this.live.size > VOICES) return null;
    this.last.set(name, when);
    if (ANSWER.test(name)) this.answered(name, when, gain, pan);
    if (BREATHE.test(name)) this.breathe();
    if (name === 'held_breath') return this.hold(gain);
    const src = ctx.createBufferSource();
    const { buffer, skip } = this.other(name, all);
    src.buffer = buffer;
    // Nothing sounds the same twice, but what has a note keeps it.
    const own = over || TUNED.test(name) ? rate : rate * (0.96 + 0.08 * Math.random());
    const hush = HUSH[name];
    const slow = over || hush ? 1 : this.speed;
    src.playbackRate.value = own * slow;
    const g = ctx.createGain();
    g.gain.value = gain;
    const p = ctx.createStereoPanner();
    p.pan.value = Math.max(-1, Math.min(1, pan));
    src.connect(g).connect(p).connect(over ? (hush ? this.front : this.clear) : hush ? this.front : this.world);
    const me = { src, own, bound: !over && !hush };
    this.live.add(me);
    src.onended = () => {
      this.live.delete(me);
      p.disconnect();
    };
    src.start(Math.max(now, when), skip);
    if (hush && gain > 0.3) this.back(hush[0], hush[1], when);
    return src;
  }
  /** One of the takes, but not the one from the last time. */
  other(name, all) {
    let k = Math.floor(Math.random() * all.length);
    if (all.length > 1 && this.takes[name] === k) k = (k + 1) % all.length;
    this.takes[name] = k;
    return all[k];
  }
  /** A sound of the world: { n, g, p, r }. */
  event(e) {
    this.play(e.n, e.g, e.p, e.r, false);
  }
  /** Everything but the front steps back to `low` for `secs` seconds. */
  back(low, secs, when) {
    const t = Math.max(this.ctx.currentTime, when);
    for (const [bus, k] of [[this.duck, Math.sqrt(low)], [this.step, low]]) {
      const { gain } = bus;
      gain.cancelScheduledValues(t);
      gain.setTargetAtTime(k, t, 0.045);
      gain.setTargetAtTime(1, t + secs, 0.55);
    }
  }
  /** An answer to the letter gets a small bright note, and the next one in a row the step above it. Five steps; there is no sixth. */
  answered(name, when, gain, pan) {
    const t = this.ctx.currentTime;
    if (!LETTER.test(name) || t - (this.rowAt ?? -99) > 25) this.row = 0;
    if (!LETTER.test(name)) return;
    this.rowAt = t;
    this.row = Math.min(5, this.row + 1);
    this.at(`letter${this.row}`, when + 0.11, { gain: gain * 0.9, pan: pan * 0.5 });
    // Only the letter slows time, and one hears it.
    if (name !== 'nod_dot') this.dip();
  }
  /** Time stumbles for half a second. */
  dip() {
    if (this.speed < 0.9) return;
    this.pace(0.42);
    this.dipped = this.ctx.currentTime + 0.42;
  }
  /** How fast the time of the world runs, for the ear: what is slow is low. */
  pace(k) {
    if (k === this.speed || !this.ctx) return;
    this.speed = k;
    const t = this.ctx.currentTime;
    for (const l of this.live) if (l.bound) l.src.playbackRate.setTargetAtTime(l.own * k, t, k < 1 ? 0.05 : 0.09);
    for (const l of this.loops.values()) l.ring?.pace(k < 1 ? 0.35 + 0.65 * k : 1);
  }

  // ------------------------------------------------------------ The held breath

  /** Everything falls by 18 dB within a tenth of a second, for 1.2 s. Only the edge of a weapon and a heart stay. */
  hold(gain = 1) {
    const { ctx } = this;
    if (!ctx || this.holding) return null;
    const all = this.sounds.get('held_breath');
    const t = ctx.currentTime;
    const g = this.held.gain;
    g.cancelScheduledValues(t);
    g.setValueAtTime(g.value, t);
    g.linearRampToValueAtTime(0.126, t + 0.1);
    const src = ctx.createBufferSource();
    src.buffer = all?.[0].buffer ?? ctx.createBuffer(1, Math.round(1.2 * ctx.sampleRate), ctx.sampleRate);
    const out = ctx.createGain();
    out.gain.value = gain;
    src.connect(out).connect(this.clear);
    src.start(t, all?.[0].skip ?? 0);
    this.holding = { src, out };
    src.onended = () => this.breathe();
    return src;
  }
  /** It is over, one way or the other. What comes now comes with all its weight. */
  breathe() {
    const h = this.holding;
    if (!h) return;
    this.holding = null;
    const t = this.ctx.currentTime;
    h.out.gain.setTargetAtTime(0, t, 0.02);
    h.src.stop(t + 0.15);
    const g = this.held.gain;
    g.cancelScheduledValues(t);
    g.setTargetAtTime(1, t, 0.008);
  }

  // ------------------------------------------------------------ Where one is

  /** Into another room. Its answer to a clap is worked out the first time somebody enters. */
  room(name) {
    if (!this.ctx || this.inside === name || !ROOMS[name]) return;
    this.inside = name;
    const { ctx } = this;
    const t = ctx.currentTime;
    this.echoes ??= {};
    const buffer = (this.echoes[name] ??= echo(ctx, ROOMS[name]));
    const [a, b] = this.rooms;
    const to = a.name === name || (a.name && this.here === b) || !a.name ? a : b;
    const from = to === a ? b : a;
    if (to.name !== name) {
      to.into.buffer = buffer;
      to.name = name;
    }
    this.here = to;
    from.out.gain.setTargetAtTime(0, t, 0.35);
    to.out.gain.setTargetAtTime(ROOMS[name][2] * 3.3, t, 0.25);
  }
  /** One of the beds, as loud as `gain`. */
  hum(name, gain) {
    const l = this.loops.get(name);
    if (!l || !this.ctx) return;
    if (!l.g) {
      if (gain < 0.01) return;
      l.g = this.ctx.createGain();
      l.g.gain.value = 0;
      l.g.connect(this.around);
      const come = async () => {
        const buffer = await this.decode(await read(`loop-${name}.mp3`));
        l.ring = new Ring(this.ctx, l.g, buffer, 3, Math.random() * buffer.duration * 0.6);
      };
      come().catch((e) => console.warn('Not to be heard:', e.message));
    }
    l.ring?.tick();
    if (Math.abs((l.now ?? 0) - gain) < 0.004) return;
    l.now = gain;
    l.g.gain.setTargetAtTime(gain, this.ctx.currentTime, 0.35);
  }
  /** The surroundings of this moment by name, from a row of numbers or from words. */
  surroundings(h) {
    const all = Object.fromEntries(HUM.map((n) => [n, 0]));
    if (Array.isArray(h?.hum)) h.hum.forEach((v, i) => (all[HUM[i]] = v));
    else Object.assign(all, h?.hum);
    // Whoever sits inside by day hears the rain on a pane.
    const inside = h?.real && !(all.city > 0.4);
    all.glass = inside ? all.rain : 0;
    if (inside) all.rain = 0;
    all.held = this.slowed ? 1 : 0;
    return all;
  }

  /** Follows the game: `h` is what the core says about this moment. */
  frame(h, dt, { paused = false, still = false } = {}) {
    if (!this.ctx || this.quiet) return;
    const t = this.ctx.currentTime;
    this.day = !!h?.real;
    const hum = this.surroundings(h);
    for (const n of this.loops.keys()) this.hum(n, still || (h?.hush && n !== 'held') ? 0 : (hum[n] ?? 0));

    // By day nobody plays the tune of the night, except on the one Saturday.
    const mood = h?.day === 'Saturday' && h.real && h.mood !== 'none' ? 'sunday' : h?.mood;
    this.music.hush(!!h?.hush);
    if (mood) this.music.mood(mood);
    this.music.warm(this.heat(h));
    this.music.tick();
    this.room(hum.hall > 0.35 ? 'hall' : (h?.room ?? WHERE[mood] ?? 'land'));

    // The oath hangs in the air: the world runs at a tenth.
    const slowed = h?.up === 'oath' || h?.up === 'call';
    if (slowed !== !!this.slowed) {
      this.slowed = slowed;
      this.dipped = 0;
      this.pace(slowed ? 0.3 : 1);
      this.step.gain.cancelScheduledValues(t);
      this.step.gain.setTargetAtTime(slowed ? 0.10 : 1, t, slowed ? 0.1 : 0.4);
    }
    if (this.dipped && t > this.dipped) {
      this.dipped = 0;
      if (!slowed) this.pace(1);
    }
    // Some cores say it with a sound, some with a number.
    if (h?.held !== undefined && this.wasHeld === undefined && h.held < 0.3) this.hold();
    if (h?.held === undefined && this.wasHeld !== undefined) this.breathe();
    this.wasHeld = h?.held;

    this.voice.tick();
    const spoken = this.voice.busy;
    if (spoken !== this.spoken) {
      this.spoken = spoken;
      this.under.gain.setTargetAtTime(spoken ? 0.72 : 1, t, spoken ? 0.12 : 0.5);
    }
    // Falling and pausing put cotton wool in the ears.
    const veil = paused ? 420 : h?.m === 'dead' ? 380 : slowed ? 1500 : 20000;
    if (veil !== this.veiled) {
      this.veiled = veil;
      this.veil.frequency.setTargetAtTime(veil, t, 0.12);
      this.mist.frequency.setTargetAtTime(paused ? 1100 : slowed ? 900 : h?.m === 'dead' ? 700 : 20000, t, 0.2);
      this.around.gain.setTargetAtTime(paused ? 0.35 : 1, t, 0.2);
    }
    // A heart that notices.
    if (h?.m === 'play' && h.hp > 0 && h.hp < h.hpm * 0.25 && !paused) {
      this.beat -= dt;
      if (this.beat < 0) {
        this.beat = 0.95;
        this.at('heart', t, { gain: 0.8 });
      }
    }
  }
  /** 0 calm, 1 engaged, 2 critical. The core may say it itself (`h.heat`). */
  heat(h) {
    if (h?.heat !== undefined) return h.heat;
    if (h?.m !== 'play' || !h.danger) return 0;
    const b = h.boss;
    const low = h.hp < h.hpm * 0.3 || h.oton || b?.open;
    if (!b) return low ? 1.6 : 1;
    return low ? 2 : 1 + Math.min(1, Math.max(0, (0.62 - b.hp) * 3));
  }

  /**
   * The world is rubbed thin for `secs` seconds: no bottom, no room, one narrow line. For the Unmaker of Maps.
   */
  rubThin(secs = 8) {
    if (!this.ctx) return;
    const t = this.ctx.currentTime;
    const f = this.thin.frequency;
    f.cancelScheduledValues(t);
    f.setValueAtTime(40, t);
    f.exponentialRampToValueAtTime(1100, t + 1.6);
    f.setValueAtTime(1100, t + secs - 0.4);
    f.exponentialRampToValueAtTime(10, t + secs);
    this.wet.gain.setTargetAtTime(0.03, t, 0.6);
    this.wet.gain.setTargetAtTime(0.3, t + secs - 0.3, 0.2);
  }

  // ------------------------------------------------------------ The meeting

  /**
   * Everything that has to be exact in the meeting, on the clock of the loudspeakers: call it with every picture while the
   * meeting is on. `t` is its second (`h.meet.t`), `lines` what `ui.ask('meet')` has brought. Nell's pencil and the clock on the
   * wall once a second, the glint 0.27 s before each tap, the pointer on the board. How a nod was comes from outside.
   */
  meeting(t, lines, { pencil = -0.45, board = 0.1 } = {}) {
    const { ctx } = this;
    if (!ctx) return;
    // Loudspeakers are late, wireless ones very much so.
    const late = Math.min(0.2, ctx.outputLatency || ctx.baseLatency || 0);
    const zero = ctx.currentTime - t;
    const m = (this.meet ??= { zero, done: t });
    const off = zero - m.zero;
    // The picture stumbles, the beat does not: it follows slowly and jumps only when it has lost its place.
    if (Math.abs(off) > 0.15) Object.assign(m, { zero, done: t });
    else m.zero += off * 0.03;
    const until = t + 0.35;
    const say = (name, s, how) => s > m.done && s <= until && this.at(name, m.zero + s - late, how);
    for (let s = Math.ceil(m.done); s <= until; s++) {
      say('beat', s, { gain: 1, pan: pencil });
      say('tick', s, { gain: 0.7, pan: 0.55 });
    }
    for (const l of lines ?? []) {
      for (const tap of l.kind === 'double' ? [l.t, l.t + 0.6] : [l.t]) {
        say('glint_soft', tap - 0.27, { gain: 1, pan: board });
        say('tap_board', tap, { gain: 1, pan: board });
      }
    }
    m.done = until;
    this.music.keep('meeting', t);
  }
  /** It is over. */
  adjourn() {
    this.meet = null;
    this.row = 0;
  }

  // ------------------------------------------------------------ A beat somewhere in the world

  /**
   * Somebody beats time: Big Quiet on her door. Call it with every picture as long as she does. `g`, `p`: how loud and where, `rate`:
   * strokes a second; `left`: on what is left of the door. The strokes fall evenly, however unevenly the pictures come.
   */
  drum(g, p, rate, left = false) {
    const { ctx } = this;
    if (!ctx || g < 0.01 || rate <= 0) return (this.stroke = null);
    const t = ctx.currentTime;
    this.stroke ??= t + 0.05;
    while (this.stroke < t + 0.12) {
      this.at(left ? 'door_beat_left' : 'door_beat', this.stroke, { gain: g, pan: p, over: false });
      this.stroke += 1 / rate;
    }
    return this.stroke;
  }

  /** The tongues of the music box. */
  tines() {
    return new Map([...this.sounds].filter(([n]) => n.startsWith('tine')).map(([n, all]) => [+n.slice(4), all[0]]));
  }
  /** Nobody is looking. */
  sleep(on) {
    this.quiet = on;
    if (!this.ctx) return;
    if (on) this.ctx.suspend();
    else this.ctx.resume();
  }
}

/** Seconds of nothing at the beginning: packing adds a little, and a blow has to be heard at once. */
function silence(b) {
  const d = b.getChannelData(0);
  const end = Math.min(d.length, 0.12 * b.sampleRate);
  let i = 0;
  while (i < end && Math.abs(d[i]) < 0.002) i++;
  return i < end ? Math.max(0, i / b.sampleRate - 0.001) : 0;
}

/** The answer of a room to a clap: a few echoes one could count, then a cloud that fades, high notes first. */
function echo(ctx, [sec, dark, , soon, first]) {
  const sr = ctx.sampleRate;
  const n = Math.round(sec * sr);
  const b = ctx.createBuffer(2, n, sr);
  let seed = 7;
  const random = () => ((seed = (seed * 16807) % 2147483647) / 1073741823.5 - 1);
  for (let c = 0; c < 2; c++) {
    const d = b.getChannelData(c);
    let lp = 0;
    let sum = 0;
    let fall = 1;
    let k = 0;
    const down = Math.exp(-6.9 / n);
    for (let i = 0; i < n; i++) {
      if ((i & 63) === 0) k = 1 - Math.exp((-2 * Math.PI * (dark * (1 - i / n) ** 1.6 + 180)) / sr);
      lp += (random() - lp) * k;
      d[i] = (lp * fall * Math.min(1, i / (soon * sr))) / Math.sqrt(k);
      fall *= down;
    }
    for (const [j, ms] of first.entries()) {
      const at = Math.round((ms * (1 + 0.07 * c * (j % 2 ? 1 : -1)) * sr) / 1000);
      const g = (0.9 / (1 + j * 0.55)) * (j % 2 === c ? 1 : 0.6);
      for (let q = 0; q < 24 && at + q < n; q++) d[at + q] += g * Math.exp(-q / 5) * (q % 2 ? 0.4 : 1);
    }
    for (let i = 0; i < n; i++) sum += d[i] * d[i];
    const g = 0.55 / Math.sqrt(sum);
    for (let i = 0; i < n; i++) d[i] *= g;
  }
  return b;
}
