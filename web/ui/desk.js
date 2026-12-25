// The desk: a contract, a letter, and a stamp. Which promise was broken?
//
// The law is docs/research/05-office-games.md, the data are `desk` in docs/PROTOCOL.md, and the core keeps all the
// answers. The sheet with the clauses is `deed()` from paper.js and lies where the oaths of the night hang; how a
// stamp is held, how heavy it is and how it is thrown off is in rubber.js, because by night it is the same one.
//
//   top.js     the wood, the blotter, and the light of each day
//   things.js  whatever stands on it
//   hands.js   whose letter it is: paper, pen, and what they draw under it
import { fit, frame } from '../balloon.js';
import { face } from '../faces.js';
import { icon } from '../icons.js';
import { fixed, kbd, touched } from '../keys.js';
import { clip, deed, loop, seal, signature, sticky, tape } from '../paper.js';
import { calm, clamp, ease, esc, lean, make, shut, text, upper } from '../parts.js';
import { Print } from '../ink.js';
import { Stamping } from '../rubber.js';
import { letter, words, handOf } from './hands.js';
import { light, MOODS, wood } from './top.js';
import { biscuit, cake, marker, mug, pencil, rem, stand, steam, tray } from './things.js';

const DAYS = { mon: 'Monday', tue: 'Tuesday', wed: 'Wednesday', thu: 'Thursday', fri: 'Friday', free: '' };
/** What a seal is given for. It is there or it is not, and either way it says what it would have been. */
const SEALS = [['1', 'First try', 'Second try'], ['cup', 'Still steaming', 'Gone cold'], ['line', 'Proof marked', 'No proof marked']];
const PICS = { cup: icon('cup').replace(/^<svg[^>]*>|<\/svg>$/g, ''), line: '<path d="M3 4h18v3H3ZM3 10h12v3H3ZM1 16h22v5H1Z"/>' };
const wax = (pic, on) => seal(1, on ? 'known' : 'torn', '', PICS[pic] ?? '').replace(/role="img" aria-label="[^"]*"/, 'aria-hidden="true"');
/** How long one letter of the proof takes to light up. */
const LIT = 0.024;

// ------------------------------------------------------------ Everything on it can jump

/** When something heavy comes down, each thing jumps in its own way: paper sails, and mugs do not. */
class Hops {
  constructor() {
    this.all = [];
  }
  add(el, x, y, paper = false) {
    this.all.push({ el, x, y, paper, z: 0, v: 0, a: 0, w: 0, wait: -1, kick: 0 });
  }
  /** Something came down at `x`, `y`. It is felt later and less the further away one stands. */
  jolt(x, y, force, but = null) {
    this.all.forEach((t, i) => {
      if (t.el === but) return;
      const far = Math.hypot(t.x - x, t.y - y);
      t.wait = far * 0.0011;
      t.kick = (force * (t.paper ? 5.2 : 6.4)) / (1 + far * 0.045);
      t.side = ((i * 7919) % 13) / 13 - 0.46;
    });
  }
  step(dt) {
    for (const t of this.all) {
      if (t.wait >= 0 && (t.wait -= dt) < 0) {
        t.v += t.kick;
        t.w += t.side * t.kick * (t.paper ? 1.3 : 3.2);
      }
      if (!t.z && !t.v && !t.a && !t.w) continue;
      // Air holds a sheet of paper up, so it goes down slower than it came.
      t.v -= (t.paper && t.v < 0 ? 9 : t.paper ? 34 : 46) * dt;
      if (t.paper && t.v < -1.5) t.v = -1.5;
      t.z += t.v * dt;
      if (t.z <= 0) {
        t.z = 0;
        t.v = t.paper || t.v > -1.4 ? 0 : t.v * -0.34;
      }
      t.w += (-t.a * 90 - t.w * (t.z ? 3 : 15)) * dt;
      t.a += t.w * dt;
      if (!t.z && !t.v && Math.abs(t.a) < 0.02 && Math.abs(t.w) < 0.4) t.a = t.w = 0;
      t.el.style.translate = t.z ? `0 ${(-t.z * 0.62).toFixed(3)}rem` : '';
      t.el.style.rotate = t.a ? `${clamp(t.a, -2.5, 2.5).toFixed(3)}deg` : '';
      t.el.style.setProperty('--z', t.z.toFixed(3));
    }
  }
}

// ------------------------------------------------------------ Paper

/** Who has signed it, as far as the first line of a contract tells. */
function parties(line) {
  const named = [...line.matchAll(/([A-Z]\w+(?: \w+)?): ((?:(?:Mrs|Mr|Ms|Dr)\. )?[^.]+)/g)].map((m) => [m[1], upper(m[2])]);
  if (named.length > 1) return named.slice(0, 2);
  const two = /\. (?:The )?([^.]+?) and (?:the |its )?([^.]+)\.$/.exec(line);
  return two ? [[upper(two[1]), upper(two[1])], [upper(two[2]), upper(two[2])]] : [];
}
/** The contract. `a` is what the core says; for the two papers of case 4b it is one of them. */
function contract(a, { no, old = false, sign = true } = {}) {
  const oath = parseInt(a.id, 10) === 16 && a.kind !== 'mine';
  const both = sign && a.clauses.length < 5 ? parties(a.deed ?? '') : [];
  const el = deed({
    kind: oath ? 'oath' : 'contract',
    no,
    title: a.title,
    sub: a.deed,
    clauses: a.clauses.map((c) => ({ n: c.n, t: c.t })),
    pick: true,
    foot: both.map(([role, name]) => `<span class="party">${signature(name)}<small>${esc(role)}</small></span>`).join(''),
  });
  if (old) el.classList.add('aged');
  if (both.length) el.classList.add('is-signed');
  for (const no of el.querySelectorAll('.clause .no')) no.insertAdjacentHTML('beforeend', loop);
  return el;
}
const why = (t) => make('why', `<span>${lean(t)}</span>`, 'p');

export default function desk(ui) {
  let a = ui.ask('desk');
  if (!a?.clauses) return null;
  const { app } = ui;
  const play = (name, gain = 0.5, rate = 1) => app.sound.play(name, gain, 0, rate);
  const still = () => calm.matches || !!app.settings.still;

  const el = make('bureau', `<div class="top"><div class="ground"></div><div class="lies"></div><div class="table"></div><div class="over"></div><div class="says" aria-live="polite"></div></div>${shut}<p class="legend"></p>`);
  el.dataset.stamps = '';
  const $ = (s) => el.querySelector(s);
  const [top, ground, lies, table, over, says, legend] = ['.top', '.ground', '.lies', '.table', '.over', '.says', '.legend'].map($);

  const hops = new Hops();
  let hand = null;
  /** The sheets on the table, and the things that move. */
  let sheet = null;
  let post = null;
  let pot = null;
  let watch = null;
  let rule = null;
  let slip = null;
  /** What is still to happen after a stamp: `[seconds, f]`, and how far that has got. */
  let cues = [];
  let clock = 0;
  let quake = 0;
  let asked = 0;
  let life = 0;
  let ripple = 0;
  /** What was used last. Only keys carry the stamp along with the cursor. */
  let by = 'mouse';
  let torch = null;
  let size = [0, 0];
  let going = false;

  const lines = () => [...table.querySelectorAll('.line[data-mark]')];
  const rows = () => [...(sheet?.querySelectorAll('li[data-n]') ?? [])];
  const over_ = () => a.state !== 'open';

  // ---------------------------------------------------------- Where everything is

  /** In rems from the middle of the picture. A narrow desk has less on it, and a phone next to nothing. */
  function spots() {
    const [w, h] = size;
    const low = document.body.classList.contains('low');
    const [a, b] = [w / 2, h / 2];
    if (low) {
      const right = Math.min(a - 3.2, 31);
      return { low, blotter: [w - 1.2, h + 6, 0], red: [right - 18.4, b - 4.6], green: [right - 5.2, b - 4.6], mug: [a - 3.2, -b + 4.6, 0.6], note: null, thing: null, calendar: null, tray: null, watch: null, pencil: null };
    }
    const wide = w > 90;
    const edge = Math.min(a, 52);
    return {
      low, wide,
      blotter: [Math.min(72, w - 3), Math.min(45.6, h - 6), 0.9],
      red: [12.6, Math.min(b - 8.4, 19.4)],
      green: [26.6, Math.min(b - 8.4, 19.4)],
      mug: wide ? [edge - 7.6, -12.5, 1] : [a - 6, -b + 7.5, 0.8],
      calendar: wide ? [-edge + 7.6, -17] : null,
      tray: wide ? [-edge + 5.8, 4.5] : null,
      watch: wide ? [-edge + 7.4, 21.2] : null,
      note: wide ? [edge - 7.8, 1.6] : null,
      thing: wide ? [edge - 7.6, 17] : null,
      pencil: wide ? [-3, Math.max(-b + 2.6, -24.8)] : null,
    };
  }
  /** Puts something down with its middle at `x`, `y`. */
  function put(box, thing, [x, y], paper = false) {
    const [w, h] = size;
    const e = thing.el ?? thing;
    const [u, v] = thing.foot ?? [0, 0];
    e.style.left = `${(w / 2 + x - u).toFixed(2)}rem`;
    e.style.top = `${(h / 2 + y - v).toFixed(2)}rem`;
    box.append(e);
    hops.add(e, w / 2 + x, h / 2 + y, paper);
    return thing;
  }

  /** Everything but the papers and the stamps. Drawn again when the window has changed its size. */
  function furnish() {
    const px = rem();
    size = [innerWidth / px, innerHeight / px];
    const at = spots();
    const mood = a.kind === 'file' ? 'file' : a.day;
    // Four sheets of paper need all the room there is.
    const mine = a.kind === 'mine';
    el.dataset.mood = mood in MOODS ? mood : 'tue';
    hops.all = [];
    ground.replaceChildren(wood(...size, { blotter: mine && at.wide ? [87, at.blotter[1], 0.2] : at.blotter }));
    lies.replaceChildren();
    over.replaceChildren();
    if (at.calendar && !mine) put(lies, calendar(), at.calendar, true);
    if (at.tray && !mine) {
      const left = a.of - a.i - 1;
      if (left > 0 || a.i > 0) put(lies, stand(tray(Array.from({ length: Math.max(0, left) }, (_, i) => `${a.of - i}`)), { w: 19, h: 23, x: 8, y: 11 }), at.tray);
    }
    watch = null;
    if (at.watch && a.time && !mine) watch = put(lies, wrist(), at.watch);
    if (at.pencil) put(lies, stand(pencil(), { w: 16, h: 3, y: 1.6 }), at.pencil);
    pot = put(lies, coffee(at.mug[2]), mine && at.wide ? [at.mug[0] - 1, -size[1] / 2 + 4.8] : at.mug);
    if (at.thing && !mine) things(at);
    ruler(at);
    shine(mood);
  }

  /** The tear-off calendar. One line a day, and that is all anybody is ever told. */
  function calendar() {
    const e = make('calendar', `<div class="block"><b>${esc((DAYS[a.day] ?? '').slice(0, 3))}</b><p>${lean(a.motto ?? '')}</p></div>`);
    if (!a.motto) e.classList.add('blank');
    e.foot = [5.8, 6.4];
    return e;
  }
  /** What is new on the desk today, with a word from whoever put it there. */
  function things(at) {
    const [x, y] = at.thing;
    const has = { wed: [marker(), { w: 12, h: 4, y: 2.2 }, [0, 5]], thu: [biscuit(), { w: 8, h: 8, y: 4.4 }, [0, 0]], fri: [cake(), { w: 14, h: 14, y: 8 }, [0, -4.6]] }[a.kind === 'file' ? '' : a.day];
    if (has) put(lies, stand(has[0], { ...has[1], look: { turn: [0, 0, 0] } }), [x + has[2][0], y + has[2][1]]);
    if (!a.new?.t) return;
    const note = sticky(a.new.k, `<p>${lean(a.new.t)}</p>`, 'fresh');
    note.setAttribute('aria-label', a.new.t);
    note.foot = [6.2, 4.4];
    put(over, note, a.day === 'fri' ? [x, y + 5.6] : [x, y - (a.day === 'wed' ? 2 : 0)], true);
  }
  function coffee(k) {
    const [w, h] = [12, 15];
    const it = stand([], {
      w: w * k, h: h * k, x: 5.2 * k, y: 10.4 * k, dark: 0.3,
      over(g) {
        g.scale(k, k);
        mug(g, a.coffee ?? 'none', ripple);
        // On the last evening the steam stands still.
        const much = { steaming: 1, warm: 0.5 }[a.coffee] ?? (a.day === 'free' && a.coffee === 'none' ? 1 : 0);
        if (much) {
          g.translate(0, -2.5);
          steam(g, still() || a.coffee === 'none' ? 1.3 : life, much);
        }
      },
    });
    it.el.setAttribute('role', 'img');
    it.el.removeAttribute('aria-hidden');
    it.how = null;
    return it;
  }
  /** A wristwatch, taken off because it scratches the paper. */
  function wrist() {
    const e = make('watch', `<svg viewBox="-60 -110 120 220" aria-hidden="true"><path class="strap" d="M-24-52-20-108H20L24-52ZM-24 52-19 104Q0 112 19 104L24 52Z"/><path class="stitch" d="M-17-56-14-104M17-56 14-104M-17 56-13 100M17 56 13 100"/><circle class="case" r="52"/><circle class="dial" r="43"/>${Array.from({ length: 12 }, (_, i) => `<path class="tick" d="M0-${i % 3 ? 36 : 32}V-40" transform="rotate(${i * 30})"/>`).join('')}<path class="hour" d="M0 7V-22"/><path class="minute" d="M0 9V-34"/><circle class="pin" r="3.600"/><path class="crown" d="M52-6h8V6h-8Z"/></svg><span class="sr"></span>`);
    e.foot = [3.7, 6.8];
    return e;
  }
  /** Nell's. It lies on her side of the partition until somebody has looked at a letter for long enough. */
  function ruler() {
    rule = make('rule', `<i></i>${tape('Nell')}`);
    rule.hidden = true;
    over.append(rule);
  }
  function shine(mood) {
    top.querySelector(':scope > .light')?.remove();
    top.querySelector(':scope > .torch')?.remove();
    torch = null;
    if (MOODS[mood]?.torch) {
      torch = make('torch');
      top.append(torch);
      torch.at ??= [size[0] / 2 - 8, size[1] / 2];
      torch.now = [...torch.at];
    } else top.append(light(mood, ...size));
  }

  // ---------------------------------------------------------- A case comes in

  function deal(quick) {
    table.replaceChildren();
    says.replaceChildren();
    el.classList.remove('is-over');
    slip?.remove();
    slip = null;
    cues = [];
    const no = parseInt(a.id, 10) === 16 ? '' : a.kind === 'file' ? 'Filed three years ago' : `Case ${a.id}`;
    table.className = 'table';
    if (a.kind === 'mine') mine();
    else {
      sheet = contract(a, { no, old: a.kind === 'file' });
      post = letter(a, { pick: a.can?.mark });
      table.append(sheet, post);
    }
    settle();
    [...table.children].forEach((e, i) => {
      if (quick || still()) return;
      const [x, y] = i ? [58, -4] : [-64, 3];
      e.animate([{ transform: `translate(${x}rem, ${y}rem) rotate(${i ? 5 : -6}deg)` }, { transform: 'none' }], { duration: 430 + i * 70, delay: i * 110, easing: 'cubic-bezier(.16,.84,.3,1)', fill: 'backwards' });
    });
    if (!quick) play('paper', 0.5);
    for (const c of a.clauses) if (c.why) row(c.n)?.append(why(c.why));
    refresh(a);
    if (over_()) finished(true);
  }
  const row = (n) => rows().find((r) => +r.dataset.n === n);
  /** From now on nothing on the table moves because something on it has grown. */
  function settle() {
    table.style.alignItems = '';
    for (const c of table.children) c.style.marginTop = '';
    const tops = [...table.children].map((c) => c.getBoundingClientRect().top);
    table.style.alignItems = 'start';
    table.style.alignContent = 'start';
    const px = rem();
    [...table.children].forEach((c, i) => {
      const r = c.getBoundingClientRect();
      c.style.marginTop = `${((tops[i] - r.top) / px).toFixed(3)}rem`;
      const b = c.getBoundingClientRect();
      hops.add(c, (b.left + b.width / 2) / px, (b.top + b.height / 2) / px, true);
    });
  }

  /** Whatever the core says has changed: coffee, ruler, underlined sentences. */
  function refresh(b) {
    a = b;
    if (pot && pot.how !== a.coffee) {
      pot.how = a.coffee;
      pot.again();
      pot.el.setAttribute('aria-label', { steaming: 'Coffee, steaming', warm: 'Coffee, warm', cold: 'Coffee, cold' }[a.coffee] ?? 'Coffee from yesterday');
    }
    if (watch) {
      const [h, m] = String(a.time ?? '9:00').split(':').map(Number);
      watch.style.setProperty('--h', (h % 12) * 30 + m / 2);
      watch.style.setProperty('--m', h * 360 + m * 6);
      text(watch.lastElementChild, a.time ?? '');
    }
    lines().forEach((l) => {
      const on = (a.marked ?? []).includes(+l.dataset.mark);
      l.classList.toggle('marked', on);
      l.setAttribute('aria-pressed', on);
    });
    if (a.ruler !== null && a.ruler !== undefined && !over_()) measure(lines().filter((l) => +l.dataset.mark === a.ruler));
    else if (!over_()) rule.hidden = true;
  }
  /** The ruler comes in from her side and lies down under the last of these. */
  function measure(list) {
    const all = list.flatMap((l) => [...l.getClientRects()]).filter((r) => r.width > 2);
    if (!all.length || !post) return;
    const low = all.reduce((x, r) => (r.bottom > x.bottom ? r : x));
    const px = rem();
    const p = post.getBoundingClientRect();
    const first = rule.hidden;
    rule.style.left = `${(p.left / px - 0.8).toFixed(2)}rem`;
    rule.style.width = `${(p.width / px + 6.6).toFixed(2)}rem`;
    rule.style.top = `${(low.bottom / px - 0.12).toFixed(2)}rem`;
    rule.hidden = false;
    if (first && !still()) rule.animate([{ transform: 'translateX(48rem)' }, { transform: 'translateX(-.5rem)', offset: 0.86 }, { transform: 'none' }], { duration: 520, easing: 'cubic-bezier(.2,.8,.3,1)', fill: 'backwards' });
    if (first) play('ruler', 0.6);
  }

  // ---------------------------------------------------------- Stamping

  function arm() {
    hand?.close();
    const at = spots();
    const home = (k) => () => [size[0] / 2 + spots()[k][0], size[1] / 2 + spots()[k][1]];
    const stamps = a.kind === 'mine' ? [{ word: 'Kept', kind: 'green', n: 0, home: home('green'), pad: true }] : [{ word: 'Breach', kind: 'red', home: home('red'), pad: true }];
    if (a.kind !== 'mine' && a.can?.kept) stamps.push({ word: 'Kept', kind: 'green', n: 0, home: home('green'), pad: true });
    hand = new Stamping(ui, top, {
      stamps,
      small: at.low,
      sheet: () => sheet?.querySelector('.sheet'),
      clauses: rows,
      hit,
      jolt: (x, y, f) => {
        hops.jolt(x, y, f * 0.9);
        if (!still()) quake = Math.max(quake, f * (app.settings.shake ?? 1));
        ripple = f > 0.3 ? 1 : ripple;
      },
      after,
      beside: a.kind === 'mine' ? beside : null,
    });
    if (over_() || a.kind === 'mine') hand.stop(true);
  }
  /** The moment of contact. The core knows whether it was right. */
  function hit(n) {
    const tries = a.tries;
    const b = ui.ask(`desk stamp ${n}`);
    if (!b?.state) return false;
    const right = b.state === 'solved';
    a = b;
    a.missed = !right;
    if (!right && b.state === 'open' && b.tries === tries) a.missed = true;
    return right;
  }
  /** The stamp has let go. Either the paper has something to say about it, or the letter has. */
  function after(n, took) {
    if (took) return reveal();
    const r = n ? row(n) : null;
    const c = a.clauses.find((x) => x.n === n);
    const t = n ? c?.why : a.unkept;
    if (r && !still()) r.animate([{ transform: 'none' }, { transform: 'translateX(-.5rem)' }, { transform: 'translateX(.42rem)' }, { transform: 'translateX(-.3rem)' }, { transform: 'translateX(.16rem)' }, { transform: 'none' }], { duration: 460, easing: 'ease-out' });
    if (t) {
      const box = r ?? sheet.querySelector('.sheet');
      box.querySelector(':scope > .why')?.remove();
      box.append(why(t));
      box.lastElementChild.classList.add('new');
    }
    refresh(a);
    if (!over_()) return;
    // That was the second time. Somebody else does it, aloud.
    hand.stop(true);
    cues = [[1.05, () => hand.demo(a.answer)]];
    clock = 0;
  }

  // ---------------------------------------------------------- What it was

  /** The deciding words light up letter by letter, in order, and everything else follows from that. */
  function reveal() {
    hand.stop(true);
    const n = light_();
    cues = [];
    clock = 0;
    const end = 0.12 + n * LIT;
    for (let i = 0; i < n; i += 2) cues.push([0.12 + i * LIT, () => play('point', 0.3, 0.9 + (0.7 * i) / n)]);
    cues.push([end + 0.1, () => proof(true)]);
    cues.push([Math.max(0.75, end + 0.34), () => finding()]);
    const seals = a.seals ? given().length : 0;
    for (let i = 0; i < seals; i++) cues.push([Math.max(0.75, end + 0.34) + 0.42 + i * 0.27, () => press(i)]);
    if (a.kind === 'file') cues.push([Math.max(0.75, end + 0.34) + 0.5, () => stays()]);
    cues.push([Math.max(0.75, end + 0.34) + 0.5 + seals * 0.27, () => comment()]);
    cues.sort((x, y) => x[0] - y[0]);
  }
  /** Splits the proof into letters, each with its turn. Gives back how many there are. */
  function light_() {
    let n = 0;
    for (const [i, from, to] of a.proof ?? []) {
      const l = lines().find((x) => +x.dataset.mark === i);
      if (!l) continue;
      l.innerHTML = words(a.letter[i], handOf(a.id, a.kind).hand, i * 13 + 5, [from, to], n);
      l.classList.add('proves');
      n = Math.max(n, ...[...l.querySelectorAll('.lit')].map((b) => +b.style.getPropertyValue('--i') + 1));
    }
    post?.style.setProperty('--lit', `${LIT}s`);
    return n;
  }
  const proof = () => measure((a.proof ?? []).slice(-1).flatMap(([i]) => [...lines()].filter((l) => +l.dataset.mark === i).map((l) => ({ getClientRects: () => [...l.querySelectorAll('.lit')].map((b) => b.getBoundingClientRect()) }))));
  /** Which of the three could be won at all: without a marker or a hot mug there is nothing to miss. */
  const given = () => SEALS.map((s, i) => [...s, a.seals[i], i]).filter(([, , , , i]) => (i === 1 ? a.coffee !== 'none' || a.seals[1] : i === 2 ? a.can?.mark || a.seals[2] : true));

  /** What goes into the file. */
  function finding(quick = false) {
    if (slip) return;
    const n = a.answer;
    const who = { shown: 'found by Dom', covered: 'filed by Nell' }[a.state];
    slip = make(`slip${quick ? ' quick' : ''}`, `${clip()}<div class="found"><h3>${n ? `Breach of clause ${n}` : 'Kept'}${who ? `<small>, ${who}</small>` : ''}</h3><p>${lean(a.why ?? '')}</p></div>
      ${a.seals ? `<ul class="given">${given().map(([pic, yes, no, on]) => `<li class="${on ? 'on' : 'off'}">${wax(pic, on)}<span>${on ? yes : no}</span></li>`).join('')}</ul>` : ''}
      <footer>${a.paid ? `<span class="paid">${icon('pay')}<b>${a.paid}</b> paid</span>` : '<span></span>'}<button class="btn" data-next autofocus>${a.last ? (a.kind === 'file' ? 'Take it with you' : 'That was all') : 'Next case'}</button></footer>`, 'section');
    const px = rem();
    top.append(slip);
    const low = document.body.classList.contains('low');
    if (!low) {
      const s = sheet.getBoundingClientRect();
      const y = Math.min(s.bottom / px - 0.6, size[1] - 3 - slip.offsetHeight / px);
      slip.style.left = `${(s.left / px + 1.2).toFixed(2)}rem`;
      slip.style.top = `${y.toFixed(2)}rem`;
    }
    el.classList.add('is-over');
    $('.offer')?.remove();
    legends();
    if (quick) slip.querySelectorAll('.given li').forEach((l) => l.classList.add('pressed'));
    else play('paper', 0.4);
    if (!touched()) slip.querySelector('[data-next]').focus({ preventScroll: true });
    hops.add(slip, size[0] * 0.3, size[1] * 0.85, true);
  }
  function press(i) {
    const li = slip?.querySelectorAll('.given li')[i];
    if (!li) return;
    li.classList.add('pressed');
    if (li.classList.contains('on')) {
      play('seal', 0.8, 1 + i * 0.06);
      if (!still()) hops.jolt(size[0] * 0.4, size[1] * 0.85, 0.12);
    }
  }
  /** Clause 5, by itself. Nobody has touched it. */
  function stays() {
    const r = row(5);
    if (!r) return;
    r.classList.add('stays');
    const w = r.querySelector('.words');
    w.innerHTML = [...w.textContent].map((c, i) => `<b style="--i:${i}">${esc(c)}</b>`).join('').replace(/((?:<b[^>]*>[a-z]<\/b>){5})(?=<b[^>]*> <\/b><b[^>]*>a<\/b><b[^>]*>n<\/b><b[^>]*>y<\/b>)/, '<em>$1</em>');
    play('clause', 0.9);
  }
  /** Whoever has a view on it. Nell sticks hers on, everybody else says it. */
  function comment(quick = false) {
    const s = a.said;
    if (!s?.t || says.childElementCount) return;
    let e;
    if (s.k === 'nell') {
      e = sticky('nell', `<p>${lean(s.t)}</p>`, 'comment');
      play('sticky', 0.7);
    } else if (s.k === 'addie') {
      e = make('comment voice v-addie', `${icon('crane')}<p>${lean(s.t)}</p>`);
    } else {
      e = make('comment who', `<div class="voice v-people">${frame('people')}<p>${lean(s.t)}</p></div><div class="body">${face(s.k, s.w)}${tape(s.w)}</div>`);
    }
    if (quick) e.classList.add('quick');
    says.append(e);
    const v = e.querySelector('.v-people');
    if (v) {
      const b = e.querySelector('.face').getBoundingClientRect();
      fit(v, { to: [b.left + b.width * 0.5, b.top + b.height * 0.35] });
    }
    app.sound.voice?.say?.(s.t, { who: s.k });
    ui.talk.note(s.k, s.w ?? '', s.t);
  }
  /** All of it at once: when one is in a hurry, or comes back to a desk where it has happened already. */
  function finished(quick) {
    cues = [];
    el.classList.add('hurry');
    if (!post?.querySelector('.lit')) light_();
    if (quick && a.kind !== 'mine') {
      const s = hand.for(a.answer) ?? hand.all[0];
      const r = sheet.querySelector('.sheet').getBoundingClientRect();
      const t = hand.usual(s, a.answer);
      if (t && r.width) hand.print(s, t, 0.01, true);
      hand.wet.forEach((p) => p.dry());
      hand.stop(true);
    }
    proof();
    finding(true);
    if (a.kind === 'file' && !row(5)?.classList.contains('stays')) stays();
    slip.querySelectorAll('.given li').forEach((l) => l.classList.add('pressed'));
    comment(true);
  }
  function next() {
    if (going) return;
    if (cues.length && a.kind !== 'mine') return finished(false);
    going = true;
    play('paper', 0.6);
    const gone = () => {
      going = false;
      const b = ui.ask('desk next');
      if (b?.clauses) a = b;
      else {
        const c = ui.ask('desk');
        // No more today. The game takes the window away by itself.
        if (!c?.clauses || c.state !== 'open') return void (a.last || ui.done());
        a = c;
      }
      el.classList.remove('hurry');
      furnish();
      arm();
      deal(false);
      if (!touched()) ui.first(table);
    };
    if (still()) return gone();
    const all = [...table.children, slip, rule, ...says.children].filter(Boolean);
    all.forEach((e, i) => e.animate([{ transform: 'none', opacity: 1 }, { transform: `translate(${4 + i}rem, -62rem) rotate(${i % 2 ? 4 : -3}deg)`, opacity: 1 }], { duration: 300 + i * 26, easing: 'cubic-bezier(.6,0,.9,.5)', fill: 'forwards' }));
    setTimeout(gone, 330);
  }

  // ---------------------------------------------------------- The notice that comes back

  let strike = null;
  /** Two pages, two letters, and one's own stamp across the first of them. */
  function mine() {
    const f = a.first ?? { clauses: [], letter: [], stamped: 1 };
    const one = contract({ ...f, id: a.id, title: f.title ?? 'Page one', deed: f.deed ?? '', kind: 'case' }, { no: 'Case 4, page one', sign: false });
    const two = contract({ ...a, deed: a.deed }, { no: 'Case 4, page two', sign: false });
    two.classList.add('two');
    const was = letter({ id: '4', letter: f.letter, from: f.from ?? 'A passenger' });
    was.classList.add('was');
    post = letter(a);
    table.classList.add('three');
    const pages = make('pages');
    pages.append(one, two);
    table.append(pages, was, post);
    sheet = one;
    for (const c of table.querySelectorAll('.clause')) c.tabIndex = -1;
    const p = new Print('Breach', 'red', { seed: 12, lean: 0.4 }).dry();
    const box = make('strike', `<svg viewBox="0 0 ${p.wide.toFixed(2)} ${p.high}" aria-hidden="true"><path/></svg>${loop}`, 'button');
    box.setAttribute('aria-label', 'Your stamp, BREACH. Draw the pen through it');
    box.dataset.strike = '';
    box.prepend(p.el);
    box.style.width = `${p.wide}rem`;
    box.style.height = `${p.high}rem`;
    const li = one.querySelector(`li[data-n="${f.stamped}"]`);
    li.append(box);
    strike = { box, p, path: box.querySelector('path'), pts: [], done: false, t: -1 };
    pens();
  }
  /** One long stroke, by hand. */
  function pens() {
    const s = strike;
    const at = (e) => {
      const r = s.box.getBoundingClientRect();
      return [((e.clientX - r.left) / r.width) * s.p.wide, ((e.clientY - r.top) / r.height) * s.p.high];
    };
    s.box.addEventListener('pointerdown', (e) => {
      if (s.done || e.button > 0) return;
      e.preventDefault();
      s.box.setPointerCapture?.(e.pointerId);
      s.pts = [at(e)];
      s.on = true;
    });
    s.box.addEventListener('pointermove', (e) => {
      if (!s.on || s.done) return;
      s.pts.push(at(e));
      inked();
      const xs = s.pts.map((p) => p[0]);
      if (Math.max(...xs) - Math.min(...xs) > s.p.wide * 0.94) struck();
    });
    const up = () => {
      if (!s.on) return;
      s.on = false;
      const xs = s.pts.map((p) => p[0]);
      const long = Math.max(...xs) - Math.min(...xs);
      if (s.done) return;
      if (long > s.p.wide * 0.6) return struck();
      // A click means it as well, and then the pen does it by itself.
      if (long < 0.6) s.t = 0;
      else s.pts = [];
      inked();
    };
    s.box.addEventListener('pointerup', up);
    s.box.addEventListener('pointercancel', up);
    s.box.addEventListener('click', (e) => e.detail === 0 && !s.done && s.t < 0 && (s.t = 0));
  }
  const inked = () => strike.path.setAttribute('d', strike.pts.map(([x, y], i) => `${i ? 'L' : 'M'}${x.toFixed(2)} ${y.toFixed(2)}`).join(''));
  function struck() {
    const s = strike;
    if (s.done) return;
    s.done = true;
    s.box.classList.add('done');
    s.box.disabled = true;
    const b = ui.ask('desk strike');
    if (b?.state) a = b;
    hand.stop(false);
    legends();
    if (!touched()) hand.for(0)?.grip.focus({ preventScroll: true });
  }
  /** KEPT goes beside it, on the same page. */
  function beside() {
    const r = strike.box.getBoundingClientRect();
    const px = rem();
    return [r.left / px - 5, (r.top + r.height / 2) / px + 0.3];
  }

  // ---------------------------------------------------------- What one can do

  function legends() {
    const list = [];
    if (over_()) list.push(`<span>${fixed('Enter', 'A')} ${a.last ? 'Done' : 'Next'}</span>`);
    else if (a.kind === 'mine' && !strike?.done) list.push(`<span>${fixed('Enter', 'A')} One stroke through it</span>`);
    else {
      const n = rows().map((r) => +r.dataset.n);
      if (a.kind !== 'mine') list.push(`<span>${n.map((x) => `<i class="one">${fixed(x)}</i>`).join('')}${a.can?.kept ? `<i class="one">${fixed('0')}</i>` : ''} Choose</span>`);
      list.push(`<span>${kbd('F')} Stamp</span>`);
      if (a.can?.mark) list.push(`<span>${fixed('Tab', 'X')} Underline</span>`);
    }
    if (!over_()) list.push(`<span>${fixed('Esc', 'B')} Get up</span>`);
    legend.innerHTML = `<span class="feet">${list.join('')}</span>`;
  }
  const mark = (l) => {
    if (over_() || !a.can?.mark) return;
    const b = ui.ask(`desk mark ${l.dataset.mark}`);
    refresh(b?.clauses ? b : (ui.ask('desk') ?? a));
  };
  let sure = null;
  /** She has asked. One yes is polite, two are a yes. */
  function cover() {
    const n = $('.offer');
    if (!n || over_()) return;
    if (!sure) {
      sure = true;
      n.querySelector('.hand').innerHTML = '<p>Mine, then. No seals.</p>';
      n.classList.add('sure');
      return play('sticky', 0.5);
    }
    const b = ui.ask('desk cover');
    if (!b?.clauses) return;
    a = b;
    sure = null;
    n.remove();
    hand.stop(true);
    hand.demo(a.answer);
  }
  function offers() {
    $('.offer')?.remove();
    sure = null;
    const at = spots();
    if (!a.can?.cover || over_() || a.kind !== 'case') return;
    const n = make('offer sticky by-nell', '<div class="hand"><p>Shall I? N.</p></div>', 'button');
    n.dataset.cover = '';
    n.setAttribute('aria-label', 'Nell would do this one for you, without seals and without penalty');
    if (at.note) {
      n.foot = [5.4, 3];
      put(over, n, at.note, true);
    } else {
      n.classList.add('tab');
      over.append(n);
    }
  }

  el.addEventListener('pointerdown', () => (by = 'mouse'), true);
  el.addEventListener('pointermove', (e) => {
    if (e.movementX || e.movementY) by = 'mouse';
    if (torch) torch.at = [e.clientX / rem(), e.clientY / rem()];
  });
  el.addEventListener('click', (e) => {
    const b = e.target.closest?.('[data-clause], [data-mark], [data-next], [data-cover]');
    if (!b) return;
    const d = b.dataset;
    if (d.next !== undefined) next();
    else if (d.cover !== undefined) cover();
    else if (d.mark !== undefined) mark(b);
    else if (a.kind !== 'mine' && !over_()) hand.press(+d.clause);
  });
  el.addEventListener('focusin', (e) => {
    const t = e.target;
    if (torch) {
      const r = t.getBoundingClientRect();
      if (by === 'keys' && r.width) torch.at = [(r.left + r.width / 2) / rem(), (r.top + r.height / 2) / rem()];
    }
    // With keys the stamp goes wherever the cursor goes.
    if (by !== 'keys' || over_() || a.kind === 'mine') return;
    if (t.dataset.clause) hand.hang(+t.dataset.clause);
    else if (t.dataset.grip) hand.hang(0);
    else hand.back();
  });

  /** Columns of things the cursor can stand on: clauses and the green stamp, sentences, Nell. */
  const columns = () => [[...(a.kind === 'mine' ? [strike?.box] : rows().map((r) => r.querySelector('.clause'))), hand.all.find((s) => s.n === 0)?.grip], a.can?.mark && !over_() ? lines() : [], [$('.offer')]].map((c) => c.filter((x) => x && !x.disabled && x.offsetParent)).filter((c) => c.length);
  const was = [];
  function walk(dx, dy) {
    const all = columns();
    const now = document.activeElement;
    let c = all.findIndex((x) => x.includes(now));
    if (c < 0) return all[0]?.[0]?.focus({ preventScroll: true });
    let i = all[c].indexOf(now);
    was[c] = i;
    if (dy) i = (i + dy + all[c].length) % all[c].length;
    else {
      c = clamp(c + dx, 0, all.length - 1);
      i = all[c].includes(now) ? i : Math.min(was[c] ?? 0, all[c].length - 1);
    }
    all[c][i].focus({ preventScroll: true });
    play('point', 0.2);
  }

  function key(e, act) {
    by = 'keys';
    const now = document.activeElement;
    const yes = ['Enter', 'NumpadEnter', 'Space'].includes(e.code);
    if (over_() && !hand.busy) {
      if (yes || act === 'call' || act === 'use') {
        e.preventDefault();
        if (!e.repeat && (slip || cues.length < 2)) next();
        return true;
      }
      return false;
    }
    if (a.kind === 'mine' && !strike.done && (yes || act === 'call')) {
      e.preventDefault();
      if (!e.repeat && strike.t < 0) strike.t = 0;
      return true;
    }
    const clause = now?.dataset?.clause ? +now.dataset.clause : now?.dataset?.grip ? 0 : null;
    if (hand.key(e, act, clause)) {
      e.preventDefault();
      const n = /[0-9]$/.exec(e.code);
      // The cursor stays with the stamp.
      if (n && hand.held) (+n[0] ? row(+n[0])?.querySelector('.clause') : hand.for(0)?.grip)?.focus({ preventScroll: true });
      return true;
    }
    if (yes && now?.dataset?.mark !== undefined) {
      e.preventDefault();
      if (!e.repeat) mark(now);
      return true;
    }
    if (e.code === 'Tab') {
      e.preventDefault();
      const all = columns();
      const c = all.findIndex((x) => x.includes(now));
      if (all.length > 1) walk(c === all.length - 1 ? -all.length : 1, 0);
      return true;
    }
    const way = { ArrowDown: [0, 1], ArrowUp: [0, -1], ArrowRight: [1, 0], ArrowLeft: [-1, 0] }[e.code] ?? { back: [0, 1], forward: [0, -1], right: [1, 0], left: [-1, 0] }[act];
    if (way) {
      e.preventDefault();
      walk(...way);
      return true;
    }
    return false;
  }

  // ---------------------------------------------------------- Time

  function step(dt, h) {
    void h;
    if (innerWidth / rem() !== size[0] || innerHeight / rem() !== size[1]) {
      furnish();
      settle();
      hand.place();
      offers();
      if (slip) {
        slip.remove();
        slip = null;
        finding(true);
      }
      if (a.state === 'open' && a.ruler !== null && a.ruler !== undefined) refresh(a);
    }
    life += dt;
    hand.step(dt);
    const stop = hand.still > 0;
    if (!stop) {
      hops.step(dt);
      clock += dt;
      while (cues.length && clock >= cues[0][0]) cues.shift()[1]();
    }
    if (quake > 0 && !stop) {
      quake = Math.max(0, quake - dt * 3.4);
      const k = quake ** 2 * 0.42 * Math.cos((1 - quake) * 30);
      top.style.transform = quake ? `translateY(${k.toFixed(3)}rem)` : '';
    }
    if (ripple > 0) ripple = Math.max(0, ripple - dt / 1.1);
    const steams = !still() && (a.coffee === 'steaming' || a.coffee === 'warm');
    if (ripple > 0 || steams) {
      // Steam is slow, and nobody counts its pictures.
      pot.wait = (pot.wait ?? 0) - dt;
      if (pot.wait <= 0) {
        pot.again();
        pot.wait = 0.045;
      }
    }
    if (torch) {
      const k = still() ? 1 : 1 - Math.exp(-dt * 9);
      torch.now = torch.now.map((v, i) => v + (torch.at[i] - v) * k);
      torch.style.transform = `translate(${torch.now[0].toFixed(2)}rem, ${torch.now[1].toFixed(2)}rem)`;
    }
    if (strike && strike.t >= 0 && !strike.done) {
      strike.t += dt / (still() ? 0.05 : 0.62);
      const k = ease(0, 1, Math.min(1, strike.t));
      const w = strike.p.wide;
      strike.pts = Array.from({ length: 2 + Math.floor(k * 30) }, (_, i) => {
        const u = (i / 31) * (w + 1.6) - 0.8;
        return [u, strike.p.high * (0.6 - 0.14 * (u / w)) + 0.12 * Math.sin(u * 1.9)];
      });
      inked();
      if (strike.t >= 1) struck();
    }
    // The core tells nobody that the coffee has cooled. One has to look.
    asked += dt;
    if (asked > 0.5 && !over_() && !hand.busy && !going) {
      asked = 0;
      const b = ui.ask('desk');
      if (b?.clauses && b.id === a.id && b.state === a.state) refresh(b);
    }
  }

  furnish();
  top.append(says);
  arm();
  requestAnimationFrame(() => {
    furnish();
    deal(false);
    hand.place();
    offers();
    legends();
    if (!touched() && el.isConnected) (columns()[0]?.[0] ?? el).focus?.({ preventScroll: true });
  });

  return {
    el,
    step,
    key,
    /** X underlines. Everything else a gamepad does here, keys do as well. */
    pad(i) {
      by = 'keys';
      const now = document.activeElement;
      if (i !== 2) return false;
      if (now?.dataset?.mark !== undefined) mark(now);
      else walk(1, 0);
      return true;
    },
    close() {
      hand?.close();
    },
  };
}
