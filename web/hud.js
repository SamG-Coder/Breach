// Everything that lies over the picture while one plays, and when it may. The core says what there is (see
// docs/PROTOCOL.md); this file decides which half of the week it is, keeps quiet when it should be quiet, and
// hands the rest to those who draw it: night.js, day.js, over.js (whatever moves with the world), loud.js
// (whatever goes across the picture) and cards.js (whatever can wait).
import { fit, frame, shouts, voiceOf } from './balloon.js';
import { Cards } from './cards.js';
import { Day } from './day.js';
import { hand } from './hand.js';
import { icon } from './icons.js';
import { kbd, keyed, onNames, touched } from './keys.js';
import { Loud } from './loud.js';
import { Night } from './night.js';
import { Over } from './over.js';
import { $, attr, away, clamp, ease, esc, lean, make, mark, once, replay, show, vary } from './parts.js';
import { ring } from './ring.js';

/** While the Unmaker passes, these go one after another, in this order. */
const RUBBED = ['names', 'compass', 'lock', 'bars'];

export class Hud {
  constructor(app) {
    this.app = app;
    this.over = new Over(app);
    this.root = make('');
    this.root.id = 'hud';
    this.root.hidden = true;
    this.night = new Night(app);
    this.day = new Day(app);
    this.cards = new Cards(app);
    this.said = make('said');
    this.answers = make('answers');
    this.use = make('', '<span class="key"></span><span class="what"></span>');
    this.use.id = 'use';
    this.root.append(this.night.el, this.day.el, this.said, this.answers, this.use, this.cards.el);
    this.loud = new Loud(app);
    document.body.append(this.root, this.loud.el);
    document.body.insertAdjacentHTML(
      'beforeend',
      `<div id="bars" aria-hidden="true"><i></i><i></i></div><div id="skip" role="button" hidden>${kbd('Space')} skip</div>
       <div id="saved" aria-live="polite"><svg viewBox="0 0 24 24" aria-hidden="true"><path pathLength="1" d="M4 13l5 6L20 5"/></svg>kept</div><div id="fade" aria-hidden="true"></div>`
    );
    onNames(() => this.relabel());
    this.listen();
    this.clear();
    this.resize();
  }

  /** Forgets what was there, before another story begins. */
  clear() {
    this.old = {};
    this.line = null;
    this.rub = null;
    this.answer = null;
    this.fade = -1;
    this.said.replaceChildren();
    this.answers.replaceChildren();
    for (const x of [this.night, this.day, this.cards, this.loud, this.over]) x.clear();
  }

  resize() {
    const u = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
    const [w, h] = [innerWidth / u, innerHeight / u];
    const { classList } = document.body;
    // A phone on its side is wide enough, but not high.
    classList.toggle('low', h < 40);
    classList.toggle('tight', w < 82);
    this.over.resize(u, touched() ? { dial: innerWidth * 0.31, top: u * 5, bottom: u * 5 } : { dial: u * 25, top: u * 6, bottom: u * 9 });
  }
  /** The keys are called something else now. */
  relabel() {
    this.night.relabel();
    this.day.relabel();
    this.loud.relabel();
    this.use.key = undefined;
    this.resize();
  }

  // ------------------------------------------------------------ Things that have happened

  listen() {
    const { app, cards, loud } = this;
    const on = (names, f) => names.split(' ').forEach((n) => app.on(n, f));
    on('card', (e) => cards.push(e.k, { ...e, id: e.k === 'level' ? 'level' : `${e.k} ${e.t}` }));
    on('level', (e) => cards.push('level', { t: `Level ${e.n}`, id: 'level' }));
    on('toast', (e) => cards.push(e.k, { t: e.t, x: e.x ?? '', pic: e.k }));
    on('thing', (e) => cards.push('thing', { t: e.t, x: e.x ?? '', pic: e.k, n: e.n ?? 1, id: `thing ${e.t}` }));
    on('coin', (e) => e.n > 0 && cards.push('coin', { n: e.n, unit: 'coin', pic: 'coin', id: 'coin' }));
    on('pay', (e) => cards.push('pay', { n: e.n, unit: 'in your pocket', pic: 'pay', id: 'pay' }));
    on('skill', (e) => cards.push('skill', { t: e.how === 'kept' ? e.n : `${e.n} ${e.lvl}`, x: { kept: 'Yours now.', grown: 'It has grown with use.', bound: 'Two into one.' }[e.how] ?? '', pic: e.k }));
    on('clause', (e) => cards.push('clause', { t: e.of ?? 'A clause', x: e.t, pic: 'seal' }));
    for (const k of ['breach', 'overruled', 'boss', 'case', 'finding', 'region', 'caption', 'world', 'post', 'sentence', 'art', 'state']) on(k, (e) => loud[k](e));
    on('served', () => loud.served());
    on('overtime', (e) => loud.overtime(e.on));
    on('seal', (e) => loud.promise(e));
    // The page has turned, and the morning is alive behind it. Six tenths of a second later somebody stamps it.
    on('day', (e) => loud.day(e));
    on('erase', (e) => {
      this.rub = { t: 0, d: e.d ?? 8 };
      app.sound.play('rubbed', 0.6);
    });
    on('entry', () => replay(this.root, 'shaken'));
    on('phase', () => replay(this.night.at.great, 'turns'));
    on('tremble', () => app.sound.play('tremble', 0.9));
  }

  // ------------------------------------------------------------ Every frame

  /** `quiet`: there is a window in front of it. */
  draw(h, dt, quiet) {
    const skin = this.app.skin;
    const eyes = !!h.close || h.ink;
    const night = skin === 'night';
    const on = h.m === 'play' || h.m === 'walk';
    mark(this.root, 'off', !on || quiet || h.hush || eyes);
    mark(this.root, 'cut', eyes);
    show(this.root, h.m !== 'title');
    show(this.night.el, night);
    show(this.day.el, !night);
    mark($('bars'), 'on', !h.up && !h.ink && (h.m === 'scene' || h.m === 'talk'));
    show($('skip'), h.m === 'scene' && !quiet && !h.ink && !h.up);
    this.cover(h);
    this.loud.close(h, !quiet);
    this.loud.fallen(h);
    mark(this.loud.el, 'off', h.ink);
    // In the silence before a great enemy even promises keep quiet.
    mark(this.loud.el, 'hushed', h.hush);
    if (h.m === 'title') return this.over.wipe();

    // The held breath: everything that is written loses its ink.
    const ink = h.held === undefined ? 1 : 1 - ease(0, 0.12, h.held);
    vary(this.root, '--ink-left', ink);
    const rubbed = this.erased(h, dt);
    if (night) {
      if (h.m === 'play') this.night.draw(h, dt);
      this.over.night(h, h.m === 'play' && !quiet && !eyes && !h.hush, dt, rubbed);
    } else {
      this.day.draw(h, dt);
      this.over.day(h, on && !quiet && !eyes && !h.hush, dt);
    }
    this.reach(h, on && !quiet && !h.hush && !eyes);
    this.voice(h, !quiet && !eyes);
    this.answered(h.answer);
    this.cards.step(h, dt, quiet || h.hush || eyes);
    this.old = h;
  }

  /** Black belongs to the machine. Everywhere else the picture goes away under paper. */
  cover(h) {
    const f = h.fade ?? 0;
    if (f === this.fade) return;
    this.fade = f;
    const el = $('fade');
    el.style.opacity = f;
    el.className = h.white ? 'white' : h.part === 'create' || h.m === 'title' ? 'black' : '';
  }

  /** What is in reach: a key, and a verb. On glass the hand says it; see touch.js. */
  reach(h, on) {
    const u = on && !touched() ? h.use : null;
    show(this.use, u);
    if (!u) return;
    const [x, y, verb, what] = u;
    once(this.use, `${verb} ${what}`, () => {
      this.use.children[0].innerHTML = kbd('E');
      this.use.children[1].innerHTML = `${esc(verb)} <b>${esc(what)}</b>`;
      this.half = this.use.offsetWidth / 2;
    });
    const px = clamp(x, this.half + 12, innerWidth - this.half - 12);
    const py = clamp(y, innerHeight * 0.16, innerHeight * 0.8);
    this.use.style.translate = `${Math.round(px - this.half)}px ${Math.round(py)}px`;
  }

  /** Somebody says something in passing, in a frame of their own. */
  voice(h, on) {
    const s = on && (h.m === 'play' || h.m === 'walk' || h.m === 'scene') ? h.say : null;
    if (s?.n === this.line?.n) return;
    away(this.line?.el, 260);
    this.line = null;
    if (!s) return;
    const v = voiceOf(s.k);
    const loud = shouts(s.k, s.t);
    const el = make(`voice v-${v}${s.c ? ' called' : ''}${loud ? ' loud' : ''}`, `${frame(v)}${v === 'addie' ? icon('crane') : v === 'you' || v === 'old' || !s.w ? '' : `<b class="who">${esc(s.w)}</b>`}<p>${v === 'you' ? hand(keyed(s.t).replaceAll('*', '')) : lean(keyed(s.t))}</p>`);
    el.dataset.who = attr(s.k);
    this.said.append(el);
    this.line = { n: s.n, el };
    fit(el, { shout: loud, to: s.at ?? null });
    const { voice } = this.app.sound;
    this.app.ui?.talk.note(s.k, s.w ?? '', s.t);
    voice?.say?.(s.t, { who: s.k, lane: s.k === 'addie' ? 'addie' : 'talk' });
  }

  /** A parry, a dodge, a nod: where in the ring it fell. */
  answered(a) {
    const key = a ? `${a.t}${a.g}${a.n ?? ''}` : '';
    if (key === this.answer) return;
    this.answer = key;
    if (!a) return;
    const el = make('answer', ring(a));
    el.style.left = `${clamp(a.x, innerWidth * 0.06, innerWidth * 0.94)}px`;
    el.style.top = `${clamp(a.y, innerHeight * 0.12, innerHeight * 0.88)}px`;
    this.answers.replaceChildren(el);
    setTimeout(() => el.remove(), 620);
  }

  /** The Unmaker passes: names, compass, lock and bars, one after another, and in the end a name with a gap in it. */
  erased(h, dt) {
    const r = this.rub;
    if (!r) return null;
    r.t += dt;
    const step = (r.d * 0.5) / RUBBED.length;
    const out = Object.fromEntries(RUBBED.map((k, i) => [k, ease(i * step, i * step + step * 0.9, r.t) * (1 - ease(r.d - 0.6, r.d, r.t))]));
    vary(this.root, '--rubbed', out.bars);
    if (r.t >= r.d) {
      this.rub = null;
      vary(this.root, '--rubbed', 0);
      this.loud.returned(h.name);
      return null;
    }
    return out;
  }
}
