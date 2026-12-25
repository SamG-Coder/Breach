// What goes right across the picture, or stands in it for a moment: BREACH, SERVED, a name before a fight and
// the finding after it, where one is, a day of the week. Big things are few, and there is one at a time.
import { hand } from './hand.js';
import { fracture, points, slab } from './crack.js';
import { icon } from './icons.js';
import { kbd } from './keys.js';
import { paths, word } from './letters.js';
import { away, ease, esc, lean, make, once, replay, roman, show, vary } from './parts.js';
import { seal, stamp } from './paper.js';

/** What a finding looks like once it is stamped. */
const FOUND = { settled: 'green', breached: 'red', adjourned: 'grey', removed: 'grey' };

export class Loud {
  constructor(app) {
    this.app = app;
    this.el = make('');
    this.el.id = 'loud';
    this.eyes = make('eyes', '<i></i><i></i><h2></h2>');
    this.eyes.hidden = true;
    this.dead = make('dead', `<canvas aria-hidden="true"></canvas><div class="in"><h1></h1><p class="score" aria-hidden="true"></p><p class="go">${kbd('E')} go on</p></div>`);
    this.dead.hidden = true;
    this.seals = make('promises');
    this.states = make('states');
    this.el.append(this.seals, this.states, this.eyes, this.dead);
    this.clear();
  }
  clear() {
    this.lanes = new Map();
    for (const x of [...this.el.children]) if (![this.eyes, this.dead, this.seals, this.states].includes(x)) x.remove();
    this.seals.replaceChildren();
    this.states.replaceChildren();
    show(this.eyes, false);
    show(this.dead, false);
    this.known = new Set();
  }
  /** One thing at a time in every lane. Whatever was there makes room. */
  put(lane, el, secs) {
    const was = this.lanes.get(lane);
    if (was) {
      clearTimeout(was.timer);
      away(was, 160);
    }
    el.classList.add('lane');
    this.el.append(el);
    this.lanes.set(lane, el);
    el.timer = setTimeout(() => {
      if (this.lanes.get(lane) === el) this.lanes.delete(lane);
      away(el, 460);
    }, secs * 1000);
    return el;
  }

  // ------------------------------------------------------------ The great words

  /** The stamp has come down out of the sky, and this is what it says. */
  breach(e) {
    const [w, h] = [innerWidth, innerHeight];
    const { long, html } = paths('BREACH', 7);
    const high = Math.min(h * 0.36, (w * 0.7 * 100) / long);
    const k = high / 100;
    const wide = long * k;
    // One crack through the word and on to both edges of the screen, falling to the right as we read.
    const slope = (x) => (x - w / 2) * Math.tan((7 * Math.PI) / 180);
    const line = fracture(41, [-20, h / 2 + slope(-20) + h * 0.02], [w + 20, h / 2 + slope(w + 20) - h * 0.02], { jag: h * 0.045, bits: 17, twigs: 7, reach: h * 0.16 });
    const pts = points(line.main);
    const letters = `<g transform="translate(${((w - wide) / 2).toFixed(1)} ${((h - high) / 2).toFixed(1)}) rotate(7 ${(wide / 2).toFixed(1)} ${(high / 2).toFixed(1)}) scale(${k.toFixed(3)})">${html}</g>`;
    const el = make(
      'l-breach',
      `<svg viewBox="0 0 ${w} ${h}" aria-label="Breach" role="img"><defs><clipPath id="lb1"><polygon points="${pts} ${w + 20},-20 -20,-20"/></clipPath><clipPath id="lb2"><polygon points="${pts} ${w + 20},${h + 20} -20,${h + 20}"/></clipPath></defs>
        <g class="up"><g clip-path="url(#lb1)">${letters}</g></g><g class="dn"><g clip-path="url(#lb2)">${letters}</g></g>
        <polyline class="lit" points="${pts}" pathLength="1"/><polyline class="cut" points="${pts}" pathLength="1"/>${line.twigs.map((t) => `<polyline class="twig" points="${points(t)}"/>`).join('')}</svg>
      ${e.t ? `<p><b>${roman(e.n)}</b>${lean(e.t)}</p>` : ''}`
    );
    this.put('mid', el, 1.75);
    this.app.sound.play('breach', 1);
  }
  overruled(e) {
    this.put('mid', make('l-over', `<div class="lands">${stamp('Overruled', 'grey', 'loud')}</div>${e.x ? `<p>${lean(e.x)}</p>` : ''}`), 1.6);
    this.app.sound.play('overruled', 0.9);
  }
  /** Something burns on the palm of one's hand. */
  served() {
    this.put('mid', make('l-served', `<div class="wick">${icon('wickfire')}</div>${word('Served')}<p>You are summoned to World\u2019s End.<br>Friday, midnight.</p>`), 4.2);
    this.app.sound.play('served', 1);
  }
  overtime(on) {
    if (on) this.put('mid', make('l-over2', word('Overtime', { crack: 6, slip: 9 })), 0.95);
  }

  // ------------------------------------------------------------ Fights are cases

  /** First nothing for two and a half seconds; that part is the core's. Then a name, in old serif, and one fact. */
  boss(e) {
    this.put('name', make('l-name', `<h1>${esc(e.n)}</h1>${e.s ? `<p>${lean(e.s)}</p>` : ''}`), e.d ?? 3.2);
    if (e.odds) this.put('odds', make('l-odds', `<p>${lean(e.odds)}</p>`), e.d ?? 3.2);
  }
  /** `a` against `b`, in passing. */
  case(e) {
    this.put('case', make('l-case', `<p>${esc(e.a)} <i>v.</i> ${esc(e.b)}</p>`), 1.5);
    this.app.sound.play('paper', 0.6);
  }
  finding(e) {
    this.put('case', make('l-finding', `<div class="lands">${stamp(e.t, FOUND[e.t] ?? 'grey', 'loud')}</div>`), 1.7);
    this.app.sound.play('stamp', 0.7);
  }

  // ------------------------------------------------------------ Where, and when

  region(e) {
    this.put('low', make(`l-place${e.new === false ? ' again' : ''}`, `<h2>${esc(e.t)}</h2>${e.x && e.new !== false ? `<p>${lean(e.x)}</p>` : ''}`), e.new === false ? 1.8 : 3.4);
  }
  caption(e) {
    const secs = e.d ?? 3;
    if (e.k === 'day') return this.day(e);
    if (e.k === 'title') return this.put('mid', make('l-title', word('Breach', { crack: 1, slip: 9 })), secs);
    if (e.k === 'sfx') return this.put('sfx', make('l-sfx', word(e.t)), secs);
    if (e.k === 'black') return this.put('mid', make('l-black', `<p>${lean(e.t)}</p>${e.x ? `<small>${lean(e.x)}</small>` : ''}`), secs);
    return this.region({ ...e, new: true });
  }
  /** Stamped onto the living picture, once the page has turned. */
  day(e) {
    this.put('mid', make('l-day', `<div class="lands">${stamp(e.t, 'red', 'loud')}</div>`), 2.2);
    setTimeout(() => this.app.sound.play('stamp', 0.9), 600);
  }
  /** To eleven million people. */
  world(e) {
    this.put('sky', make('l-world', `${this.rift()}<small>To everybody</small><h2>${esc(e.t)}</h2>${e.x ? `<p>${lean(e.x)}</p>` : ''}`), e.d ?? 8);
    this.app.sound.play('relieved', 1);
  }
  /** The upper edge of the picture breaks open, and there is light behind it. */
  rift() {
    const { main } = fracture(12, [0, 0], [100, 0], { jag: 5, bits: 21 });
    return `<svg class="edge" viewBox="0 -8 100 16" preserveAspectRatio="none" aria-hidden="true"><polyline points="${points(main)}"/></svg>`;
  }
  /** Somebody writes on the Boards, right now. */
  post(e) {
    this.posts ??= make('l-posts');
    if (!this.posts.isConnected) this.el.append(this.posts);
    const p = make('', `<b>${esc(e.by)}</b>${lean(e.t)}`, 'p');
    this.posts.append(p);
    while (this.posts.children.length > 4) this.posts.firstElementChild.remove();
    setTimeout(() => away(p, 400), 4200);
    this.app.sound.play('phone_buzz', 0.4);
  }

  // ------------------------------------------------------------ Said while it is done

  /** The name of an art, in the pose. The first three times it says what it does. */
  art(e) {
    if ((e.uses ?? 1) > 10) return;
    const full = (e.uses ?? 1) <= 3;
    this.put('hip', make('l-art', `<div>${word(e.n)}</div>${full && e.x ? `<p>${lean(e.x)}</p>` : ''}`), full ? 1.8 : 0.9);
  }
  /** Arts that were linked. *Full Stop* closes the sentence. */
  sentence(e) {
    const all = e.words.map((w, i) => (i ? w.charAt(0) + w.slice(1) : w)).join(', ');
    this.put('hip', make(`l-sentence${e.end ? ' end' : ''}`, `<p>${esc(all)}${e.end ? '.' : ','}</p>`), e.end ? 1.9 : 1.3);
  }
  /**
   * Something is wrong with one: a tick and a lit edge behind the shoulder, then a pane that is half hidden, then
   * eight flat words. From the second time on only the edge.
   */
  state(e) {
    const old = this.states.querySelector(`[data-k="${CSS.escape(e.k)}"]`);
    if (e.off) return away(old, 500);
    old?.remove();
    const el = make(`state${e.first ? ' first' : ''}`, `<i></i><div class="peek">${slab(9, 78, 70, { twigs: 1 })}<h3>${esc(e.t)}</h3><p>${lean(e.x ?? '')}</p></div>`);
    el.dataset.k = e.k;
    this.states.append(el);
    this.app.sound.play('tick', 0.8);
  }
  /** A word was given. Nobody says anything about it, but something clicks. */
  promise(e) {
    let el = this.seals.querySelector(`[data-n="${e.n}"]`);
    if (!el) {
      el = make('one');
      el.dataset.n = e.n;
      this.seals.append(el);
      [...this.seals.children].sort((a, b) => a.dataset.n - b.dataset.n).forEach((c) => this.seals.append(c));
    }
    el.innerHTML = seal(e.n, e.how === 'broken' ? 'broken' : 'known');
    el.classList.toggle('kept', e.how === 'kept');
    replay(this.seals, 'on');
    replay(el, 'new');
    this.app.sound.play(e.how === 'broken' ? 'seal_crack' : 'seal', 0.6);
  }

  // ------------------------------------------------------------ Every frame

  /** A look into somebody's eyes is a strip of the page: paper above, paper below. */
  close(h, on) {
    const c = h.close;
    on &&= !!c;
    show(this.eyes, on);
    if (!on) return;
    once(this.eyes, c.n + c.foe, () => {
      this.eyes.className = `eyes${c.foe ? ' foe' : ''}`;
      this.eyes.lastElementChild.innerHTML = c.n ? word(c.n) : '';
    });
    vary(this.eyes, '--o', ease(0, 0.1, c.k) * (1 - ease(0.94, 1, c.k)));
    vary(this.eyes, '--n', ease(0.14, 0.32, c.k));
    vary(this.eyes, '--k', c.k);
  }

  /** The picture, for the page that one gets when one has died. Called right after the engine has drawn. */
  look(view) {
    if (!this.wants) return;
    this.wants = false;
    const c = this.dead.firstElementChild;
    [c.width, c.height] = [Math.round(view.width / 2), Math.round(view.height / 2)];
    try {
      c.getContext('2d').drawImage(view, 0, 0, c.width, c.height);
    } catch {
      // A browser that does not hand out the picture gets a clean sheet.
    }
  }
  /** Death goes through paper: what it was, in eight words, in red pencil, and ten strokes to wait for. */
  fallen(h) {
    const d = h.m === 'dead' ? h.dead : null;
    if (d && this.dead.hidden) {
      this.wants = true;
      this.rows = null;
      this.app.sound.play('paper', 0.7);
    }
    show(this.dead, d);
    if (!d) return;
    const [head, score, go] = this.dead.lastElementChild.children;
    once(head, d.why, () => (head.innerHTML = `<span>${hand(d.why)}</span><svg viewBox="0 0 300 20" preserveAspectRatio="none" aria-hidden="true"><path d="M3 12C60 5 120 16 180 9S270 6 297 11"/></svg>`));
    const n = Math.max(0, Math.min(d.of, Math.floor(d.of - d.left + 0.001)));
    once(score, n, () => (score.innerHTML = `<svg viewBox="0 0 ${d.of * 14 + 20} 40">${Array.from({ length: d.of }, (_, i) => (i % 5 === 4 ? `<path class="${i < n ? 'on' : ''}" d="M${(i - 4) * 14 + 4} 30 ${i * 14 + 6} 9"/>` : `<path class="${i < n ? 'on' : ''}" d="M${i * 14 + 14} 5 ${i * 14 + 11} 35"/>`)).join('')}</svg>`));
    once(go, d.help, () => (go.innerHTML = `${d.help ? `<span class="strip">Shall we practise that one? In ink, slowly. ${kbd('Q')}</span>` : ''}<span>${kbd('E')} go on</span>`));
  }
  /** The Unmaker has been here. Somebody's name comes back, and is one letter short. */
  returned(name) {
    this.put('mid', make('l-back', word(name || ' ')), 2.6);
  }
  relabel() {
    this.dead.lastElementChild.lastElementChild.key = undefined;
  }
}
