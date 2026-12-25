// Stamping. It is one gesture, for a contract on the desk by day and for an oath in the air by night: take the
// stamp, hold it over a clause, and let it come down. This file knows how heavy it is, where it would land, how it
// sticks for a moment when it was right and how it is thrown off when it was not. What a hit means is for the
// window to say.
//
//   const hand = new Stamping(ui, el, {
//     sheet: () => el.querySelector('.sheet'),              the paper; prints stay on it
//     clauses: () => [...el.querySelectorAll('[data-n]')],   what can be hit, each with its number
//     stamps: [{ word: 'Breach', kind: 'red', home: () => [x, y], pad: true },
//              { word: 'Kept', kind: 'green', home: …, n: 0 }],    in rems; `n`: whatever it hits, it says this
//     hit: (n, stamp) => true,       asked in the very moment of contact: did it take?
//     jolt: (x, y, force) => {},     maybe: the desk jumps
//     after: (n, took) => {},        maybe: it has let go again
//     beside: () => [x, y],          maybe: where KEPT goes by itself; otherwise the foot of the sheet
//     scale: () => 0.8,              maybe: smaller, where there is less room
//   });
//   hand.step(dt)            every frame
//   hand.key(e, act, n)      1 to 5, 0, F, Esc. True if it meant something. `n` is the clause under the cursor
//   hand.press(n)            once: hold it there. Twice: down
//   hand.hang(n)             hold it there, because the cursor has gone there
//   hand.stop(true)          nothing can be stamped now
//   hand.demo(n)             somebody else shows how it is done
//   hand.printed(n)          it was done long ago
import { luck } from './crack.js';
import { Print } from './ink.js';
import { calm, clamp, make } from './parts.js';
import { dim, draw, shadow } from './toy.js';
import { FELT, HIGH, pad, rem, rubber, stand, wide } from './ui/things.js';

/** How high it hangs while one makes up one's mind, in rems. */
const HANG = 2.6;
/** Room on the canvas around it: how wide, how high, and where its foot is. */
const [W, H, X, Y] = [30, 31, 13, 17];
/** What it turns around when it is thrown. */
const HEART = 3.2;
/** It stands in the way of nothing that wants to be clicked, except here. */
const GRIP = { left: 6.6, up: 6.6, down: 3 };

const out = (k) => 1 - (1 - k) ** 3;
const both = (k) => k * k * (3 - 2 * k);

export class Stamping {
  constructor(ui, el, o) {
    Object.assign(this, { ui, el, o, still: 0, held: null, over: null, off: false });
    this.calm = calm.matches || ui.app.settings.still;
    this.die = luck(Math.floor(performance.now()) % 9973);
    this.wet = [];
    this.box = make('rubbers');
    this.aim = make('aim');
    this.aim.hidden = true;
    this.box.append(this.aim);
    this.all = o.stamps.map((s) => this.stamp(s));
    el.append(this.box);
    this.listen();
    this.place();
  }

  /** One of them, and something to take hold of. */
  stamp(s) {
    const kind = s.kind ?? 'red';
    const thing = rubber(s.word, kind);
    const canvas = make('rubber', '', 'canvas');
    const grip = make('grip', '', 'button');
    grip.setAttribute('aria-label', s.n === 0 ? `Stamp the whole of it ${s.word.toUpperCase()}` : `The stamp ${s.word.toUpperCase()}. Drag it onto a clause`);
    grip.dataset.grip = kind;
    if (s.n === undefined) grip.tabIndex = -1;
    this.box.append(grip, canvas);
    return { ...s, kind, thing, canvas, grip, wide: wide(s.word), floor: s.pad ? FELT : 0, at: [0, 0, 0], turn: [0, 0, 0], mode: 'rest', act: null, seed: 1 + Math.floor(this.die() * 400) };
  }
  /** Its next print, made in good time. */
  inked(s, press = 1) {
    return new Print(s.word, s.kind, { high: HIGH * this.k, seed: ++s.seed, lean: this.die() * 1.4 - 0.7, press });
  }
  /** Everything to its place, after the window has changed its size. From here on one unit is `k` rems. */
  place() {
    const k = this.o.scale?.() ?? 1;
    const px = rem() * k;
    const news = px !== this.rem;
    Object.assign(this, { k, rem: px });
    for (const s of this.all) {
      const [x, y] = (s.at0 = s.home().map((v) => v / k));
      const put = (el, l, t, w, h) => Object.assign(el.style, { left: `${(l * k).toFixed(2)}rem`, top: `${(t * k).toFixed(2)}rem`, width: `${(w * k).toFixed(2)}rem`, height: `${(h * k).toFixed(2)}rem` });
      if (s.pad) {
        s.tin?.el.remove();
        s.tin = stand(pad(s.word, s.kind), { w: s.wide + 5, h: HIGH + 5, y: HIGH / 2 + 2.2, dark: 0.36, k });
        put(s.tin.el, x - s.tin.foot[0] / k, y - s.tin.foot[1] / k, s.wide + 5, HIGH + 5);
        this.box.prepend(s.tin.el);
      }
      put(s.grip, x - s.wide / 2 - 0.6, y - GRIP.up, s.wide + 1.2, GRIP.up + GRIP.down);
      Object.assign(s.canvas.style, { width: `${W * k}rem`, height: `${H * k}rem` });
      if (s.mode === 'rest') s.at = [x, y, s.floor];
      if (news || !s.next) s.next = this.inked(s);
      s.drawn = '';
      this.show(s);
    }
  }
  close() {
    this.box.remove();
  }
  play(name, gain = 0.5, rate = 1) {
    this.ui.app.sound.play(name, gain, 0, rate);
  }

  // ------------------------------------------------------------ Where one means

  /** The clause at a height of the page, and where a print on it would lie. `free`: somebody holds it there on purpose. */
  target(s, x, y, free) {
    const k = this.rem;
    const r = this.o.sheet()?.getBoundingClientRect();
    if (!r) return null;
    const half = s.wide / 2 + 0.5;
    const [left, right] = [r.left / k + half, r.right / k - half];
    if (free && (x < left - half || x > right + half || y < r.top / k - 1 || y > r.bottom / k + 1)) return null;
    if (s.n === 0) {
      const low = r.bottom / k - HIGH / 2 - 0.4;
      return { n: 0, x: clamp(x ?? right - 1, left, right), y: free ? clamp(y, r.top / k + HIGH / 2 + 0.4, low) : low };
    }
    let best = null;
    for (const li of this.o.clauses()) {
      const c = li.getBoundingClientRect();
      const mid = (c.top + c.bottom) / 2 / k;
      const far = Math.abs(y - mid);
      if (!best || far < best.far) best = { n: +li.dataset.n, far, mid, reach: (c.bottom - c.top) / 2 / k, li };
    }
    if (!best || (free && best.far > best.reach + 2.4)) return null;
    // It lands where it is held, only a little more on the clause than on its neighbours.
    return { n: best.n, li: best.li, x: clamp(x, left, right), y: best.mid + clamp((y - best.mid) * 0.5, -0.7, 0.7) };
  }
  /** Where the hand would put it by itself: on the right, never twice in the same place. */
  usual(s, n) {
    const k = this.rem;
    const r = this.o.sheet().getBoundingClientRect();
    const x = r.right / k - s.wide / 2 - 1.5 - this.die() * 1.6;
    if (s.n === 0) {
      const at = this.o.beside?.().map((v) => v / this.k);
      return this.target(s, at?.[0] ?? x, at?.[1] ?? 0, !!at);
    }
    const li = this.o.clauses().find((c) => +c.dataset.n === n);
    if (!li) return null;
    const c = li.getBoundingClientRect();
    return this.target(s, x, (c.top + c.bottom) / 2 / k + this.die() * 0.7 - 0.35, false);
  }
  /** Shows which clause is meant, and what it would cover. */
  mean(s, t) {
    const n = t ? t.n : null;
    const same = this.over?.n === n && this.over?.s === s;
    this.over = t ? { ...t, s } : null;
    for (const li of this.o.clauses()) li.classList.toggle('meant', !!t && +li.dataset.n === n);
    this.o.sheet()?.classList.toggle('meant', n === 0);
    this.aim.hidden = !t;
    if (!t) return;
    this.aim.className = `aim ${s.kind}`;
    this.aim.style.cssText = `width:${(s.wide * this.k).toFixed(2)}rem;height:${HIGH * this.k}rem;transform:translate(${((t.x - s.wide / 2) * this.rem).toFixed(1)}px,${((t.y - HIGH / 2) * this.rem).toFixed(1)}px)`;
    if (!same) this.play('point', 0.35);
  }

  // ------------------------------------------------------------ What one can do with it

  /** The stamp that says this: KEPT for 0, BREACH for everything else. */
  for(n) {
    return this.all.find((s) => (n === 0 ? s.n === 0 : s.n === undefined));
  }
  get armed() {
    return this.held?.mode === 'hang' ? this.over?.n : null;
  }
  get busy() {
    return this.all.some((s) => ['down', 'up', 'thrown'].includes(s.mode));
  }
  /** Once: it comes and hangs over the clause. Twice: it comes down. */
  press(n) {
    if (this.off || this.busy) return false;
    const s = this.for(n);
    if (!s) return false;
    // In the hand it goes wherever it is held, over the clause it already hangs there.
    if (this.held === s && this.over && (s.mode === 'hand' || (s.mode === 'hang' && this.over.n === n))) return this.strike();
    return this.hang(n);
  }
  /** `then` is for whoever is in a hurry: it does not hang, it comes down. */
  hang(n, then = null) {
    const s = this.for(n);
    if (!s || (this.off && !s.auto) || this.busy) return false;
    if (this.held === s && s.mode === 'hang' && this.over?.n === n && !then) return true;
    const t = this.usual(s, n);
    if (!t) return false;
    if (this.held && this.held !== s) this.back(this.held, true);
    if (this.held !== s) this.play('pick', 0.45);
    this.held = s;
    s.mode = 'hang';
    s.bob = 0;
    this.mean(s, t);
    const far = Math.hypot(t.x - s.at[0], t.y - s.at[1]);
    this.fly(s, [t.x, t.y, HANG], this.calm ? 0.01 : (then ? 0.07 : 0.12) + far * 0.0045, 1.4, then);
    return true;
  }
  /** Somebody else knows better, and does it for us. */
  demo(n) {
    const s = this.for(n) ?? this.all[0];
    s.act = null;
    s.auto = true;
    s.mode = 'rest';
    if (!this.hang(n, () => this.run(s, this.calm ? 0.01 : 0.28, () => {}, () => this.strike()))) s.auto = false;
  }
  /** Puts it back where it belongs. */
  back(s = this.held, quiet = false) {
    if (!s) return;
    if (s === this.held) {
      this.held = null;
      this.mean(s, null);
    }
    s.mode = 'back';
    const far = Math.hypot(s.at[0] - s.at0[0], s.at[1] - s.at0[1]);
    this.fly(s, [...s.at0, s.floor], this.calm ? 0.01 : 0.16 + far * 0.006, 1.2, () => {
      s.mode = 'rest';
      if (!quiet) this.play('mug', 0.25, 1.5);
    });
  }
  /** Nothing can be stamped now, or again. */
  stop(on) {
    this.off = on;
    if (on && this.held && !this.busy) this.back();
    for (const s of this.all) s.grip.disabled = on;
  }

  /** Down. Everything about it is over in a sixth of a second, and all of that sixth counts. */
  strike(n = this.over?.n) {
    const s = this.held;
    if (!s || !this.over || (this.off && !s.auto) || this.busy) return false;
    const t = this.over;
    s.mode = 'down';
    this.held = null;
    this.aim.hidden = true;
    const from = [...s.at];
    const tip = [...s.turn];
    // Nobody ever stamps quite straight.
    const askew = (this.die() - 0.5) * 0.075;
    const up = this.calm ? 0 : 0.085;
    const secs = up + 0.062;
    this.run(s, secs, (k) => {
      const at = k * secs;
      const a = up ? clamp(at / up) : 1;
      const b = clamp((at - up) / (secs - up));
      const go = both(clamp(k * 1.4));
      const top = from[2] + (this.calm ? 0 : 3.1) * out(a);
      s.at = [from[0] + (t.x - from[0]) * go, from[1] + (t.y - from[1]) * go, top * (1 - b ** 2.6)];
      s.turn = [tip[0] * (1 - go) - 0.16 * out(a) * (1 - b), tip[1] * (1 - go), tip[2] + (askew - tip[2]) * go];
    }, () => this.contact(s, n, t, askew));
    return true;
  }
  contact(s, n, t, askew) {
    s.at = [t.x, t.y, -0.1];
    s.turn = [0, 0, askew];
    this.still = this.calm ? 0 : 0.06;
    s.burst = this.calm ? 0 : 0.12;
    const took = s.auto || this.o.hit(n, s);
    s.auto = false;
    this.mean(s, null);
    this.print(s, t, askew, took);
    this.show(s);
    const next = () => {
      this.o.jolt?.(t.x * this.k, t.y * this.k, took ? 1 : 0.7);
      if (took) this.leave(s, n, askew);
      else this.thrown(s, n);
    };
    this.wait = next;
  }
  /** What stays on the sheet. If it did not take, that is almost nothing, and soon less. */
  print(s, t, askew, took) {
    const p = took ? s.next : this.inked(s, 0.36);
    const sheet = this.o.sheet();
    const r = sheet.getBoundingClientRect();
    p.el.style.left = `${((t.x - r.left / this.rem) * this.k - p.wide / 2 - 0.55).toFixed(2)}rem`;
    p.el.style.top = `${((t.y - r.top / this.rem) * this.k - p.high / 2 - 0.55).toFixed(2)}rem`;
    p.el.style.rotate = `${askew.toFixed(4)}rad`;
    if (!took) p.el.classList.add('faint');
    sheet.append(p.el);
    p.step(0);
    this.wet.push(p);
    if (!took) return;
    s.last = p;
    s.next = null;
  }
  /** It took: it is pressed, rocked once from side to side, and comes off with one edge first. */
  leave(s, n, askew) {
    s.mode = 'up';
    const from = [...s.at];
    const press = this.calm ? 0.05 : 0.17;
    this.run(s, press, (k) => {
      s.turn = [0, 0.055 * Math.sin(k * 2 * Math.PI) * (1 - k * 0.4), askew];
      s.at[2] = -0.1 + 0.06 * k;
    }, () => {
      this.o.after?.(n, true);
      this.run(s, this.calm ? 0.05 : 0.2, (k) => {
        const e = both(k);
        s.turn = [-0.34 * Math.sin(Math.min(1, k * 1.25) * Math.PI * 0.8), 0, askew * (1 - e)];
        s.at = [from[0], from[1], 3.4 * k * k];
      }, () => {
        this.back(s);
        s.next = this.inked(s);
      });
    });
  }
  /** It did not: the clause was kept, and a kept clause is elastic. Once over its own head, and home. */
  thrown(s, n) {
    s.mode = 'thrown';
    this.o.after?.(n, false);
    if (this.calm) return this.back(s);
    const from = [...s.at];
    const [x, y] = s.at0;
    const secs = 0.74;
    const high = 10.5;
    const way = this.die() < 0.5 ? 1 : -1;
    this.run(s, secs, (k) => {
      const z = 4 * high * k * (1 - k);
      s.at = [from[0] + (x - from[0]) * k, from[1] + (y - from[1]) * k, z + s.floor * k];
      s.turn = [-2 * Math.PI * both(clamp(k * 1.06)), way * 0.5 * Math.sin(k * Math.PI), s.turn[2] * 0.9];
    }, () => {
      this.play('mug', 0.4, 1.25);
      this.o.jolt?.(x * this.k, y * this.k, 0.16);
      this.run(s, 0.42, (k) => {
        s.turn = [0.17 * Math.sin(k * 19) * (1 - k) ** 2, 0.12 * Math.sin(k * 23) * (1 - k) ** 2, 0];
        s.at = [x, y, s.floor + 0.9 * Math.abs(Math.sin(k * 7)) * (1 - k) ** 2.4];
      }, () => {
        s.mode = 'rest';
        s.turn = [0, 0, 0];
        s.at = [x, y, s.floor];
      });
    });
  }

  /** It has been stamped before anybody looked: only the print is there, and it is dry. */
  printed(n) {
    const s = this.for(n) ?? this.all[0];
    const t = this.usual(s, n);
    if (!t) return;
    this.print(s, t, 0.012, true);
    this.wet.pop().dry();
    s.next = this.inked(s);
    this.stop(true);
  }

  // ------------------------------------------------------------ Time

  run(s, secs, f, then) {
    s.act = { t: 0, secs: Math.max(0.001, secs), f, then };
  }
  /** Through the air to somewhere else, in a small arc, leaning into the turn. */
  fly(s, to, secs, arc, then) {
    const from = [...s.at];
    const tip = [...s.turn];
    const lean = clamp((to[0] - from[0]) * 0.012, -0.22, 0.22);
    this.run(s, secs, (k) => {
      const e = both(k);
      s.at = from.map((v, i) => v + (to[i] - v) * e);
      s.at[2] += arc * Math.sin(k * Math.PI);
      s.turn = [tip[0] * (1 - e) - 0.05 * Math.sin(k * Math.PI), tip[1] * (1 - e) + lean * Math.sin(k * 2 * Math.PI), tip[2] * (1 - e)];
    }, then);
  }
  step(dt) {
    this.calm = calm.matches || this.ui.app.settings.still;
    this.wet = this.wet.filter((p) => p.step(dt));
    // Sixty thousandths of a second in which nothing moves. That is where the weight is.
    if (this.still > 0) {
      this.still -= dt;
      if (this.still > 0) return;
      dt = -this.still;
    }
    if (this.wait) {
      const go = this.wait;
      this.wait = null;
      go();
    }
    for (const s of this.all) {
      if (s.burst > 0) s.burst -= dt;
      if (s.act) {
        const a = s.act;
        a.t += dt;
        a.f(Math.min(1, a.t / a.secs));
        if (a.t >= a.secs) {
          if (s.act === a) s.act = null;
          a.then?.();
        }
      } else if (s.mode === 'hang') {
        s.bob = (s.bob ?? 0) + dt;
        if (!this.calm) s.at[2] = HANG + 0.13 * Math.sin(s.bob * 3.1);
      } else if ((s.mode === 'drag' || s.mode === 'hand') && this.at) this.follow(s, dt);
      this.show(s);
    }
  }
  /** It is heavy: it comes after the hand, and hangs back from it. */
  follow(s, dt) {
    const [x, y] = this.at;
    const k = 1 - Math.exp(-dt * (this.calm ? 200 : 22));
    const [dx, dy] = [(x - s.at[0]) * k, (y - s.at[1]) * k];
    s.at = [s.at[0] + dx, s.at[1] + dy, s.at[2] + (HANG - s.at[2]) * (1 - Math.exp(-dt * 14))];
    const v = dt > 0 && !this.calm ? [dx / dt, dy / dt] : [0, 0];
    const e = 1 - Math.exp(-dt * 12);
    s.turn[0] += (clamp(v[1] * 0.006, -0.42, 0.42) - s.turn[0]) * e;
    s.turn[1] += (clamp(v[0] * -0.006, -0.42, 0.42) - s.turn[1]) * e;
    this.mean(s, this.target(s, s.at[0], s.at[1], true));
  }

  // ------------------------------------------------------------ How it looks

  show(s) {
    const { at, turn, canvas } = s;
    const px = this.rem;
    canvas.style.transform = `translate(${((at[0] - X) * px).toFixed(1)}px, ${((at[1] - Y) * px).toFixed(1)}px)`;
    canvas.classList.toggle('low', s.mode === 'rest');
    const key = [at[2], ...turn, s.burst > 0, px].map((v) => +(+v).toFixed(3)).join();
    if (key === s.drawn) return;
    s.drawn = key;
    const q = px * Math.min(devicePixelRatio || 1, 2);
    const [w, h] = [Math.round(W * q), Math.round(H * q)];
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    const g = canvas.getContext('2d');
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.clearRect(0, 0, w, h);
    g.setTransform(q, 0, 0, q, X * q, Y * q);
    // Thrown, it turns round its own middle and not round its foot.
    const p = { at: [0, 0, at[2]], turn };
    if (s.mode === 'thrown') {
      const [a, b] = turn;
      const [y, z] = [Math.sin(a) * HEART * Math.cos(b), HEART - Math.cos(a) * Math.cos(b) * HEART];
      p.at = [-Math.sin(b) * HEART, y, at[2] + z];
    }
    const floor = s.mode === 'rest' ? s.floor : 0;
    const high = Math.max(0, p.at[2] - floor);
    dim(g, shadow(s.thing, { ...p, floor }), { a: (floor ? 0.26 : 0.4) / (1 + high * 0.09), soft: (floor ? 0.36 : 0.1) + high * 0.085 });
    if (s.burst > 0) this.burst(g, s);
    draw(g, s.thing, p);
  }
  /** What a manga does when something heavy comes down: ink runs away from it on all sides. */
  burst(g, s) {
    const die = luck(s.seed);
    const [a, b] = [s.wide / 2 + 0.5, HIGH / 2 + 0.5];
    g.fillStyle = 'rgb(20 21 31 / .88)';
    const n = 26;
    for (let i = 0; i < n; i++) {
      const t = ((i + die() * 0.7) / n) * 2 * Math.PI;
      const [c, d] = [Math.cos(t), Math.sin(t)];
      const r = 1 / Math.max(Math.abs(c) / a, Math.abs(d) / b);
      const from = r + 0.45 + die() * 0.5;
      const to = from + (0.7 + 2.5 * die() ** 1.6) * (0.7 + 0.5 * Math.abs(c));
      const w = 0.05 + 0.1 * die();
      g.beginPath();
      g.moveTo(c * from - d * w, d * from + c * w);
      g.lineTo(c * to, d * to);
      g.lineTo(c * from + d * w, d * from - c * w);
      g.fill();
    }
  }

  // ------------------------------------------------------------ Hands

  listen() {
    const { box } = this;
    /** Where the foot is while a finger or the mouse has hold of it: below the mouse, and above a finger. */
    const foot = (e) => [e.clientX / this.rem + (this.grab?.[0] ?? 0), e.clientY / this.rem + (this.grab?.[1] ?? 0)];
    const put = (s) => {
      if (s.mode !== 'drag' && s.mode !== 'hand') return;
      this.follow(s, 1);
      if (!this.over || !this.strike()) this.back(s);
    };
    for (const s of this.all) {
      const { grip } = s;
      grip.addEventListener('pointerdown', (e) => {
        if (this.off || this.busy || e.button > 0) return;
        e.preventDefault();
        if (this.held === s && s.mode === 'hand') return;
        grip.setPointerCapture?.(e.pointerId);
        const [x, y] = [e.clientX / this.rem, e.clientY / this.rem];
        this.finger = e.pointerType !== 'mouse';
        // Taken anywhere, it soon hangs where one can see what it will hit.
        this.grab = [s.at[0] - x, s.at[1] - y];
        this.from = [x, y, e.pointerId];
        if (this.held && this.held !== s) this.back(this.held, true);
        this.held = s;
        s.act = null;
        s.mode = 'drag';
        this.at = foot(e);
        this.moved = false;
        this.play('pick', 0.5);
        box.classList.add('holds');
      });
      grip.addEventListener('pointermove', (e) => {
        if (s.mode !== 'drag' || this.held !== s) return;
        const far = Math.hypot(e.clientX / this.rem - this.from[0], e.clientY / this.rem - this.from[1]);
        if (far > 0.5) this.moved = true;
        const k = clamp(far / 6);
        const goal = this.finger ? [0, -4.6] : [0, 3.4];
        this.grab = this.grab.map((v, i) => v + (goal[i] - v) * k * 0.22);
        this.at = foot(e);
      });
      const up = (e) => {
        if (s.mode !== 'drag' || this.held !== s) return;
        box.classList.remove('holds');
        if (this.moved) {
          if (e.type === 'pointercancel') this.back(s);
          else put(s);
          return;
        }
        // Only clicked: the mouse takes it along, a finger is told where it would go.
        if (this.finger) {
          if (s.n === 0) {
            s.mode = 'rest';
            this.held = null;
            this.hang(0);
          } else this.back(s);
          return;
        }
        s.mode = 'hand';
        this.grab = [0, 3.4];
        box.classList.add('holds');
      };
      grip.addEventListener('pointerup', up);
      grip.addEventListener('pointercancel', up);
      // Enter on it. A click of the mouse has been dealt with already.
      grip.addEventListener('click', (e) => {
        if (e.detail === 0 && s.n !== undefined) this.press(s.n);
      });
    }
    // In one's hand without a button held: it follows, and the next click lets it go.
    this.el.addEventListener('pointermove', (e) => {
      if (this.held?.mode === 'hand') this.at = foot(e);
    });
    this.el.addEventListener(
      'pointerdown',
      (e) => {
        const s = this.held;
        if (s?.mode !== 'hand') return;
        e.preventDefault();
        e.stopPropagation();
        this.at = foot(e);
        box.classList.remove('holds');
        this.quiet = performance.now();
        if (e.button > 0) this.back(s);
        else put(s);
      },
      true
    );
    // The click that belongs to it must not mean anything else.
    this.el.addEventListener(
      'click',
      (e) => {
        if (performance.now() - (this.quiet ?? -1e9) > 450) return;
        this.quiet = -1e9;
        e.preventDefault();
        e.stopPropagation();
      },
      true
    );
  }
  /** `on`: the clause that has the cursor, if one of them has it. */
  key(e, act, on = null) {
    if (e.repeat) return false;
    const digit = /^(?:Digit|Numpad)([0-9])$/.exec(e.code)?.[1];
    if (digit !== undefined) {
      if (this.busy) return true;
      if (!this.press(+digit)) this.play('deny', 0.4);
      return true;
    }
    if (e.code === 'Escape' && this.held && !this.busy) {
      this.back();
      return true;
    }
    if (act === 'call') {
      if (this.busy || this.off) return true;
      if (this.held && this.over) this.strike();
      // Straight onto the clause one is looking at.
      else if (on === null || !this.hang(on, () => this.strike())) this.play('deny', 0.4);
      return true;
    }
    return false;
  }
}
