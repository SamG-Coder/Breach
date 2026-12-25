// What stands at the edges of the night. Health is news: a bar comes within a tenth of a second when
// something happens to it, and goes again two and a half after the last time. In a calm picture there is
// nothing here but a hairline at the top.
import { fracture, points } from './crack.js';
import { hand, writes } from './hand.js';
import { icon } from './icons.js';
import { kbd, touched } from './keys.js';
import { word } from './letters.js';
import { data, esc, make, mark, once, rich, show, text, vary } from './parts.js';
import { face } from './faces.js';
import { seal } from './paper.js';

/** For how long something is news, in seconds. */
const NEWS = 2.5;
/** Below this, health is news all the time, and has a number. */
const LOW = 0.35;

/**
 * One pane of glass, cracked into five: Addie, and the four arts. Where the cracks run, in hundredths:
 * [top, a bend and how far down it is, bottom].
 */
const CRACKS = [[18, 16.5, 44, 17.5], [37.5, 40, 58, 38.5], [59, 57.5, 36, 58.5], [79.5, 81, 62, 79]];
const cell = (i) => {
  const l = CRACKS[i - 1];
  const r = CRACKS[i];
  const left = l ? [`${l[0]}% 0`, `${l[1]}% ${l[2]}%`, `${l[3]}% 100%`] : ['0 0', '0 100%'];
  const right = r ? [`${r[3]}% 100%`, `${r[1]}% ${r[2]}%`, `${r[0]}% 0`] : ['100% 100%', '100% 0'];
  return { clip: `polygon(${[...left, ...right].join(',')})`, mid: ((l ? (l[0] + l[3]) / 2 : 0) + (r ? (r[0] + r[3]) / 2 : 100)) / 2 };
};

export class Night {
  constructor(app) {
    this.app = app;
    const art = (i) => {
      const { clip, mid } = cell(i);
      return `<div class="cell ${i ? 'art' : 'crane'}" data-do="${i ? `art${i}` : 'addie'}" style="clip-path:${clip};--mid:${mid.toFixed(1)}%"><i class="wait"></i><span class="pic">${i ? '' : icon('crane')}</span><span class="key">${kbd(i || 'Q')}</span></div>`;
    };
    const wound = fracture(4, [0, 60], [100, 38], { jag: 26, bits: 11, twigs: 5, reach: 60 });
    this.el = make(
      'nights',
      `<section class="you news" aria-label="You">
        <div class="hp"><i class="lag"></i><i class="fill"></i><svg class="wound" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true"><polyline points="${points(wound.main)}"/>${wound.twigs.map((t) => `<polyline points="${points(t)}"/>`).join('')}</svg><b></b></div>
        <div class="br"><i></i></div><div class="fo" hidden><i></i></div>
        <div class="luck" hidden><i></i>${icon('coin')}</div><div class="vow" hidden></div>
      </section>
      <div class="flask news" data-do="draught">${icon('draught')}<b></b>${kbd('H')}</div>
      <section class="mates" aria-label="Friends"></section>
      <section class="task news" aria-live="polite"><h3></h3><p></p><b></b></section>
      <section class="perks news" aria-label="From the office"></section>
      <section class="great" hidden><header><h2></h2><div class="oath"></div></header><div class="hp"><i class="lag"></i><i class="fill"></i></div><div class="co"><i></i></div></section>
      <section class="arts news" aria-label="Arts"><div class="pane">${[0, 1, 2, 3, 4].map(art).join('')}<svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">${CRACKS.map(([a, b, c, d]) => `<polyline points="${a},0 ${b},${c} ${d},100"/>`).join('')}</svg></div></section>
      <section class="ot news" data-do="overtime" hidden aria-label="Overtime"><i class="fill"></i><svg viewBox="-50 -50 100 100" aria-hidden="true"><circle r="46"/>${Array.from({ length: 12 }, (_, i) => `<path d="M0-${i % 3 ? 40 : 37}V-46" transform="rotate(${i * 30})"/>`).join('')}<path class="hour" d="M0 5V-22"/><path class="hand" d="M0 7V-35"/><circle class="pin" r="3.500"/></svg><b></b>${kbd('V')}</section>
      <section class="tally" hidden><span></span><b></b><i></i></section>
      <section class="call" data-do="call" hidden aria-live="assertive"><div class="round"><svg viewBox="-50 -50 100 100" aria-hidden="true"><circle r="46" pathLength="1"/><circle class="left" r="46" pathLength="1"/></svg><div class="wax"></div></div><p>${word('Call it', { lean: 0 })}${kbd('F')}</p></section>
      <section class="swear" hidden aria-live="polite"></section>`
    );
    const $ = (s) => this.el.querySelector(s);
    this.at = Object.fromEntries(['you', 'mates', 'task', 'perks', 'great', 'arts', 'ot', 'tally', 'call', 'swear'].map((k) => [k, $(`.${k}`)]));
    this.bar = { hp: $('.you .hp'), br: $('.you .br'), fo: $('.you .fo'), luck: $('.you .luck'), vow: $('.you .vow'), flask: $('.flask') };
    this.cells = [...this.el.querySelectorAll('.cell.art')];
    this.crane = $('.crane');
    this.clear();
  }
  clear() {
    this.old = {};
    this.lag = 1;
    /** How long each thing has been quiet. */
    this.still = {};
    this.calm = 9;
    this.mateRows = new Map();
    this.at.mates.replaceChildren();
    for (const k of ['you', 'task', 'perks', 'arts', 'ot']) {
      this.still[k] = 99;
      mark(this.at[k], 'on', false);
    }
  }
  /** Something has happened to it: it is news again. */
  wake(k) {
    this.still[k] = 0;
  }

  draw(h, dt) {
    const o = this.old;
    for (const k in this.still) this.still[k] += dt;
    this.calm = h.danger ? 0 : this.calm + dt;
    this.you(h, o, dt);
    this.mates(h, dt);
    this.arts(h, o);
    this.clock(h, o);
    this.great(h, dt);
    this.rest(h, o);
    const fresh = (k, secs = NEWS) => mark(this.at[k], 'on', this.still[k] < secs);
    // The number is a last resort, and so is seeing it all the time.
    if (h.hp / h.hpm < LOW) this.still.you = 0;
    fresh('you');
    fresh('task', 7);
    fresh('perks', 5);
    fresh('arts', h.danger ? 99 : 3.5);
    fresh('ot', h.danger || h.ot > 0.995 || h.oton ? 99 : 3.5);
    this.old = h;
  }

  you(h, o, dt) {
    const { hp, br, fo, luck, vow, flask } = this.bar;
    const v = h.hp / h.hpm;
    if (o.hp !== undefined && Math.abs(h.hp - o.hp) > 0.4) this.wake('you');
    if (h.br < 0.97 && h.br < (o.br ?? 1) - 0.004) this.wake('you');
    this.lag = Math.max(v, this.lag - dt * 0.4);
    vary(hp, '--lag', this.lag);
    vary(hp, '--v', v);
    const low = v < LOW;
    mark(this.at.you, 'low', low);
    vary(hp, '--crack', low ? 1 - v / LOW : 0);
    text(hp.lastElementChild, low ? Math.ceil(h.hp) : '');
    vary(br, '--v', h.br);
    mark(br, 'low', h.br < 0.2);
    show(fo, h.fom > 0);
    if (h.fom) vary(fo, '--v', h.fo / h.fom);
    show(luck, h.luck !== undefined);
    if (h.luck !== undefined) {
      if (Math.floor(h.luck * 33) !== Math.floor((o.luck ?? h.luck) * 33)) this.wake('you');
      vary(luck, '--v', h.luck);
      mark(luck, 'full', h.luck > 0.995);
      mark(luck, 'flip', h.flip);
    }
    show(vow, h.vow);
    if (h.vow) {
      once(vow, h.vow.k + h.vow.broken, () => {
        vow.innerHTML = `${seal(1, h.vow.broken ? 'broken' : 'known')}<span>${esc(h.vow.n)}</span>`;
        this.wake('you');
      });
      vary(vow, '--left', h.vow.of ? h.vow.left : 1);
      this.still.you = Math.min(this.still.you, 1);
    }
    const n = h.draughts ?? 0;
    if (n !== o.draughts && o.draughts !== undefined) this.wake('you');
    text(flask.children[1], n);
    mark(flask, 'on', this.still.you < NEWS);
    mark(flask, 'none', !n || h.dcd > 0);
    // What helps now is easier to find now.
    mark(flask, 'help', low && n > 0 && !(h.dcd > 0));
  }

  mates(h, dt) {
    const here = new Set();
    for (const p of h.party ?? []) {
      here.add(p.k);
      let r = this.mateRows.get(p.k);
      if (!r) {
        r = make('mate news', `${face(p.k, p.n)}<div><span>${esc(p.n)}</span><i></i></div>`);
        Object.assign(r, { hp: p.hp, quiet: 0, up: p.up });
        this.at.mates.append(r);
        this.mateRows.set(p.k, r);
      }
      r.quiet += dt;
      if (Math.abs(r.hp - p.hp) > 0.004 || r.up !== p.up) r.quiet = 0;
      [r.hp, r.up] = [p.hp, p.up];
      vary(r, '--v', p.hp);
      mark(r, 'down', !p.up);
      mark(r, 'on', r.quiet < NEWS || !p.up || p.hp < LOW);
    }
    for (const [k, r] of this.mateRows)
      if (!here.has(k)) {
        r.remove();
        this.mateRows.delete(k);
      }
  }

  arts(h, o) {
    (h.arts ?? []).forEach((a, i) => {
      const el = this.cells[i];
      if (!el) return;
      const [wait, pic] = el.children;
      once(el, a?.k ?? '', () => {
        pic.innerHTML = a ? icon(a.k) : '';
        el.title = '';
        mark(el, 'none', !a);
      });
      if (!a) return;
      vary(wait, '--cd', a.cd);
      mark(el, 'ready', a.cd <= 0.001 && a.ok !== false);
      mark(el, 'poor', a.ok === false);
      const was = o.arts?.[i];
      if (was && a.cd > was.cd + 0.2) {
        el.classList.remove('go');
        void el.offsetWidth;
        el.classList.add('go');
        this.wake('arts');
      }
      if (was?.cd > 0.001 && a.cd <= 0.001) {
        el.classList.remove('back');
        void el.offsetWidth;
        el.classList.add('back');
      }
    });
    show(this.crane, h.addie !== undefined);
    if (h.addie !== undefined) {
      vary(this.crane.firstElementChild, '--cd', h.addie);
      mark(this.crane, 'ready', h.addie <= 0.001);
    }
    if (h.danger && !o.danger) this.wake('arts');
  }

  clock(h, o) {
    const el = this.at.ot;
    show(el, h.ot > 0 || h.oton);
    if (!(h.ot > 0 || h.oton)) return;
    vary(el, '--v', h.ot);
    const full = h.ot > 0.995 && !h.oton;
    mark(el, 'full', full);
    mark(el, 'going', h.oton);
    text(el.children[2], h.oton ? Math.ceil(h.ot * 12) : '');
    if (Math.floor(h.ot * 12) > Math.floor((o.ot ?? 0) * 12)) this.wake('ot');
  }

  /** The great one: what it swore, and how much of it still holds. */
  great(h, dt) {
    const el = this.at.great;
    const b = h.boss;
    show(el, b);
    if (!b) return void (this.bossLag = 1);
    const [head, hp, co] = el.children;
    text(head.firstElementChild, b.n);
    const seals = h.oath?.seals ?? [];
    once(head.lastElementChild, seals.join(), () => (head.lastElementChild.innerHTML = seals.map((s, i) => seal(i + 1, s)).join('')));
    mark(head.lastElementChild, 'calls', h.oath?.call);
    show(hp, b.hp !== undefined);
    if (b.hp !== undefined) {
      vary(hp, '--lag', b.lag);
      vary(hp, '--v', b.hp);
    }
    vary(co, '--v', b.open ? 1 : b.co);
    mark(co, 'open', b.open);
    mark(el, 'word', b.w);
  }

  rest(h, o) {
    const { task, perks, tally, call, swear } = this.at;
    const g = h.goal;
    once(task, g ? `${g.h}|${g.t}` : '', () => {
      const [head, p] = task.children;
      text(head, g?.h ?? '');
      p.innerHTML = g ? rich(g.t) : '';
      if (g) this.wake('task');
    });
    if (g && (g.n ?? '') !== (task.lastElementChild.t ?? '')) {
      text(task.lastElementChild, g.n ?? '');
      if (g.n) this.wake('task');
    }
    // After a fight one may have forgotten why one came.
    if (o.danger && !h.danger && this.still.task > 7) this.still.task = 3.5;
    once(perks, JSON.stringify([h.perks, h.steady]), () => {
      const all = [...(h.perks ?? [])];
      if (h.steady) all.push(['steady', 'Steady hands', h.steady]);
      perks.innerHTML = all.map(([k, n, left]) => `<div class="flag f-${esc(k)}">${hand(n, writes(k) ? k : 'nell')}${left > 1 ? `<b>${left}</b>` : ''}</div>`).join('');
      this.wake('perks');
    });
    const t = h.timer ?? h.tally;
    show(tally, t && !h.boss);
    if (t) {
      text(tally.children[0], t.t);
      text(tally.children[1], h.timer ? `${Math.ceil(t.left)}` : `${t.n} / ${t.of}`);
      vary(tally, '--v', h.timer ? t.left / t.of : t.n / t.of);
      mark(tally, 'late', h.timer && t.left < 6);
    }
    const c = h.oath?.call;
    show(call, c && !h.up);
    if (c) {
      vary(call, '--v', c.left / c.of);
      once(call.querySelector('.wax'), 'x', () => (call.querySelector('.wax').innerHTML = icon('seal')));
    }
    const s = h.swear;
    show(swear, s);
    if (s) {
      once(swear, JSON.stringify([s.rows, s.at]), () => {
        swear.innerHTML = `<h4>I swear</h4><ol>${(s.rows ?? []).map((r, i) => `<li class="${i === (s.at ?? 0) ? 'sel' : ''}"><b>${i + 1}</b>${esc(r.n ?? r)}</li>`).join('')}</ol><i></i>`;
      });
      vary(swear, '--v', s.k ?? s.how ?? 0);
    }
  }
  /** On glass the names of keys are pictures already. */
  relabel() {
    mark(this.el, 'glass', touched());
    data(this.el, 'by', touched() ? 'touch' : 'keys');
  }
}
