// Whatever teaches, pays or is worth a remark waits until nobody is after us. Then it comes as cards in the
// lower right corner, one after another, while one walks on. In a fight nobody reads.
import { slab } from './crack.js';
import { icon } from './icons.js';
import { word } from './letters.js';
import { away, esc, make, rich } from './parts.js';

/** How long each kind stays, in seconds: three words are read sooner than fourteen. */
const SECS = { level: 1.4, thing: 1.7, rule: 3.6 };
/** How quiet it has to have been before the first one comes. */
const PEACE = 0.9;

export class Cards {
  constructor(app) {
    this.app = app;
    this.el = make('');
    this.el.id = 'cards';
    this.el.setAttribute('aria-live', 'polite');
    this.clear();
  }
  clear() {
    this.queue = [];
    this.now = null;
    this.left = 0;
    this.peace = 0;
    this.n = 0;
    this.el.replaceChildren();
  }
  /** `id`: the same thing again only counts up. */
  push(k, { t = '', x = '', pic = '', n = 1, id = `${k} ${t}`, unit = '' }) {
    const twin = this.queue.find((c) => c.id === id);
    if (twin) return void Object.assign(twin, { n: twin.n + n, t: t || twin.t, x: x || twin.x });
    this.queue.push({ k, t, x, pic, n, id, unit });
    // Nobody wants to hear all of it afterwards.
    while (this.queue.length > 7) this.queue.splice(this.queue.findIndex((c) => c.k !== 'rule') || 0, 1);
  }
  draw(c) {
    const title = c.unit ? `${c.n} ${c.unit}` : c.n > 1 ? `${c.t} \u00d7${c.n}` : c.t;
    if (c.k === 'level') return `<div class="big">${word(title)}</div>${c.x ? `<p>${rich(c.x)}</p>` : ''}`;
    if (c.k === 'rule') return `<h3>${esc(title)}</h3><p>${rich(c.x)}</p>`;
    return `<span class="pic">${icon(c.pic || c.k)}</span><div><h3>${esc(title)}</h3>${c.x ? `<p>${rich(c.x)}</p>` : ''}</div>`;
  }
  step(h, dt, quiet) {
    const calm = !quiet && !h.danger && !h.boss && (h.m === 'play' || h.m === 'walk');
    this.peace = calm ? this.peace + dt : 0;
    if (this.now) {
      this.left -= dt;
      // Somebody has jumped out of the grass: it can wait, and it comes again if it had hardly been there.
      if (h.danger || h.boss || this.left <= 0) {
        if (this.left > 1 && this.now.k === 'rule') this.queue.unshift(this.now);
        away(this.el.firstElementChild, 260);
        this.now = null;
        this.left = 0.25;
      }
      return;
    }
    if (this.left > 0) return void (this.left -= dt);
    if (!this.queue.length || this.peace < PEACE) return;
    const c = (this.now = this.queue.shift());
    this.left = SECS[c.k] ?? 1.5 + (c.t.length + c.x.length) * 0.032;
    // By day it is a typed label, by night a splinter of the glass; which of them is a matter of style sheets.
    const el = make(`card k-${c.k}`, `${slab(20 + (this.n++ % 7), 93, 87, { twigs: 1 })}<div class="in">${this.draw(c)}</div>`);
    this.el.replaceChildren(el);
    this.app.sound.play(this.app.skin === 'day' ? 'paper' : 'glint_soft', 0.45);
  }
}
