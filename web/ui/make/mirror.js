// What both mirrors have in common: the badge by day (ui/badge.js) and the avatar by night (ui/make.js). Here is the talk with the
// core, the pictures on the tiles, and what a hand can do to whoever stands in the middle. What it looks like is up to them.
//
// Everything goes through `make …`, as in docs/PROTOCOL.md. Every answer is the whole state again, so nothing is kept twice.
// Four things are asked for beyond that, and none is needed for it to work:
//
//   make sheet 0..4     the camera goes round behind the hanging sheet of this step, 0.4 s, and comes round it again, 0.25 s.
//                       0 discipline, 1 origin, 2 looks, 3 handle, 4 receipt (the figure alone, 88 percent of the height)
//   make relatives      besides `codes` also `looks`: six objects of row and number, `{"face":3,"nose":2,…}`. Without them there are
//                       no pictures of relatives, and they are called by their codes
//   make set k n        the same row twice in a row is one step for `undo`, or a slide would take nine
//   make done           on the badge this is the shutter: the camera goes to the face, everything else turns white, `shutter` is sent,
//                       and the window stays until `badge done`. If it is taken away earlier, it goes on by itself
import { attr, clamp, esc, make } from '../../parts.js';
import { look, lookAt, portrait, shotOf } from './sitter.js';

/** How many photographs of oneself the strip keeps. */
const STRIP = 24;

export class Mirror {
  constructor(ui, slot) {
    Object.assign(this, { ui, slot, state: null, been: [], heard: new Set() });
    this.ask(`open ${slot}`);
  }
  /** Says it to the core. Whatever comes back as a state is the state from now on. */
  ask(line) {
    const a = this.ui.ask(`make ${line}`);
    if (a?.pages) this.take(a);
    return a;
  }
  take(s) {
    const was = this.state;
    this.state = s;
    this.rows = new Map(s.pages.flatMap((p) => p.rows.map((r) => [r.k, r])));
    this.look = look(s.pages);
    this.at = Object.fromEntries([...this.rows].map(([k, r]) => [k, r.at]));
    const key = JSON.stringify(this.at);
    if (key !== this.key) {
      this.key = key;
      this.been = [...this.been.filter((b) => b.key !== key), { key, code: s.code, look: this.look }].slice(-STRIP);
    }
    for (const f of this.heard) f(s, was);
  }
  /** Calls `f` whenever something is different. */
  hear(f) {
    this.heard.add(f);
  }
  page(name) {
    return this.state.pages.find((p) => p.name === name);
  }
  pageOf(k) {
    return this.state.pages.find((p) => p.rows.some((r) => r.k === k));
  }
  count(k) {
    const r = this.rows.get(k);
    return (r.tiles ?? r.swatch)?.length ?? r.slide[2];
  }
  set(k, v) {
    v = clamp(v, 0, this.count(k) - 1);
    if (this.rows.get(k).at !== v) this.ask(`set ${k} ${v}`);
  }
  /** One further, and round again at the end. A slide has two ends. */
  turn(k, by) {
    const [r, n] = [this.rows.get(k), this.count(k)];
    this.set(k, r.slide ? clamp(r.at + by, 0, n - 1) : (r.at + by + n) % n);
  }
  /** What a row says in words: for whoever cannot see it, and for whoever likes words. */
  word(k, at = this.rows.get(k).at) {
    const r = this.rows.get(k);
    if (r.tiles) return r.tiles[at];
    if (r.swatch) return r.swatch[at][0];
    const [a, b, n] = r.slide;
    const x = at / (n - 1);
    return x === 0.5 ? 'as it is' : x === 0 || x === 1 ? `${x ? b : a}` : `${Math.abs(x - 0.5) < 0.26 ? 'a little ' : ''}${x < 0.5 ? a : b}`;
  }
  relatives() {
    const r = this.ui.ask('make relatives');
    return (r?.codes ?? []).map((code, i) => ({ code, look: r.looks?.[i] ? lookAt(this.state.pages, r.looks[i]) : null }));
  }
}

// ------------------------------------------------------------ Pictures

const todo = new Map();
let busy = 0;
/** Draws a picture soon: a few of them each frame, so that a press is answered before all of them are there. */
export function later(canvas, draw) {
  todo.set(canvas, draw);
  if (!busy) busy = requestAnimationFrame(work);
}
function work() {
  const until = performance.now() + 9;
  for (const [c, draw] of todo) {
    todo.delete(c);
    if (c.isConnected) draw(c);
    if (performance.now() > until) break;
  }
  busy = todo.size ? requestAnimationFrame(work) : 0;
}
/** A canvas for a portrait, `w` by `h` rem. */
export const sheetlet = (w, h, cls = '') => {
  const u = parseFloat(getComputedStyle(document.documentElement).fontSize) * Math.min(2, devicePixelRatio || 1);
  return `<canvas class="${cls}" width="${Math.round(w * u)}" height="${Math.round(h * u)}" style="width:${w}rem;height:${h}rem" aria-hidden="true"></canvas>`;
};
/** Draws somebody onto it. */
export const sit = (canvas, l, shot, more) => canvas && later(canvas, () => portrait(canvas, l, shot, more));

// ------------------------------------------------------------ Rows

/** The shape of a sample says what it is a sample of: a drop of paint, a lock of hair, an eye, a piece of cloth. */
const SAMPLE = (k) => (/^skin/.test(k) ? 'ball' : /^hair/.test(k) ? 'lock' : /^iris/.test(k) ? 'iris' : /^dye/.test(k) ? 'cloth' : 'dab');

/**
 * The things of a row, to be put wherever they belong. Tiles are `w` by `h` rem. Buttons carry `data-k` and `data-v`; moving the
 * cursor onto one with the keys takes it at once (`data-pick`, see ui.js).
 */
export function options(m, k, { w = 5.4, h = 5.6 } = {}) {
  const r = m.rows.get(k);
  const has = (i) => (i === r.at ? ' sel' : '');
  if (r.tiles)
    return r.tiles.map((t, i) => `<button class="tile${has(i)}" data-pick data-k="${attr(k)}" data-v="${i}" aria-label="${attr(t)}" aria-pressed="${i === r.at}">${sheetlet(w, h)}<i class="mark"></i></button>`).join('');
  if (r.swatch) return r.swatch.map(([n, a, b], i) => `<button class="sample ${SAMPLE(k)}${has(i)}" data-pick data-k="${attr(k)}" data-v="${i}" style="--a:${a};--b:${b}" aria-label="${attr(n)}" aria-pressed="${i === r.at}"><b></b><i class="mark"></i></button>`).join('');
  const [a, b, n] = r.slide;
  return `<div class="rule" tabindex="0" role="slider" data-slide="${attr(k)}" aria-label="${attr(r.t)}" aria-valuemin="0" aria-valuemax="${n - 1}" aria-valuenow="${r.at}" aria-valuetext="${attr(m.word(k))}" style="--n:${n - 1};--v:${r.at}">
    <span class="end" data-end="-1">${sheetlet(2.7, 2.7)}<em>${esc(a)}</em></span><span class="way"><b class="what">${esc(r.t)}</b><span class="ticks">${Array.from({ length: n }, () => '<i></i>').join('')}<b class="knob"></b></span></span><span class="end" data-end="1">${sheetlet(2.7, 2.7)}<em>${esc(b)}</em></span></div>`;
}
/** Fills in the pictures of a row: one's own head, with this one thing changed. `el` is whatever holds what `options` gave. */
export function pictures(m, el, k, back) {
  const r = m.rows.get(k);
  const shot = shotOf(k);
  if (r.tiles)
    for (const b of el.querySelectorAll(`.tile[data-k="${CSS.escape(k)}"]`)) {
      const v = +b.dataset.v;
      // A whole face is more than a word: what it brings along is only known to the core, so it is drawn from its name.
      const l = { ...m.look, [k]: r.tiles[v], ...(k === 'face' ? { eyes: undefined } : {}) };
      sit(b.firstElementChild, l, shot, { back });
    }
  if (r.slide) {
    const e = el.querySelector(`[data-slide="${CSS.escape(k)}"]`);
    e?.querySelectorAll('canvas').forEach((c, i) => sit(c, { ...m.look, [k]: i ? 1 : -1 }, shot === 'back' ? 'head' : shot, { back }));
  }
}
/** Marks what is chosen now, without drawing anything again. */
export function marked(m, el) {
  for (const b of el.querySelectorAll('[data-v]')) {
    const on = m.rows.get(b.dataset.k)?.at === +b.dataset.v;
    if (b.classList.contains('sel') !== on) {
      b.classList.toggle('sel', on);
      b.setAttribute('aria-pressed', on);
    }
  }
  for (const e of el.querySelectorAll('[data-slide]')) {
    const k = e.dataset.slide;
    const at = m.rows.get(k).at;
    e.style.setProperty('--v', at);
    e.setAttribute('aria-valuenow', at);
    e.setAttribute('aria-valuetext', m.word(k));
  }
}

/** Everything that can be done to rows with the mouse and with fingers, for as long as `el` exists. */
export function handle(m, el, { sound }) {
  el.addEventListener('click', (e) => {
    const b = e.target.closest('[data-v]');
    if (!b) return;
    if (+b.dataset.v !== m.rows.get(b.dataset.k).at) sound('pick', 0.5);
    b.focus({ preventScroll: true });
    m.set(b.dataset.k, +b.dataset.v);
  });
  let held = null;
  const slide = (e) => {
    const way = held.querySelector('.ticks').getBoundingClientRect();
    const n = m.count(held.dataset.slide) - 1;
    const v = clamp(Math.round(((e.clientX - way.left) / way.width) * n), 0, n);
    if (v === m.rows.get(held.dataset.slide).at) return;
    sound('point', 0.4);
    m.set(held.dataset.slide, v);
  };
  el.addEventListener('pointerdown', (e) => {
    const s = e.target.closest('[data-slide]');
    if (!s || e.button) return;
    s.focus({ preventScroll: true });
    const end = e.target.closest('[data-end]');
    if (end) return void (sound('point', 0.4), m.turn(s.dataset.slide, +end.dataset.end));
    held = s;
    s.setPointerCapture(e.pointerId);
    slide(e);
  });
  el.addEventListener('pointermove', (e) => held && slide(e));
  for (const t of ['pointerup', 'pointercancel']) el.addEventListener(t, () => (held = null));
}

// ------------------------------------------------------------ Whoever stands in the middle

/**
 * Turns and brings closer whoever stands in the middle: with the mouse, two fingers, and the right stick. `el` is the part of the window
 * that belongs to the figure.
 */
export function stage(m, el) {
  const down = new Map();
  let [turned, zoomed, wheel] = [0, 0, 0];
  const spin = (by) => {
    turned += by;
    if (Math.abs(turned) < 0.012) return;
    m.ui.ask(`make spin ${turned.toFixed(3)}`);
    turned = 0;
  };
  const zoom = (by) => {
    zoomed += by;
    if (Math.abs(zoomed) < 0.12) return;
    m.ui.ask(`make zoom ${zoomed.toFixed(2)}`);
    zoomed = 0;
  };
  el.addEventListener('pointerdown', (e) => {
    if (e.button) return;
    down.set(e.pointerId, [e.clientX, e.clientY]);
    el.setPointerCapture(e.pointerId);
    el.classList.add('held');
  });
  el.addEventListener('pointermove', (e) => {
    const p = down.get(e.pointerId);
    if (!p) return;
    const other = [...down].find(([id]) => id !== e.pointerId)?.[1];
    if (other) {
      const [was, now] = [Math.hypot(p[0] - other[0], p[1] - other[1]), Math.hypot(e.clientX - other[0], e.clientY - other[1])];
      zoom((was - now) / 60);
    } else spin(((e.clientX - p[0]) / innerHeight) * 3.4);
    [p[0], p[1]] = [e.clientX, e.clientY];
  });
  for (const t of ['pointerup', 'pointercancel'])
    el.addEventListener(t, (e) => {
      down.delete(e.pointerId);
      if (!down.size) el.classList.remove('held');
    });
  el.addEventListener('wheel', (e) => {
    e.preventDefault();
    // A mouse goes in steps, a trackpad in hairs.
    wheel += e.deltaY;
    if (Math.abs(wheel) < 40) return;
    zoom(Math.sign(wheel) * Math.min(1, Math.abs(wheel) / 100));
    wheel = 0;
  }, { passive: false });
  return {
    spin, zoom,
    /** Every frame: the right stick turns and comes closer. */
    step(dt) {
      let pad = null;
      try {
        pad = [...(navigator.getGamepads?.() ?? [])].find((g) => g?.connected && g.mapping === 'standard');
      } catch {
        // Not in this frame.
      }
      if (!pad) return;
      const dead = (v) => (Math.abs(v) < 0.18 ? 0 : v);
      const [x, y] = [dead(pad.axes[2] ?? 0), dead(pad.axes[3] ?? 0)];
      if (x) spin(x * 2.6 * dt);
      if (y) zoom(y * 3 * dt);
    },
  };
}

export { esc, make };
