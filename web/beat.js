// The clock of a meeting. Whoever nods to a beat hears it, sees it and presses a key, and a browser has a clock of
// its own for each of the three: loudspeakers count samples, pictures count refreshes, keys carry a time stamp.
// Here they are all told in the seconds of the meeting, and sounds are ordered early enough to be *heard* on time.
//
//   beat.follow(h.meet.t)        every picture: which second the core has got to
//   beat.now                     the second one sees right now
//   beat.at(e.timeStamp)         the second in which a key went down
//   beat.plan(t, (when) => …)    calls back shortly before second `t`, with the time of the loudspeakers that
//                                will be heard at `t`
//   beat.play(name, t, gain)     a recording, heard at `t`
//   beat.syllable(t, …)          somebody who talks, but says nothing one could write down

/** How far ahead things are ordered, in seconds. After a pause that much of the old plan may still be heard. */
const AHEAD = 0.14;
/** Two decimals are all that the core tells, so its clock is read many times. If it is off by more, it has jumped. */
const JUMP = 0.02;

/** The two notes of a throat that make a vowel, in Hz. */
const VOWELS = { a: [760, 1250], e: [520, 1850], i: [340, 2250], o: [500, 930], u: [360, 830], y: [330, 2000] };

export class Beat {
  constructor(app) {
    this.app = app;
    this.off = null;
    this.list = [];
  }
  /** The time of the picture that is being made, in milliseconds. */
  get frame() {
    return document.timeline?.currentTime ?? performance.now();
  }
  follow(t) {
    const off = this.frame / 1000 - t;
    this.off = this.off === null || Math.abs(off - this.off) > JUMP ? off : this.off + (off - this.off) * 0.12;
    this.now = this.at(this.frame);
    this.order();
  }
  at(stamp) {
    return this.off === null ? 0 : stamp / 1000 - this.off;
  }

  // ------------------------------------------------------------ Loudspeakers

  get ctx() {
    const { ctx } = this.app.sound;
    return ctx?.state === 'running' ? ctx : null;
  }
  /** What the clock of the loudspeakers has to say for something to be heard in second `t`. */
  heard(t) {
    const { ctx } = this;
    // Wireless headphones are later than they admit. How much is a setting.
    const p = (t + this.off - (this.app.settings.lag ?? 0)) * 1000;
    const o = ctx.getOutputTimestamp?.();
    if (o?.performanceTime > 0 && o.contextTime > 0) return o.contextTime + (p - o.performanceTime) / 1000;
    return ctx.currentTime + (p - performance.now()) / 1000 - (ctx.outputLatency || ctx.baseLatency || 0);
  }
  plan(t, f) {
    this.list.push({ t, f });
    this.list.sort((a, b) => a.t - b.t);
  }
  order() {
    const lag = this.app.settings.lag ?? 0;
    while (this.list.length && this.list[0].t < this.now + AHEAD + lag) {
      const { t, f } = this.list.shift();
      // Whatever is long past was meant for somebody who was not listening.
      if (this.ctx && t > this.now - 0.05) f(Math.max(this.ctx.currentTime, this.heard(t)));
    }
  }
  /** Forgets all of it, say because the meeting is over. */
  clear() {
    this.list = [];
  }

  // ------------------------------------------------------------ Sounds

  play(name, t, gain = 0.5, pan = 0) {
    this.plan(t, (when) => {
      const { sound } = this.app;
      const all = sound.sounds.get(name);
      if (!all?.length) return MADE[name]?.(this.ctx, sound.clear, when, gain);
      const { buffer, skip } = sound.other(name, all);
      const src = this.ctx.createBufferSource();
      src.buffer = buffer;
      const g = this.ctx.createGain();
      g.gain.value = gain;
      const p = this.ctx.createStereoPanner();
      p.pan.value = pan;
      src.connect(g).connect(p).connect(sound.clear);
      src.start(when, skip);
      src.onended = () => p.disconnect();
    });
  }
  /**
   * One syllable of a voice behind glass. `vowel` is the letter it is made of, `pitch` in Hz, `long` in seconds.
   * Every syllable begins with the lips closed, which is why it sounds like somebody.
   */
  syllable(t, { vowel = 'a', pitch = 212, long = 0.14, gain = 0.5, pan = 0 } = {}) {
    this.plan(t, (when) => {
      const { ctx, app } = this;
      const [one, two] = VOWELS[vowel] ?? VOWELS.a;
      const end = when + long;
      const osc = ctx.createOscillator();
      osc.type = 'sawtooth';
      osc.frequency.setValueAtTime(pitch * 0.94, when);
      osc.frequency.linearRampToValueAtTime(pitch * 1.04, when + long * 0.4);
      osc.frequency.linearRampToValueAtTime(pitch * 0.9, end + 0.05);
      const out = ctx.createGain();
      out.gain.setValueAtTime(0, when);
      out.gain.linearRampToValueAtTime(gain, when + 0.022);
      out.gain.setValueAtTime(gain, end - 0.05);
      out.gain.exponentialRampToValueAtTime(0.0008, end + 0.05);
      for (const [shut, open, q, loud] of [[250, one, 5, 1.5], [900, two, 8, 0.75], [2300, 2750, 9, 0.22]]) {
        const f = ctx.createBiquadFilter();
        f.type = 'bandpass';
        f.Q.value = q;
        f.frequency.setValueAtTime(shut, when);
        f.frequency.exponentialRampToValueAtTime(open, when + 0.05);
        const g = ctx.createGain();
        g.gain.value = loud;
        osc.connect(f).connect(g).connect(out);
      }
      const p = ctx.createStereoPanner();
      p.pan.value = pan;
      out.connect(p).connect(app.sound.speech ?? app.sound.clear);
      osc.start(when);
      osc.stop(end + 0.08);
      osc.onended = () => p.disconnect();
    });
  }
}

/** As long as nobody has recorded them: a beat that cannot be heard is no beat. */
const ping = (ctx, out, when, gain, notes, secs) => {
  const g = ctx.createGain();
  g.gain.setValueAtTime(gain, when);
  g.gain.exponentialRampToValueAtTime(0.0005, when + secs);
  g.connect(out);
  notes.forEach(([f, k]) => {
    const o = ctx.createOscillator();
    const a = ctx.createGain();
    o.frequency.value = f;
    a.gain.value = k;
    o.connect(a).connect(g);
    o.start(when);
    o.stop(when + secs + 0.02);
    o.onended = () => a.disconnect();
  });
  setTimeout(() => g.disconnect(), (when - ctx.currentTime + secs) * 1000 + 300);
};
const MADE = {
  tap_board: (c, o, w, g) => ping(c, o, w, g * 0.7, [[430, 0.6], [655, 0.4], [1320, 0.22], [2350, 0.12]], 0.11),
  tick: (c, o, w, g) => ping(c, o, w, g * 0.3, [[2150, 0.5], [3930, 0.3]], 0.03),
  beat: (c, o, w, g) => ping(c, o, w, g * 0.35, [[880, 0.5], [1870, 0.2]], 0.05),
  glint_soft: (c, o, w, g) => ping(c, o, w, g * 0.16, [[6300, 0.4], [7950, 0.5], [9480, 0.3]], 0.34),
};
