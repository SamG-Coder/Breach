// Conversations. Everybody speaks out of a frame of their own (see balloon.js), and what one could answer
// stands beside it in pencil. Also a list of everything that has been said lately, for whoever was not listening.
import { fit, frame, shouts, voiceOf } from './balloon.js';
import { hand } from './hand.js';
import { icon } from './icons.js';
import { doing, keyed } from './keys.js';
import { esc, make, replay } from './parts.js';
import { loop, tape } from './paper.js';

const KEPT = 60;

/** Letters `from` to `to` of a line. Words between asterisks lean, also while only half of one is there. */
function part(all, from, to) {
  let lean = all.slice(0, from).filter((c) => c === '*').length % 2 > 0;
  let out = lean ? '<em>' : '';
  for (const c of all.slice(from, to)) {
    if (c !== '*') out += esc(c);
    else out += (lean = !lean) ? '<em>' : '</em>';
  }
  return lean ? `${out}</em>` : out;
}

export class Talk {
  constructor(app) {
    this.app = app;
    this.el = make('', '<div class="box"><div class="back"></div><div class="name"></div><p></p><div class="more"></div></div><ol></ol>');
    this.el.id = 'talk';
    this.el.hidden = true;
    document.body.append(this.el);
    [this.box, this.back, this.name, this.p, this.ol, this.more] = ['.box', '.back', '.name', 'p', 'ol', '.more'].map((s) => this.el.querySelector(s));
    this.now = null;
    this.sel = 0;
    this.slide = 0;
    /** What was said lately, by whom. */
    this.lines = [];
    this.ol.addEventListener('pointerover', (e) => {
      const li = e.target.closest('li');
      if (li) this.select([...this.ol.children].indexOf(li));
    });
    this.el.addEventListener('click', (e) => {
      e.stopPropagation();
      if (e.target.closest('li')) this.choose(this.sel);
      else this.next();
    });
  }
  clear() {
    this.lines = [];
  }
  /** Writes a line down. The same one twice in a row counts once. */
  note(who, name, text) {
    text = text?.replaceAll('*', '');
    if (!text || this.lines.at(-1)?.text === text) return;
    this.lines.push({ who, name, text });
    if (this.lines.length > KEPT) this.lines.shift();
  }
  draw(h) {
    const t = h.talk;
    const on = t && !t.wait && !h.up;
    if (this.el.hidden === !!on) this.el.hidden = !on;
    const { voice } = this.app.sound;
    if (!on) {
      if (this.now) voice?.hush('talk');
      this.now = null;
      return;
    }
    if (!this.now || this.now.n !== t.n || this.now.t !== t.t) {
      const v = voiceOf(t.k);
      this.el.dataset.who = t.k;
      this.loud = shouts(t.k, t.t);
      this.box.className = `box v-${v}${this.loud ? ' loud' : ''}`;
      this.back.outerHTML = `<div class="back">${frame(v, 5)}${v === 'addie' ? icon('crane') : ''}</div>`;
      this.back = this.box.firstElementChild;
      this.name.innerHTML = t.w ? (this.app.skin === 'day' ? tape(t.w) : `<b class="tag">${esc(t.w)}</b>`) : '';
      this.name.hidden = !t.w;
      // Another person, another frame: it comes in. The same one only goes on talking.
      if (this.now?.k !== t.k) replay(this.el, 'new');
      this.ol.replaceChildren();
      this.picks = '';
      this.sel = 0;
      this.shown = -1;
      this.wrote = null;
      this.note(t.k, t.w, t.t);
      voice?.say(t.t, { who: t.k });
    }
    const upto = t.d ? Infinity : t.c;
    if (this.shown !== upto) {
      this.shown = upto;
      const all = [...keyed(t.t)];
      const n = t.d ? all.length : t.c;
      if (voiceOf(t.k) === 'you') this.scribble(t, n);
      else this.p.innerHTML = `${part(all, 0, n)}<i>${part(all, n)}</i>`;
    }
    // The paper is as large as all of the words will need, from the first letter on.
    const size = `${this.box.offsetWidth}x${this.box.offsetHeight}|${t.at ?? ''}`;
    if (size !== this.size || this.now?.n !== t.n) {
      this.size = size;
      const r = this.box.getBoundingClientRect();
      fit(this.box, { shout: this.loud, to: t.at ?? [r.left + r.width * 0.3, r.top - r.height] });
    }
    const picks = t.d ? (t.p ?? []) : [];
    const key = picks.join('\n');
    if (key !== this.picks) {
      this.picks = key;
      this.ol.innerHTML = picks.map((x, i) => `<li><b>${i + 1}</b><span>${hand(x)}${loop}</span></li>`).join('');
      this.select(0, true);
    }
    this.more.classList.toggle('on', !!t.d && !picks.length);
    this.now = t;
  }
  /** A thought is written down, a word at a time. */
  scribble(t, n) {
    if (this.wrote !== t.n) this.p.innerHTML = hand(t.t.replaceAll('*', ''));
    this.wrote = t.n;
    for (const w of this.p.querySelectorAll('.hw')) w.style.visibility = +w.dataset.at < n ? '' : 'hidden';
  }
  select(i, quiet) {
    const n = this.ol.children.length;
    if (!n) return;
    i = (i + n) % n;
    if (i !== this.sel && !quiet) this.app.sound.play('point', 0.3);
    this.sel = i;
    [...this.ol.children].forEach((li, k) => {
      li.classList.toggle('sel', k === i);
      li.children[1].classList.toggle('sel', k === i);
    });
  }
  choose(i) {
    if (!this.now?.d || !this.now.p || i >= this.now.p.length) return;
    this.note('you', this.app.h.name ?? 'You', this.now.p[i]);
    this.app.sound.play('pick', 0.6);
    this.app.command(`choose ${i}`);
  }
  next() {
    if (!this.now) return;
    if (this.now.d && this.now.p?.length) this.choose(this.sel);
    else this.app.command('next');
  }
  /** Returns whether the key meant something here. */
  key(e) {
    const act = doing(e.code);
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.code] ?? { back: 1, forward: -1 }[act];
    if (step) this.select(this.sel + step);
    else if (/^(Digit|Numpad)[1-4]$/.test(e.code)) this.choose(+e.code.at(-1) - 1);
    else if (['Space', 'Enter', 'NumpadEnter'].includes(e.code) || act === 'jump' || act === 'use') {
      if (!e.repeat) this.next();
    } else return false;
    return true;
  }
  /** With the pointer locked, moving the mouse walks through the answers. */
  mouse(dy) {
    if (!this.ol.children.length) return;
    this.slide += dy;
    while (Math.abs(this.slide) > 42) {
      const n = this.ol.children.length;
      const to = this.sel + Math.sign(this.slide);
      this.slide -= Math.sign(this.slide) * 42;
      if (to >= 0 && to < n) this.select(to);
    }
  }
}
