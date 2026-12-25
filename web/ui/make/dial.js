// Two wheels, for a phone on its side: under the left thumb turn the rows, under the right one whatever they have to offer. Their hubs lie
// outside of the picture, so that all one sees is the rim, and the middle stays free for whoever is being made. What stands at the
// mark is worn at once. The same wheels serve the badge by day and the avatar by night.
import { icon } from '../../icons.js';
import { attr, calm, clamp, esc, make } from '../../parts.js';
import { sheetlet, sit } from './mirror.js';
import { sign } from './signs.js';
import { shotOf } from './sitter.js';

/** One wheel. `side` is 1 on the right and -1 on the left; `pick(i)` is called while something passes the mark. */
class Wheel {
  constructor(side, { sound, pick, tap }) {
    Object.assign(this, { side, sound, pick, tap, at: 0, to: 0, items: [], want: null });
    this.el = make(`wheel ${side > 0 ? 'right' : 'left'}`, '<i class="rim"></i><div class="spokes"></div><i class="point"></i>');
    this.box = this.el.children[1];
    const down = { id: null };
    this.el.addEventListener('pointerdown', (e) => {
      if (down.id !== null) return;
      Object.assign(down, { id: e.pointerId, y: e.clientY, t: performance.now(), v: 0, far: 0, on: e.target.closest('[data-i]') });
      this.el.setPointerCapture(e.pointerId);
      cancelAnimationFrame(this.run);
    });
    this.el.addEventListener('pointermove', (e) => {
      if (e.pointerId !== down.id) return;
      const dy = e.clientY - down.y;
      const now = performance.now();
      down.far += Math.abs(dy);
      down.v = down.v * 0.6 + (dy / Math.max(1, now - down.t)) * 0.4;
      [down.y, down.t] = [e.clientY, now];
      this.turn(this.at - dy / this.gap);
    });
    for (const t of ['pointerup', 'pointercancel'])
      this.el.addEventListener(t, (e) => {
        if (e.pointerId !== down.id) return;
        down.id = null;
        // A tap goes to what lies under it, and on what stands at the mark already it means yes.
        if (down.far < 8 && down.on) {
          const i = +down.on.dataset.i;
          return i === Math.round(this.at) ? this.tap?.(i) : this.go(i);
        }
        const still = performance.now() - down.t > 80;
        this.go(Math.round(this.at - (still ? 0 : (down.v * 170) / this.gap)));
      });
  }
  /** `items` are pieces of the page; `gap` is how far they stand apart along the rim, `r` the radius, in pixels; `grow` how much larger the one at the mark is. */
  fill(items, at, { r, gap, grow = 0.32 }) {
    Object.assign(this, { r, gap, grow, items });
    this.el.style.setProperty('--r', `${r}px`);
    this.box.innerHTML = items.map((x, i) => `<div class="spoke ${x.cls ?? ''}" data-i="${i}">${x.html}</div>`).join('');
    this.at = this.to = at;
    this.lay();
  }
  lay() {
    const a = this.gap / this.r;
    [...this.box.children].forEach((e, i) => {
      const w = (i - this.at) * a;
      const near = Math.abs(i - this.at);
      const on = Math.abs(w) < 1.25;
      e.hidden = !on;
      if (!on) return;
      const [x, y] = [-Math.cos(w) * this.r * this.side, Math.sin(w) * this.r];
      const s = 1 + this.grow * Math.max(0, 1 - near);
      e.style.transform = `translate(${x.toFixed(1)}px, ${y.toFixed(1)}px) translate(-50%, -50%) scale(${s.toFixed(3)})`;
      // They go out before they get to the edge of the glass, where something else stands.
      e.style.opacity = clamp(1.5 - (Math.abs(y) / innerHeight) * 3.4, 0, 1).toFixed(2);
      e.classList.toggle('sel', near < 0.5);
    });
  }
  turn(at) {
    const n = this.items.length;
    // Past the ends it gives a little and does not go on.
    if (at < 0) at *= 0.35;
    if (at > n - 1) at = n - 1 + (at - n + 1) * 0.35;
    const was = clamp(Math.round(this.at), 0, n - 1);
    this.at = at;
    this.lay();
    const now = clamp(Math.round(at), 0, n - 1);
    if (now === was) return;
    this.sound('point', 0.35);
    navigator.vibrate?.(5);
    this.soon(now);
  }
  /** Not more than eight times a second: whoever spins the wheel does not want to be all of them. */
  soon(i) {
    this.want = i;
    this.timer ??= setTimeout(() => {
      this.timer = null;
      const w = this.want;
      this.want = null;
      if (w !== null) this.pick(w);
    }, 120);
  }
  go(to) {
    to = clamp(to, 0, this.items.length - 1);
    cancelAnimationFrame(this.run);
    if (calm.matches) return this.turn(to);
    const from = this.at;
    const t0 = performance.now();
    const long = 160 + Math.min(260, Math.abs(to - from) * 45);
    const step = (t) => {
      const k = clamp((t - t0) / long);
      this.turn(from + (to - from) * (1 - (1 - k) ** 3));
      if (k < 1) this.run = requestAnimationFrame(step);
    };
    this.run = requestAnimationFrame(step);
  }
}

/** Both of them, and what stands beside them. `more` are further buttons for the row below. */
export function dials(m, el, { sound, back = '#ece9e2', more = '' }) {
  const box = make('dials', `<button class="tell" tabindex="-1" aria-label="The next page"><small><span></span>${icon('arrow')}</small><h2></h2></button><header class="told"><small></small><h2></h2></header><nav class="own">${[['undo', 'Undo'], ['dice', 'Dice for this page'], ['keep', '']].map(([k, t]) => `<button data-dial="${k}" aria-label="${t}">${k === 'keep' ? icon('unlock') : sign(k)}</button>`).join('')}${more}</nav>`);
  el.append(box);
  const [tell, told, own] = box.children;
  let k = null;
  let list = [];
  let on = false;
  const take = (i) => {
    if (list[i] === k) return;
    k = list[i];
    const r = m.rows.get(k);
    if (r.shot !== m.state.shot) m.ask(`shot ${r.shot}`);
    fill();
  };
  const left = new Wheel(-1, { sound, pick: take });
  const right = new Wheel(1, { sound, pick: (i) => m.set(k, i) });
  box.prepend(left.el, right.el);
  const size = () => {
    const h = innerHeight;
    return { r: h * 0.62, gap: Math.max(52, h * 0.165) };
  };
  const words = () => {
    const r = m.rows.get(k);
    tell.querySelector('span').textContent = m.pageOf(k).name;
    tell.children[1].textContent = r.t;
    told.children[0].textContent = r.slide ? `${r.slide[0]} \u2013 ${r.slide[1]}` : `${r.at + 1} of ${m.count(k)}`;
    told.children[1].textContent = m.word(k);
    const kept = m.pageOf(k).kept;
    own.querySelector('[data-dial="keep"]').innerHTML = icon(kept ? 'lock' : 'unlock');
    own.querySelector('[data-dial="keep"]').setAttribute('aria-label', kept ? 'Dice may change this page again' : 'Dice leave this page alone');
    own.querySelector('[data-dial="undo"]').disabled = !m.state.undo;
    own.querySelector('[data-dial="dice"]').disabled = kept;
  };
  const fill = () => {
    const r = m.rows.get(k);
    const { r: rad, gap } = size();
    const items = r.tiles
      ? r.tiles.map((t) => ({ html: `<span class="tile" role="img" aria-label="${attr(t)}">${sheetlet(4.9, 5.1)}</span>` }))
      : r.swatch
        ? r.swatch.map(([n, a, b]) => ({ html: `<span class="sample ${/^skin/.test(k) ? 'ball' : /^hair/.test(k) ? 'lock' : /^iris/.test(k) ? 'iris' : /^dye/.test(k) ? 'cloth' : 'dab'}" style="--a:${a};--b:${b}" role="img" aria-label="${attr(n)}"><b></b></span>` }))
        : Array.from({ length: r.slide[2] }, (_, i) => ({ cls: 'notch', html: `<b>${i + 1}</b>` }));
    // Pictures stand a little further apart than drops of paint.
    right.fill(items, r.at, r.tiles ? { r: rad, gap: Math.max(gap, parseFloat(getComputedStyle(document.documentElement).fontSize) * 6.2), grow: 0.2 } : { r: rad, gap: gap * 0.86 });
    right.el.classList.toggle('slides', !!r.slide);
    faces();
    words();
  };
  const faces = () => {
    const r = m.rows.get(k);
    if (!r.tiles) return;
    const near = (i) => Math.abs(i - right.at);
    const cs = [...right.box.querySelectorAll('canvas')].map((c, i) => [c, i]).sort((a, b) => near(a[1]) - near(b[1]));
    for (const [c, i] of cs) sit(c, { ...m.look, [k]: r.tiles[i], ...(k === 'face' ? { eyes: undefined } : {}) }, shotOf(k), { back });
  };
  // Fifty rows are a long way for one thumb.
  tell.addEventListener('click', () => {
    const here = m.pageOf(k).name;
    const from = list.indexOf(k);
    const next = list.findIndex((x, i) => i > from && m.pageOf(x).name !== here);
    sound('paper', 0.4);
    left.go(Math.max(0, next));
  });
  own.addEventListener('click', (e) => {
    const b = e.target.closest('[data-dial]');
    if (!b) return;
    sound('pick', 0.4);
    const page = m.pageOf(k).name;
    m.ask({ undo: 'undo', dice: `dice ${page}`, keep: `keep ${page}` }[b.dataset.dial]);
  });
  return {
    /** Are they what one plays with? Only where there is no room for a sheet. */
    draw(want) {
      on = want && document.body.classList.contains('low');
      el.classList.toggle('dialled', on);
      box.inert = !on;
      if (!on) return false;
      list = [...m.rows.keys()];
      k = list.includes(k) ? k : list[0];
      let was = '';
      left.fill(list.map((x) => { const p = m.pageOf(x).name; const first = p !== was; was = p; return { cls: first ? 'first' : '', html: `${first ? `<small>${esc(p)}</small>` : ''}<span>${esc(m.rows.get(x).t)}</span>` }; }), list.indexOf(k), { ...size(), gap: Math.max(38, innerHeight * 0.115) });
      fill();
      return true;
    },
    /** The core has said something new. */
    renew() {
      if (!on) return;
      const at = m.rows.get(k).at;
      if (Math.round(right.at) !== at && right.want === null) right.go(at);
      faces();
      words();
    },
    get on() { return on; },
  };
}
