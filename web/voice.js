// Nobody is recorded, and still everybody has a voice: short syllables, made here while the line is being written, from the
// letters of the line and a row of numbers for each person. Quiet, and pleasant for hours. The slider for voices at 0 switches
// them off, and then nothing is worked out either.

/** Samples a second. A voice behind a page does not need more. */
const RATE = 22050;
/** Nobody talks longer than this about one line. */
const LONG = 4.6;
/** Beyond this many syllables the middle of a sentence is swallowed. */
const MANY = 34;

/**
 * f: the pitch, in hertz. r: how far it wanders, in half steps. t: syllables a second. s: the size of the head (1 is a tall man).
 * o: how long the throat stands open, soft is long. b: breath. c: how clearly consonants are said. d: how much of its time a
 * syllable sounds. lift: how much a sentence rises before it falls. wet: how much of the room answers. as: a machine in between.
 * g: what makes them all equally loud, as measured; loud: how loud they are on purpose.
 */
const PEOPLE = {
  // The office
  nell: { f: 186, g: 1.3, r: 2.0, t: 7.4, s: 0.9, o: 0.62, b: 0.22, c: 0.7, d: 0.52, lift: 0.4 },
  dom: { f: 112, g: 1.1, r: 2.4, t: 7.6, s: 1.02, o: 0.5, b: 0.10, c: 0.75, d: 0.66, lift: 0.5, creak: 0.3 },
  tam: { f: 258, g: 1.0, r: 6.5, t: 10.6, s: 0.86, o: 0.56, b: 0.14, c: 0.8, d: 0.62, lift: 1.4, hop: 2.2 },
  halvard: { f: 87, g: 1.6, r: 2.8, t: 4.7, s: 1.08, o: 0.68, b: 0.16, c: 0.55, d: 0.86, lift: 0.8 },
  gwen: { f: 222, g: 0.95, r: 4.6, t: 7.6, s: 0.88, o: 0.52, b: 0.08, c: 0.9, d: 0.72, lift: 1.3 },
  osman: { f: 132, g: 1.0, r: 5.2, t: 8.8, s: 0.98, o: 0.5, b: 0.10, c: 0.85, d: 0.70, lift: 1.1 },
  bea: { f: 204, g: 1.1, r: 2.6, t: 6.4, s: 0.9, o: 0.6, b: 0.14, c: 0.95, d: 0.68, lift: 0.7 },
  sol: { f: 142, g: 1.1, r: 3.6, t: 6.2, s: 1.0, o: 0.66, b: 0.18, c: 0.6, d: 0.82, lift: 0.9 },
  // The night. The same throats, if one listens.
  quiet: { f: 186, g: 0.95, r: 5.8, t: 6.6, s: 0.9, o: 0.42, b: 0.05, c: 0.85, d: 0.9, lift: 1.6, as: 'helmet', loud: 1.5, wet: 0.5 },
  regards: { f: 112, g: 1.0, r: 3.2, t: 6.2, s: 1.02, o: 0.56, b: 0.07, c: 1.25, d: 0.74, lift: 0.8 },
  wick: { f: 266, g: 1.05, r: 5.6, t: 10.0, s: 0.86, o: 0.6, b: 0.24, c: 0.75, d: 0.6, lift: 1.2, hop: 1.8 },
  hal: { f: 80, g: 1.75, r: 2.6, t: 4.1, s: 1.12, o: 0.7, b: 0.2, c: 0.5, d: 0.9, lift: 0.8, as: 'corridor', wet: 1.1 },
  vantage: { f: 150, g: 1.0, r: 1.6, t: 6.8, s: 0.97, o: 0.5, b: 0.08, c: 0.9, d: 0.66, lift: 0.3 },
  addie: { f: 396, g: 2.0, r: 3.6, t: 9.2, s: 0.7, o: 0.5, b: 1, c: 1.2, d: 0.5, lift: 0.9, as: 'paper' },
  quince: { f: 208, g: 1.05, r: 3.4, t: 5.8, s: 0.92, o: 0.6, b: 0.2, c: 0.7, d: 0.8, lift: 1, shake: 0.5 },
  joss: { f: 148, g: 0.95, r: 4.2, t: 6.0, s: 1.1, o: 0.55, b: 0.12, c: 0.7, d: 0.84, lift: 1.1 },
  oona: { f: 178, g: 1.2, r: 2.4, t: 5.0, s: 0.93, o: 0.68, b: 0.26, c: 0.8, d: 0.82, lift: 0.7 },
  pym: { f: 168, g: 0.75, r: 1.0, t: 8.4, s: 0.95, o: 0.46, b: 0.06, c: 1.1, d: 0.48, lift: 0.2 },
  usher: { f: 124, g: 2.6, r: 1.4, t: 6.8, s: 1, o: 0.6, b: 0.9, c: 1.1, d: 0.6, lift: 0.4, wet: 0.7, as: 'whisper' },
  headusher: { f: 108, g: 2.4, r: 1.4, t: 6.0, s: 1.05, o: 0.6, b: 0.8, c: 1.1, d: 0.6, lift: 0.4, wet: 0.7, as: 'whisper' },
  registrar: { f: 60, g: 0.85, r: 1.8, t: 4.4, s: 1.3, o: 0.5, b: 0.2, c: 0.9, d: 0.92, lift: 0.4, wet: 1.2, loud: 1.2 },
  toll: { f: 74, g: 0.85, r: 1.6, t: 4.6, s: 1.22, o: 0.4, b: 0.1, c: 0.9, d: 0.9, lift: 0.3, wet: 0.5, as: 'helmet', loud: 1.1 },
  wickling: { f: 700, g: 1.0, r: 7, t: 12, s: 0.55, o: 0.5, b: 0.5, c: 0.6, d: 0.5, lift: 1.5, hop: 3 },
  snuffer: { f: 240, g: 1.3, r: 5, t: 8, s: 0.8, o: 0.4, b: 0.7, c: 1, d: 0.6, lift: 0.8 },
  // Whoever is delighted about everything has no throat at all.
  tallowgate: { as: 'chord', t: 5.2, r: 0, f: 0 },
  bartleby: { as: 'beep', t: 4.0, r: 0, f: 0 },
};
/** They have no voice: oneself, and what one only reads. */
const SILENT = new Set(['you', 'avatar', 'hero', 'phone', 'terms', 'memo', 'none', 'thought']);

/** The first three resonances of a mouth, for a tall man. */
const MOUTH = { a: [740, 1190, 2500], e: [540, 1780, 2480], i: [330, 2200, 2900], o: [510, 900, 2450], u: [350, 860, 2300], y: [330, 1900, 2500], '': [500, 1450, 2450] };
const HARD = /[ptkbdgcqx]/;
const HISS = /[sfzvhj]/;

/** A number between 0 and 1 that is always the same for the same words. */
function chance(seed) {
  let h = seed | 0 || 1;
  return () => {
    h ^= h << 13;
    h ^= h >>> 17;
    h ^= h << 5;
    return (h >>> 0) / 4294967296;
  };
}
const number = (s) => [...s].reduce((h, c) => Math.imul(h ^ c.codePointAt(0), 0x01000193) >>> 0, 0x811c9dc5);

/** A stranger gets the voice that his name happens to make. */
function stranger(who) {
  const r = chance(number(who));
  const low = r() < 0.5;
  return { f: low ? 98 + 42 * r() : 176 + 58 * r(), r: 2 + 3.5 * r(), t: 6 + 3 * r(), s: low ? 0.98 + 0.08 * r() : 0.86 + 0.06 * r(), o: 0.48 + 0.18 * r(), b: 0.08 + 0.16 * r(), c: 0.6 + 0.5 * r(), d: 0.6 + 0.25 * r(), lift: 0.4 + r() };
}

/** A line as syllables: { v: vowel, on: what begins it, gap: a rest behind it, end: '.', '?', '!' or ',' }. */
export function syllables(text) {
  const out = [];
  const words = text.toLowerCase().replaceAll('*', '').normalize('NFD').replace(/[\u0300-\u036f]/g, '').match(/[a-z']+|\d+|[.,;:!?\u2026\u2014-]+/g) ?? [];
  for (const w of words) {
    if (!/[a-z\d]/.test(w)) {
      const last = out.at(-1);
      if (last) {
        last.end = w.includes('?') ? '?' : w.includes('!') ? '!' : /[.\u2026]/.test(w) ? '.' : ',';
        last.gap = /[\u2026]|\.\.\./.test(w) ? 3 : last.end === ',' ? 1 : 1.9;
      }
      continue;
    }
    if (/\d/.test(w)) {
      for (const d of w.slice(0, 4)) out.push({ v: 'eiouaeiuai'[+d], on: 't', gap: 0 });
      continue;
    }
    // An e at the end is mostly only written.
    const parts = w.replace(/([^aeiouy])e$/, '$1').match(/[^aeiouy]*[aeiouy]+/g) ?? [w];
    parts.forEach((p, i) => {
      const v = p.match(/[aeiouy]+/)?.[0] ?? '';
      out.push({ v: v[0] ?? '', w: v.length > 1 ? v[1] : null, on: p[0] && !/[aeiouy]/.test(p[0]) ? p[0] : '', first: i === 0 && parts.length > 1, gap: 0 });
    });
  }
  if (out.length <= MANY) return out;
  // The beginning and the end of what somebody says are what one remembers.
  const cut = out.length - MANY;
  const from = Math.round(MANY * 0.6);
  return [...out.slice(0, from), ...out.slice(from + cut)];
}

/** When each syllable begins, how long it is, and how high: a sentence is a line that rises a little and then comes home. */
export function speech(text, p, seed = number(text)) {
  const all = syllables(text);
  const r = chance(seed);
  const beat = 1 / p.t;
  let at = 0;
  let from = 0;
  const out = [];
  while (from < all.length) {
    let to = from;
    while (to < all.length - 1 && !all[to].end) to++;
    const end = all[to].end ?? '.';
    const n = to - from + 1;
    for (let i = from; i <= to; i++) {
      const s = all[i];
      const q = n > 1 ? (i - from) / (n - 1) : 1;
      const lean = s.first || (i === from && n > 2) ? 1 : 0;
      const wide = p.r * (end === '!' ? 1.4 : 1);
      let h = wide * ((p.lift ?? 0.7) * (0.55 * Math.sin(Math.PI * Math.min(1, q * 1.15)) - 0.5 * q) + 0.42 * lean + 0.5 * (r() - 0.5));
      if (p.hop) h += (i % 2 ? 0.5 : -0.5) * p.hop;
      // The last step says what kind of sentence it was.
      if (i === to) h += end === '?' ? 0.9 * p.r + 1.5 : end === ',' ? 0.2 * p.r : -0.35 * p.r - 0.8;
      const long = beat * (0.86 + 0.28 * r()) * (lean ? 1.14 : 1) * (i === to ? 1.35 : 1);
      out.push({ ...s, at, long, h, end: i === to ? end : null, lean, slide: i === to ? (end === '?' ? 2.4 : -1.2) : (r() - 0.6) * 0.8 });
      at += long + (i === to ? (s.gap || 1) * beat * 0.9 : 0);
    }
    from = to + 1;
  }
  // Whoever has more to say than time says it a little faster.
  const k = at > LONG ? LONG / at : 1;
  for (const s of out) {
    s.at *= k;
    s.long *= k;
  }
  return out;
}

/** The samples of one syllable: pulses of a throat through a mouth that moves. `state` is carried on to the next one. */
export function syllable(s, p, state, rate = RATE) {
  const { r } = state;
  const on = Math.max(0.028, s.long * (p.d ?? 0.8));
  const n = Math.round((on + 0.035) * rate);
  const out = new Float32Array(n);
  const f0 = p.f * 2 ** (s.h / 12);
  if (p.as === 'chord') {
    // Three friendly notes, whichever.
    const root = [349.2, 392, 440, 523.3][Math.floor(r() * 4)];
    for (const [m, a] of [[1, 1], [1.26, 0.8], [1.498, 0.8], [2, 0.3]]) {
      for (let i = 0; i < n; i++) {
        const t = i / rate;
        out[i] += Math.sin(6.2832 * root * m * t + 0.7 * Math.exp(-t * 18) * Math.sin(6.2832 * root * m * t)) * a * Math.min(1, t / 0.008) * Math.exp(-t * 9) * 0.16;
      }
    }
    return out;
  }
  if (p.as === 'beep') {
    const f = s.end ? 587 : 784;
    for (let i = 0; i < n; i++) out[i] = (Math.sin((6.2832 * f * i) / rate) + 0.3 * Math.sin((18.85 * f * i) / rate)) * Math.min(1, i / 60, (n - i) / 200) * 0.14;
    return out;
  }
  const hard = HARD.test(s.on);
  const hiss = HISS.test(s.on);
  const c = p.c;
  const to = MOUTH[s.v] ?? MOUTH[''];
  const then = s.w ? MOUTH[s.w] : to;
  const paper = p.as === 'paper';
  const whisper = p.as === 'whisper';
  const width = [80, 100, 160];
  const gain = [1, paper ? 0.9 : 0.62, paper ? 0.6 : 0.3];
  const F = state.mouth;
  const z = state.z;
  let co = [];
  // How much of the mouth is shut at the beginning.
  const shut = (hard ? 0.02 : hiss ? 0.2 : s.on ? 0.34 : 0.55) + (1 - Math.min(1, c)) * 0.3;
  const rise = (hard ? 0.009 : 0.022) * rate;
  const strong = (0.72 + 0.28 * (s.lean ?? 0)) * (s.end === '!' ? 1.15 : 1);
  for (let i = 0; i < n; i++) {
    const t = i / rate;
    const q = Math.min(1, t / on);
    if ((i & 31) === 0) {
      const mix = q < 0.55 ? 0 : (q - 0.55) / 0.45;
      co = F.map((v, k) => {
        const goal = (to[k] + (then[k] - to[k]) * mix) / p.s;
        F[k] = v + (goal - v) * (q < 0.05 ? 0.12 : 0.22);
        const w = (6.2832 * F[k]) / rate;
        const e = Math.exp((-Math.PI * width[k] * (whisper || paper ? 1.8 : 1)) / rate);
        return [(1 - e) * 4 * Math.sin(w) * gain[k], 2 * e * Math.cos(w), -e * e];
      });
    }
    // The throat.
    const shake = p.shake ? p.shake * Math.sin(6.2832 * 5.6 * t + state.ph0) * 0.35 : 0;
    let f = f0 * 2 ** ((s.slide * (q - 0.3) + shake) / 12);
    if (p.creak && s.end && q > 0.6) f *= 1 - p.creak * 0.5 * (r() > 0.5 ? 1 : 0.2);
    state.ph += f / rate;
    if (state.ph >= 1) state.ph -= 1;
    const a = p.o * 0.7;
    const b = p.o * 0.3;
    const { ph } = state;
    const g = ph < a ? 0.5 - 0.5 * Math.cos((Math.PI * ph) / a) : ph < a + b ? Math.cos((0.5 * Math.PI * (ph - a)) / b) : 0;
    let src = (g - state.g) * (rate / f) * 0.16;
    state.g = g;
    const noise = r() * 2 - 1;
    if (paper || whisper) src = src * (paper ? 0.16 : 0.05) + noise * (paper ? 0.55 : 0.5);
    else src += noise * p.b * (0.12 + 0.5 * g);
    // What begins the syllable.
    const head = t * rate;
    let e = head < rise ? shut + (1 - shut) * Math.sin((0.5 * Math.PI * head) / rise) : 1;
    if (hard && head < rise * 0.6) e *= 0.25;
    if (hiss && t < 0.045 * c) src += noise * 0.8 * c * (1 - t / (0.045 * c));
    if (hard && t < 0.012) src += noise * 1.1 * c * (1 - t / 0.012);
    e *= t < on ? 1 - 0.35 * q : 0.65 * Math.max(0, 1 - (t - on) / 0.035) ** 1.5;
    state.tilt += (src - state.tilt) * 0.55;
    let y = 0;
    for (let k = 0; k < 3; k++) {
      const v = state.tilt * co[k][0] + co[k][1] * z[k * 2] + co[k][2] * z[k * 2 + 1];
      z[k * 2 + 1] = z[k * 2];
      z[k * 2] = v;
      y += k === 1 ? -v : v;
    }
    out[i] = y * e * strong * 0.30;
  }
  if (paper) crackle(out, r, rate);
  return out;
}
/** Addie is a sheet of paper: whatever she says, she rustles. */
function crackle(x, r, rate) {
  for (let i = 0; i < x.length; i += Math.floor(20 + r() * 190)) {
    const f = 1700 + 4200 * r();
    const a = 0.10 * r() ** 2;
    const n = Math.min(x.length - i, 60);
    for (let k = 0; k < n; k++) x[i + k] += a * Math.sin((6.2832 * f * k) / rate) * Math.exp(-k / 14);
  }
}
/** What a throat remembers from one syllable to the next. */
export const throat = (seed) => {
  const r = chance(seed);
  return { r, ph: 0, ph0: r() * 6, g: 0, tilt: 0, z: new Float64Array(6), mouth: [...MOUTH['']] };
};

export class Voice {
  constructor(sound) {
    this.sound = sound;
    /** Who is speaking: one at a time in every lane. */
    this.lanes = new Map();
    this.name = '';
  }
  /** What somebody sounds like. */
  static of(who) {
    if (SILENT.has(who)) return null;
    return PEOPLE[who] ?? stranger(who ?? 'nobody');
  }

  /**
   * Says it, as somebody would who is overheard through a wall. Whoever was speaking in this lane stops. Returns whether there
   * is anything to hear. `lane`: 'talk' for conversations, anything else for calls in passing.
   */
  say(text, { who = null, lane = 'talk', pan = 0, gain = 1 } = {}) {
    this.hush(lane);
    const { sound } = this;
    const p = Voice.of(who);
    if (!text || !p || !sound.ctx || !(sound.settings.voices > 0)) return false;
    const { ctx } = sound;
    const seed = number(`${who}|${text}`);
    const all = speech(text, p, seed);
    if (!all.length) return false;
    const out = ctx.createGain();
    out.gain.value = gain * (p.g ?? 1) * (p.loud ?? 1) * 0.5;
    const place = ctx.createStereoPanner();
    place.pan.value = Math.max(-0.8, Math.min(0.8, pan));
    this.machine(p, out, place);
    place.connect(sound.speech);
    let wet = null;
    if (p.wet) {
      wet = ctx.createGain();
      wet.gain.value = p.wet;
      place.connect(wet).connect(sound.wetSpeech);
    }
    const last = all.at(-1);
    this.lanes.set(lane, { p, all, i: 0, at: ctx.currentTime + 0.03, out, place, state: throat(seed), srcs: new Set(), end: ctx.currentTime + last.at + last.long + 0.1 });
    this.tick();
    return true;
  }
  /** What stands between a mouth and one's ear: a brass helmet, a corridor, the thinness of paper. */
  machine(p, from, to) {
    const { ctx } = this.sound;
    const f = (type, freq, q, g = 0) => {
      const b = ctx.createBiquadFilter();
      b.type = type;
      b.frequency.value = freq;
      b.Q.value = q;
      b.gain.value = g;
      return b;
    };
    const chain = {
      helmet: () => [f('highpass', 210, 0.5), f('peaking', 640, 3.2, 9), f('peaking', 1180, 3.6, 8), f('peaking', 2050, 3, 5), f('lowpass', 4200, 0.5)],
      corridor: () => [f('highpass', 110, 0.5), f('lowpass', 1700, 0.4), f('peaking', 240, 1.2, 3)],
      paper: () => [f('highpass', 700, 0.6), f('peaking', 2600, 1.2, 4), f('lowpass', 6500, 0.5)],
      whisper: () => [f('highpass', 420, 0.5), f('lowpass', 5200, 0.5)],
    }[p.as]?.() ?? [f('highpass', 90, 0.5), f('lowpass', 3600, 0.4)];
    chain.reduce((a, b) => a.connect(b), from).connect(to);
  }
  /** Works out what is due within the next quarter of a second, and no more: a line costs nothing that one could see. */
  tick() {
    const { ctx, speech: bus } = this.sound;
    if (!ctx || !bus) return;
    const now = ctx.currentTime;
    for (const [lane, l] of this.lanes) {
      while (l.i < l.all.length && l.at + l.all[l.i].at < now + 0.25) {
        const s = l.all[l.i++];
        const data = syllable(s, l.p, l.state);
        const buffer = ctx.createBuffer(1, data.length, RATE);
        buffer.copyToChannel(data, 0);
        const src = ctx.createBufferSource();
        src.buffer = buffer;
        src.connect(l.out);
        src.start(Math.max(now, l.at + s.at));
        l.srcs.add(src);
        src.onended = () => l.srcs.delete(src);
      }
      if (now > l.end) this.lanes.delete(lane);
    }
  }
  hush(lane) {
    const l = this.lanes.get(lane);
    if (!l) return;
    this.lanes.delete(lane);
    const t = this.sound.ctx.currentTime;
    l.out.gain.setTargetAtTime(0, t, 0.02);
    for (const s of l.srcs) s.stop(t + 0.12);
    setTimeout(() => l.place.disconnect(), 300);
  }
  /** Whether anybody is being heard. */
  get busy() {
    const t = this.sound.ctx?.currentTime ?? 0;
    for (const l of this.lanes.values()) if (l.end > t) return true;
    return false;
  }
}
