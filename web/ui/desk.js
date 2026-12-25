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
import { Print } from '../ink.js';
import { fixed, kbd, touched } from '../keys.js';
import { clip, deed, loop, seal, signature, sticky, tape } from '../paper.js';
import { calm, clamp, ease, esc, lean, make, shut, text, upper } from '../parts.js';
import { Stamping } from '../rubber.js';
import { handOf, letter, words } from './hands.js';
import { biscuit, cake, marker, mug, pencil, rem, stand, steam, tray } from './things.js';
import { light, MOODS, wood } from './top.js';

const DAYS = { mon: 'Monday', tue: 'Tuesday', wed: 'Wednesday', thu: 'Thursday', fri: 'Friday' };
/** What a seal is given for. It is there or it is not, and either way it says what it would have been. */
const SEALS = [['', 'First try', 'Second try'], ['cup', 'Still steaming', 'Gone cold'], ['line', 'Proof marked', 'No proof marked']];
const PICS = { cup: icon('cup').replace(/^<svg[^>]*>|<\/svg>$/g, ''), line: '<path d="M3 4h18v3H3ZM3 10h12v3H3ZM1 16h22v5H1Z"/>' };
const wax = (pic, on) => seal(1, on ? 'known' : 'torn', '', PICS[pic] ?? '').replace(/role="img" aria-label="[^"]*"/, 'aria-hidden="true"');
/** How long one letter of the proof takes to light up, in seconds. */
const LIT = 0.024;

// ------------------------------------------------------------ Everything on it can jump

/** When something heavy comes down, each thing jumps in its own way: paper sails, and mugs do not. */
class Hops {
  constructor() {
    this.all = [];
  }
  add(el, x, y, paper = false) {
    this.all = this.all.filter((t) => t.el !== el);
    this.all.push({ el, x, y, paper, z: 0, v: 0, a: 0, w: 0, wait: -1, kick: 0 });
  }
  /** Something came down at `x`, `y`. It is felt later and less the further away one stands. */
  jolt(x, y, force) {
    this.all.forEach((t, i) => {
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
      t.v -= (t.paper ? (t.v < 0 ? 9 : 34) : 46) * dt;
      if (t.paper) t.v = Math.max(t.v, -1.5);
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
  return two ? [two[1], two[2]].map((n) => [upper(n), upper(n)]) : [];
}
/** The contract, with nothing on it yet. `a` is what the core says about a case, or about one half of case 4b. */
function contract(a, { no = '', old = false, sign = true } = {}) {
  const both = sign && a.clauses.length < 5 ? parties(a.deed ?? '') : [];
  const el = deed({
    kind: parseInt(a.id, 10) === 16 ? 'oath' : 'contract',
    no,
    title: a.title,
    sub: a.deed,
    clauses: a.clauses.map(({ n, t }) => ({ n, t })),
    pick: true,
    foot: both.map(([role, name]) => `<span class="party">${signature(name)}<small>${esc(role)}</small></span>`).join(''),
  });
  el.classList.toggle('aged', old);
  for (const n of el.querySelectorAll('.clause .no')) n.insertAdjacentHTML('beforeend', loop);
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
  // The right shoulder of a gamepad stamps, see pad.js.
  el.dataset.stamps = '';
  const [top, ground, lies, table, over, says, legend] = ['.top', '.ground', '.lies', '.table', '.over', '.says', '.legend'].map((s) => el.querySelector(s));

  const hops = new Hops();
  let hand = null;
  /** The contract and the letter that belong to this case. */
  let sheet = null;
  let post = null;
  let pot = null;
  let watch = null;
  let rule = null;
  let slip = null;
  let torch = null;
  /** The pen, on the day when one's own notice comes back. */
  let pen = null;
  /** What is still to happen after a stamp: `[seconds, f]`, and how far that has got. */
  let cues = [];
  let clock = 0;
  /** How hard the whole desk still shakes, and the coffee in the mug. */
  let quake = 0;
  let ripple = 0;
  let life = 0;
  let asked = 0;
  /** What was used last. Only keys carry the stamp along with the cursor. */
  let by = 'mouse';
  /** The picture, in rems. */
  let size = [0, 0];
  let going = false;
  let sure = false;

  const lines = () => [...(post?.querySelectorAll('.line') ?? [])];
  const rows = () => [...(sheet?.querySelectorAll('li[data-n]') ?? [])];
  const row = (n) => rows().find((r) => +r.dataset.n === n);
  const over_ = () => a.state !== 'open';
  const mine = () => a.kind === 'mine';

  // ---------------------------------------------------------- Where everything is

  /** How much of the picture the edge of a phone takes away, in rems. */
  function notch(side) {
    const probe = make('');
    probe.style.cssText = `position:absolute;width:var(--${side});height:0`;
    el.append(probe);
    const w = probe.offsetWidth / rem();
    probe.remove();
    return w;
  }
  /**
   * In rems from the middle of the picture. `wide` has something on both sides of the papers, `tall` above them, and
   * on a phone there are the papers and the stamps, and everything else is a flag on the edge of a sheet.
   */
  function spots() {
    const [w, h] = size;
    const [x, y] = [w / 2, h / 2];
    const kind = w > 90 ? 'wide' : h > 53 ? 'tall' : 'low';
    if (kind === 'low') {
      const right = x - notch('sr') - 0.4;
      const small = h < 40 ? 0.82 : 0.92;
      return { kind, small, blotter: [w - 1.2, h + 6, 0], red: [4.3 + 7 * small, y - 5 * small], green: [4.8 + 19.4 * small, y - 5 * small], mug: [Math.min(28.4, right - 2.6), y - 3.2, 0.55], right };
    }
    const edge = Math.min(x, 52);
    const all = { kind, small: 1, blotter: [Math.min(72, w - 3), Math.min(45.6, h - 6), 0.9], red: [12.6, Math.min(y - 8.4, 19.4)], green: [26.6, Math.min(y - 8.4, 19.4)] };
    if (kind === 'tall') return { ...all, mug: [x - 6.6, -y + 8.6, 0.9], calendar: [-x + 7.4, -y + 7.8], note: [-9, -y + 4.6], thing: [8, -y + 6] };
    return { ...all, mug: [edge - 7.6, -12.5, 1.12], calendar: [-edge + 7.6, -17], tray: [-edge + 5.8, 4.5], watch: [-edge + 7.4, 21.2], note: [edge - 7.8, 1.6], thing: [edge - 7.6, 17], pencil: [-3, Math.max(-y + 2.6, -24.8)] };
  }
  /** Puts something down with its foot at `x`, `y`. */
  function put(box, thing, [x, y], paper = false) {
    const e = thing.el ?? thing;
    const [u, v] = thing.foot ?? [0, 0];
    const [X, Y] = [size[0] / 2 + x, size[1] / 2 + y];
    e.style.left = `${(X - u).toFixed(2)}rem`;
    e.style.top = `${(Y - v).toFixed(2)}rem`;
    box.append(e);
    hops.add(e, X, Y, paper);
    return thing;
  }

  /** Everything but the papers and the stamps. Drawn again when the window has changed its size. */
  function furnish() {
    const px = rem();
    size = [innerWidth / px, innerHeight / px];
    const at = spots();
    const mood = a.kind === 'file' ? 'file' : a.day;
    el.dataset.mood = mood in MOODS ? mood : 'tue';
    el.dataset.room = at.kind;
    hops.all = [];
    watch = null;
    lies.replaceChildren();
    over.replaceChildren();
    // Four sheets of paper need all the room there is.
    const four = mine() && at.kind === 'wide';
    ground.replaceChildren(wood(...size, { blotter: four ? [88, at.blotter[1], 0.9] : at.blotter }));
    pot = put(lies, coffee(at.mug[2]), four ? [at.mug[0] - 0.6, -size[1] / 2 + 5.4] : at.mug);
    rule = make('ruler', tape('Nell'));
    rule.hidden = true;
    over.append(rule);
    if (!four && at.calendar) {
      put(lies, calendar(), at.calendar, true);
      if (at.tray && a.of > 1) put(lies, stand(tray(Array.from({ length: Math.max(0, a.of - a.i - 1) }, (_, i) => `${a.of - i}`)), { w: 19, h: 23, x: 8, y: 11 }), at.tray);
      if (at.watch && a.time) watch = put(lies, wrist(), at.watch);
      if (at.pencil) put(lies, stand(pencil(), { w: 16, h: 3, y: 1.6 }), at.pencil);
      gifts(at.thing, at.kind === 'wide');
    }
    shine(mood);
  }

  /** The tear-off calendar. One line a day, and that is all anybody is ever told. */
  function calendar() {
    const e = make(`calendar${a.motto ? '' : ' blank'}`, `<div class="block"><b>${a.motto ? (DAYS[a.day] ?? '').slice(0, 3) : ''}</b><p>${lean(a.motto ?? '')}</p></div>`);
    e.foot = [5.8, 6.4];
    return e;
  }
  /** What is new on the desk today, with a word from whoever put it there. */
  function gifts([x, y], words) {
    const it = a.kind === 'file' ? null : { wed: [marker(), { w: 12, h: 4, y: 2.2 }, 5], thu: [biscuit(), { w: 8, h: 8, y: 4.4 }, 0], fri: [cake(), { w: 14, h: 14, y: 8 }, words ? -4.6 : 0] }[a.day];
    if (it) put(lies, stand(it[0], it[1]), [x, y + it[2]]);
    if (!a.new?.t || !words) return;
    const note = sticky(a.new.k, `<p>${lean(a.new.t)}</p>`, 'gift');
    note.foot = [6.2, 4.4];
    put(over, note, [x, y + ({ fri: 5.6, wed: -2 }[a.day] ?? 0)], true);
  }
  function coffee(k) {
    const it = stand([], {
      w: 12, h: 15, x: 5.2, y: 10.4, k, dark: 0.3,
      over(g) {
        mug(g, a.coffee ?? 'none', ripple);
        // On the last evening the steam stands still.
        const much = { steaming: 1, warm: 0.5 }[a.coffee] ?? (a.day === 'free' && a.coffee === 'none' ? 1 : 0);
        if (!much) return;
        g.translate(0, -2.5);
        steam(g, still() || a.coffee === 'none' ? 1.3 : life, much);
      },
    });
    it.el.setAttribute('role', 'img');
    it.el.removeAttribute('aria-hidden');
    return it;
  }
  /** A wristwatch, taken off because it scratches the paper. */
  function wrist() {
    const e = make('watch', `<svg viewBox="-60 -110 120 220" aria-hidden="true"><path class="band" d="M-24-52-20-108H20L24-52ZM-24 52-19 104Q0 112 19 104L24 52Z"/><path class="stitch" d="M-17-56-14-104M17-56 14-104M-17 56-13 100M17 56 13 100"/><circle class="case" r="52"/><circle class="dial" r="43"/>${Array.from({ length: 12 }, (_, i) => `<path class="tick" d="M0-${i % 3 ? 36 : 32}V-40" transform="rotate(${i * 30})"/>`).join('')}<path class="hour" d="M0 7V-22"/><path class="minute" d="M0 9V-34"/><circle class="pin" r="3.600"/><path class="crown" d="M52-6h8V6h-8Z"/></svg><span class="sr"></span>`);
    e.foot = [3.7, 6.8];
    return e;
  }
  function shine(mood) {
    top.querySelectorAll(':scope > .light, :scope > .torch').forEach((x) => x.remove());
    const was = torch;
    torch = null;
    if (!MOODS[mood]?.torch) return top.append(light(mood, ...size));
    torch = make('torch');
    torch.at = was?.at ?? [size[0] / 2 - 8, size[1] / 2];
    torch.now = was?.now ?? [...torch.at];
    top.append(torch);
  }

  // ---------------------------------------------------------- A case comes in

  function deal(quick) {
    table.replaceChildren();
    table.className = 'table';
    says.replaceChildren();
    el.classList.remove('is-over', 'hurry');
    slip?.remove();
    slip = pen = null;
    cues = [];
    el.classList.toggle('is-mine', mine());
    if (mine()) fetched();
    else {
      sheet = contract(a, { no: a.kind === 'file' ? 'Filed three years ago' : parseInt(a.id, 10) === 16 ? '' : `Case ${a.id}`, old: a.kind === 'file' });
      post = letter(a, { pick: a.can?.mark });
      table.append(sheet, post);
    }
    settle();
    flags();
    if (!quick && !still())
      [...table.children].forEach((e, i) => e.animate([{ transform: `translate(${i ? 58 : -64}rem, ${i ? -4 : 3}rem) rotate(${i ? 5 : -6}deg)` }, { transform: 'none' }], { duration: 430 + i * 70, delay: i * 110, easing: 'cubic-bezier(.16,.84,.3,1)', fill: 'backwards' }));
    if (!quick) play('paper', 0.5);
    for (const c of a.clauses) if (c.why) row(c.n)?.append(why(c.why));
    refresh(a);
    if (over_()) finished(true);
  }
  /** From now on nothing on the table moves only because something on it has grown. */
  function settle() {
    const px = rem();
    const all = [...table.children];
    table.style.alignItems = table.style.alignContent = '';
    for (const c of all) c.style.marginTop = '';
    const at = spots();
    // A letter has to end where the stamps begin.
    const floor = (size[1] / 2 + at.red[1] - 5.2 * at.small) * px;
    const tops = all.map((c) => {
      const r = c.getBoundingClientRect();
      return c.classList.contains('missive') ? Math.max(0.5 * px, Math.min(r.top, floor - r.height)) : Math.max(0.4 * px, r.top);
    });
    table.style.alignItems = table.style.alignContent = 'start';
    all.forEach((c, i) => {
      c.style.marginTop = `${((tops[i] - c.getBoundingClientRect().top) / px).toFixed(3)}rem`;
      const b = c.getBoundingClientRect();
      hops.add(c, (b.left + b.width / 2) / px, (b.top + b.height / 2) / px, true);
    });
  }
  /** Where there is no room beside the papers, the day and Nell stick out of the contract. */
  function flags() {
    el.querySelectorAll('.stickers, .nells, .peek').forEach((x) => x.remove());
    sure = false;
    const at = spots();
    const asks = a.can?.cover && !over_() && a.kind === 'case';
    const ask = (cls) => {
      const n = make(`nells ${cls}`, '<span class="hand by-nell">Shall I? N.</span>', 'button');
      n.dataset.cover = '';
      n.setAttribute('aria-label', 'Nell would do this one for you, without seals and without penalty');
      return n;
    };
    if (at.note) {
      if (!asks) return;
      const n = ask('sticky by-nell');
      n.foot = [5.4, 3];
      return void put(over, n, at.note, true);
    }
    const box = make('stickers');
    if (asks) box.append(ask('sticker'));
    if (a.motto) {
      const d = make('sticker today', `${(DAYS[a.day] ?? '').slice(0, 3)}`, 'button');
      d.dataset.today = '';
      d.setAttribute('aria-label', `${DAYS[a.day]}: ${a.motto}`);
      box.append(d);
      if (!a.i && !over_() && a.tries === 0) today();
    }
    // As far out as there is room above it.
    box.style.top = `${-Math.min(1.7, sheet.getBoundingClientRect().top / rem() - 0.3).toFixed(2)}rem`;
    sheet.append(box);
  }
  /** The calendar, held up for a moment. */
  function today() {
    if (el.querySelector('.peek')) return el.querySelector('.peek').remove();
    const p = make('peek', '', 'button');
    p.dataset.today = '';
    p.tabIndex = -1;
    p.append(calendar());
    top.append(p);
    cues.push([clock + 3.4, () => p.remove()]);
  }

  /** Whatever the core says has changed: coffee, ruler, underlined sentences. */
  function refresh(b) {
    a = b;
    if (pot.how !== a.coffee) {
      pot.how = a.coffee;
      pot.again();
      pot.el.setAttribute('aria-label', { steaming: 'Coffee, steaming', warm: 'Coffee, warm', cold: 'Coffee, cold' }[a.coffee] ?? 'Coffee, from yesterday');
    }
    if (watch) {
      const [h, m] = String(a.time ?? '9:00').split(':').map(Number);
      watch.style.setProperty('--h', h * 30 + m / 2);
      watch.style.setProperty('--m', h * 360 + m * 6);
      text(watch.lastElementChild, a.time ?? '');
    }
    lines().forEach((l) => {
      const on = (a.marked ?? []).includes(+l.dataset.mark);
      l.classList.toggle('marked', on);
      if (l.hasAttribute('aria-pressed')) l.setAttribute('aria-pressed', on);
    });
    if (over_()) return;
    if (Number.isInteger(a.ruler)) measure([...(lines()[a.ruler]?.getClientRects() ?? [])]);
    else rule.hidden = true;
  }
  /** Nell's ruler comes in from her side of the partition and lies down under the lowest of these. */
  function measure(all) {
    all = all.filter((r) => r.width > 2);
    if (!all.length) return;
    const low = all.reduce((x, r) => (r.bottom > x.bottom ? r : x));
    const px = rem();
    const p = post.getBoundingClientRect();
    const first = rule.hidden;
    rule.style.left = `${(p.left / px - 0.8).toFixed(2)}rem`;
    rule.style.width = `${(p.width / px + 6.6).toFixed(2)}rem`;
    rule.style.top = `${(low.bottom / px - 0.12).toFixed(2)}rem`;
    rule.hidden = false;
    if (!first) return;
    play('ruler', 0.6);
    if (!still()) rule.animate([{ transform: 'translateX(48rem)' }, { transform: 'translateX(-.5rem)', offset: 0.86 }, { transform: 'none' }], { duration: 520, easing: 'cubic-bezier(.2,.8,.3,1)', fill: 'backwards' });
  }

  // ---------------------------------------------------------- Stamping

  function arm() {
    hand?.close();
    const place = (k) => () => spots()[k].map((v, i) => size[i] / 2 + v);
    const red = { word: 'Breach', kind: 'red', home: place('red'), pad: true };
    const green = { word: 'Kept', kind: 'green', n: 0, home: place('green'), pad: true };
    hand = new Stamping(ui, top, {
      stamps: mine() ? [green] : a.can?.kept ? [red, green] : [red],
      sheet: () => sheet?.querySelector('.sheet'),
      clauses: rows,
      hit,
      after,
      jolt(x, y, f) {
        hops.jolt(x, y, f * 0.9);
        if (!still()) quake = Math.max(quake, f * (app.settings.shake ?? 1));
        if (f > 0.3) ripple = 1;
      },
      beside: mine() ? beside : null,
      scale: () => spots().small,
    });
    if (over_() || mine()) hand.stop(true);
  }
  /** The moment of contact. The core knows whether it was right. */
  function hit(n) {
    const b = ui.ask(`desk stamp ${n}`);
    if (b?.state) a = b;
    return a.state === 'solved';
  }
  /** The stamp has let go. Either the letter has something to say about it, or the paper has. */
  function after(n, took) {
    if (took) return reveal();
    const box = n ? row(n) : sheet.querySelector('.sheet');
    const t = n ? a.clauses.find((c) => c.n === n)?.why : a.unkept;
    // No, says the clause.
    if (n && !still()) box.animate([0, -0.5, 0.42, -0.3, 0.16, 0].map((x) => ({ transform: `translateX(${x}rem)` })), { duration: 460, easing: 'ease-out' });
    if (t) {
      box.querySelector(':scope > .why')?.remove();
      box.append(why(t));
      box.lastElementChild.classList.add('new');
    }
    refresh(a);
    if (!over_()) return;
    // That was the second time. Somebody else does it, aloud.
    hand.stop(true);
    clock = 0;
    cues = [[1.05, () => hand.demo(a.answer)]];
  }

  // ---------------------------------------------------------- What it was

  /** The deciding words light up letter by letter, in order, and everything else follows from that. */
  function reveal() {
    hand.stop(true);
    refresh(a);
    // One lays the torch aside, and there is light for everything.
    torch?.classList.add('aside');
    const n = lightUp();
    const end = Math.max(0.75, 0.46 + n * LIT);
    const seals = a.seals ? given().length : 0;
    clock = 0;
    cues = Array.from({ length: Math.ceil(n / 2) }, (_, i) => [0.12 + 2 * i * LIT, () => play('point', 0.3, 0.9 + (1.4 * i) / n)]);
    cues.push([end - 0.24, prove], [end, finding], ...Array.from({ length: seals }, (_, i) => [end + 0.42 + i * 0.27, () => press(i)]));
    if (a.kind === 'file') cues.push([end + 0.5, stays]);
    cues.push([end + 0.5 + seals * 0.27, comment]);
    cues.sort((x, y) => x[0] - y[0]);
  }
  /** Splits the proof into letters, each with its turn. Gives back how many there are. */
  function lightUp() {
    let n = 0;
    for (const [i, from, to] of a.proof ?? []) {
      const l = lines()[i];
      if (!l) continue;
      l.innerHTML = words(a.letter[i], handOf(a.id, a.kind).hand, i * 13 + 5, [from, to], n);
      n = Math.max(n, ...[...l.querySelectorAll('.proof')].map((b) => +b.style.getPropertyValue('--i') + 1));
    }
    post.style.setProperty('--lit', `${LIT}s`);
    return n;
  }
  const prove = () => measure([...post.querySelectorAll('.proof')].map((b) => b.getBoundingClientRect()));
  /** Which of the three could be won at all: without a marker or a hot mug there is nothing to miss. */
  const given = () => SEALS.map((s, i) => [...s, a.seals[i]]).filter((s, i) => (i === 1 ? a.coffee !== 'none' || a.seals[1] : i === 2 ? a.can?.mark || a.seals[2] : true));

  /** What goes into the file. */
  function finding() {
    if (slip) return;
    const who = { shown: 'by Dom', covered: 'by Nell' }[a.state];
    slip = make(
      'finding',
      `${clip()}<header><h3>${a.answer ? `Breach of clause ${a.answer}` : 'Kept'}${who ? `<small>, ${who}</small>` : ''}</h3>${a.paid ? `<span class="paid">${icon('pay')}<b>${a.paid}</b> paid</span>` : ''}</header><p>${lean(a.why ?? '')}</p>
      <footer>${a.seals ? `<ul class="given">${given().map(([pic, yes, no, on]) => `<li class="${on ? 'on' : 'off'}">${wax(pic, on)}<span>${on ? yes : no}</span></li>`).join('')}</ul>` : '<span></span>'}<button class="btn" data-next>${a.last ? (a.kind === 'file' ? 'Take it with you' : 'That was all') : el.dataset.room === 'low' ? 'Next' : 'Next case'}</button></footer>`,
      'section'
    );
    top.append(slip);
    el.classList.add('is-over');
    el.querySelectorAll('.nells').forEach((x) => x.remove());
    legends();
    if (el.dataset.room !== 'low') {
      const px = rem();
      const four = mine() && el.dataset.room === 'wide';
      const s = (four ? table.querySelector('.was') : sheet).getBoundingClientRect();
      slip.style.left = `${(s.left / px + 1.2).toFixed(2)}rem`;
      slip.style.top = `${Math.min(s.bottom / px - 0.6, size[1] - 3 - slip.offsetHeight / px).toFixed(2)}rem`;
    }
    play('paper', 0.4);
    if (!touched()) slip.querySelector('[data-next]').focus({ preventScroll: true });
  }
  function press(i) {
    const li = slip?.querySelectorAll('.given li')[i];
    if (!li || li.classList.contains('pressed')) return;
    li.classList.add('pressed');
    if (!li.classList.contains('on')) return;
    play('seal', 0.8, 1 + i * 0.06);
    if (!still()) hops.jolt(size[0] * 0.4, size[1] * 0.85, 0.12);
  }
  /** Clause 5, by itself. Nobody has touched it. */
  function stays() {
    const w = row(5)?.querySelector('.words');
    if (!w || w.dataset.lit) return;
    w.dataset.lit = '';
    row(5).classList.add('stays');
    const at = w.textContent.indexOf('stays');
    w.innerHTML = [...w.textContent].map((c, i) => `<b class="${i >= at && i < at + 5 ? 'word' : ''}" style="--i:${i}">${esc(c)}</b>`).join('');
    play('clause', 0.9);
  }
  /** Whoever has a view on it. Nell sticks hers on, everybody else says it. */
  function comment() {
    const s = a.said;
    if (!s?.t || says.childElementCount) return;
    let e;
    if (s.k === 'nell') {
      e = sticky('nell', `<p>${lean(s.t)}</p>`, 'comment');
      play('sticky', 0.7);
    } else if (s.k === 'addie') e = make('comment voice v-addie', `${icon('crane')}<p>${lean(s.t)}</p>`);
    else e = make('comment who', `<div class="voice v-people">${frame('people')}<p>${lean(s.t)}</p></div><div class="body">${face(s.k, s.w)}${tape(s.w)}</div>`);
    // On a phone it must not lie on what has just been stamped.
    const r = el.dataset.room === 'low' && a.answer ? row(a.answer)?.getBoundingClientRect() : null;
    says.classList.toggle('up', !!r && r.bottom > innerHeight - 7.5 * rem());
    says.append(e);
    const v = e.querySelector('.v-people');
    if (v) {
      const b = e.querySelector('.face').getBoundingClientRect();
      fit(v, { to: [b.left + b.width * 0.5, b.top + b.height * 0.35] });
    }
    app.sound.voice?.say?.(s.t, { who: s.k });
    ui.talk.note(s.k, s.w ?? '', s.t);
  }
  /** All of it at once: for whoever is in a hurry, or comes back to a desk where it has happened already. */
  function finished(before = false) {
    cues = [];
    el.classList.add('hurry');
    torch?.classList.add('aside');
    if (!post.querySelector('.proof')) lightUp();
    if (before && !mine()) hand.printed(a.answer);
    prove();
    finding();
    if (a.kind === 'file') stays();
    slip.querySelectorAll('.given li').forEach((l) => l.classList.add('pressed'));
    comment();
  }
  function next() {
    if (going || hand.busy) return;
    if (cues.length) return finished();
    going = true;
    play('paper', 0.6);
    const gone = () => {
      going = false;
      const last = a.last;
      const b = ui.ask('desk next');
      const c = b?.clauses ? b : last ? null : ui.ask('desk');
      // No more today: the game takes the window away.
      if (!c?.clauses) return void ui.done();
      a = c;
      furnish();
      arm();
      deal(false);
      legends();
      if (!touched()) ui.first(table);
    };
    if (still()) return gone();
    [...table.children, slip, rule, ...says.children].filter(Boolean).forEach((e, i) => e.animate([{ transform: 'none' }, { transform: `translate(${4 + i}rem, -64rem) rotate(${i % 2 ? 4 : -3}deg)` }], { duration: 300 + i * 26, easing: 'cubic-bezier(.6,0,.9,.5)', fill: 'forwards' }));
    setTimeout(gone, 330);
  }

  // ---------------------------------------------------------- The notice that comes back

  /** Two pages, two letters, and one's own stamp across the first of them. */
  function fetched() {
    const f = a.first ?? { clauses: [], letter: [], stamped: 1 };
    const one = contract({ title: 'Page one', ...f, id: a.id }, { no: 'Case 4, page one', sign: false });
    const two = contract(a, { no: 'Case 4, page two', sign: false });
    two.classList.add('two');
    const was = letter({ id: '4', letter: f.letter, from: f.from ?? 'A passenger' });
    was.classList.add('was');
    post = letter(a);
    const pages = make('both');
    pages.append(one, two);
    table.classList.add('four');
    table.append(pages, was, post);
    sheet = one;
    for (const c of table.querySelectorAll('.clause')) c.tabIndex = -1;
    // Where the letters lie on top of each other, a tap on yesterday's brings it up.
    was.addEventListener('click', () => table.classList.add('back'));
    post.addEventListener('click', () => table.classList.remove('back'));
    const p = new Print('Breach', 'red', { seed: 12, lean: 0.4, high: 4.6 * spots().small }).dry();
    const box = make('strike', `<svg viewBox="0 0 ${p.wide.toFixed(2)} ${p.high}" aria-hidden="true"><path/></svg>${loop}`, 'button');
    box.setAttribute('aria-label', 'Your stamp, BREACH. Draw the pen through it');
    box.prepend(p.el);
    Object.assign(box.style, { width: `${p.wide}rem`, height: `${p.high}rem` });
    one.querySelector(`li[data-n="${f.stamped}"]`)?.append(box);
    pen = { box, path: box.querySelector('path'), wide: p.wide, high: p.high, pts: [], done: false, t: -1 };
    if (a.struck || over_()) {
      pen.pts = stroke(1);
      ink();
      struck(true);
    } else strokes();
  }
  const ink = () => pen.path.setAttribute('d', pen.pts.map(([x, y], i) => `${i ? 'L' : 'M'}${x.toFixed(2)} ${y.toFixed(2)}`).join(''));
  /** The first `k` of one long line, as a hand draws it that means it. */
  const stroke = (k) => Array.from({ length: 2 + Math.floor(k * 30) }, (_, i) => {
    const u = i / 31;
    return [u * (pen.wide + 1.6) - 0.8, pen.high * (0.62 - 0.16 * u) + 0.13 * Math.sin(u * 23)];
  });
  /** One long stroke, by hand. A click will do as well, and then the pen does it by itself. */
  function strokes() {
    const { box } = pen;
    let on = false;
    const at = (e) => {
      const r = box.getBoundingClientRect();
      return [((e.clientX - r.left) / r.width) * pen.wide, ((e.clientY - r.top) / r.height) * pen.high];
    };
    const long = () => Math.max(...pen.pts.map((p) => p[0])) - Math.min(...pen.pts.map((p) => p[0]));
    box.addEventListener('pointerdown', (e) => {
      if (pen.done || e.button > 0) return;
      e.preventDefault();
      box.setPointerCapture?.(e.pointerId);
      pen.pts = [at(e)];
      on = true;
    });
    box.addEventListener('pointermove', (e) => {
      if (!on || pen.done) return;
      pen.pts.push(at(e));
      ink();
      if (long() > pen.wide * 0.94) struck();
    });
    const up = () => {
      if (!on || pen.done) return;
      on = false;
      if (long() > pen.wide * 0.6) return struck();
      if (long() < 0.6) pen.t = 0;
      pen.pts = [];
      ink();
    };
    box.addEventListener('pointerup', up);
    box.addEventListener('pointercancel', up);
    box.addEventListener('click', (e) => e.detail === 0 && !pen.done && pen.t < 0 && (pen.t = 0));
  }
  function struck(before = false) {
    if (pen.done) return;
    pen.done = true;
    pen.box.classList.add('done');
    pen.box.disabled = true;
    if (before) return void (a.state === 'open' && hand.stop(false));
    const b = ui.ask('desk strike');
    if (b?.state) a = b;
    hand.stop(false);
    legends();
    if (!touched()) hand.for(0).grip.focus({ preventScroll: true });
  }
  /** KEPT goes beside it, on the same page. */
  function beside() {
    const r = pen.box.getBoundingClientRect();
    return [r.left / rem() - 5 * spots().small, (r.top + r.height / 2) / rem() + 0.3];
  }

  // ---------------------------------------------------------- What one can do

  function legends() {
    const caps = (list) => list.map((k) => `<i class="one">${fixed(k)}</i>`).join('');
    const list = over_()
      ? [`${fixed('Enter', 'A')} ${a.last ? 'Done' : 'Next'}`]
      : mine() && !pen?.done
        ? [`${fixed('Enter', 'A')} One stroke through it`, `${fixed('Esc', 'B')} Get up`]
        : [`${caps([...(mine() ? [] : a.clauses.map((c) => c.n)), ...(a.can?.kept || mine() ? [0] : [])])} Choose`, `${kbd('F')} Stamp`, ...(a.can?.mark ? [`${fixed('Tab', 'X')} Underline`] : []), `${fixed('Esc', 'B')} Get up`];
    legend.innerHTML = `<span class="feet">${list.map((x) => `<span>${x}</span>`).join('')}</span>`;
  }
  function mark(l) {
    if (over_() || !a.can?.mark) return;
    const b = ui.ask(`desk mark ${l.dataset.mark}`);
    refresh(b?.clauses ? b : (ui.ask('desk') ?? a));
  }
  /** She has asked. One yes is polite, two are a yes. */
  function cover() {
    const n = el.querySelector('.nells');
    if (!n || over_() || hand.busy) return;
    if (!sure) {
      sure = true;
      n.classList.add('sure');
      n.querySelector('.hand').textContent = 'Mine, then. No seals.';
      return play('sticky', 0.5);
    }
    const b = ui.ask('desk cover');
    if (!b?.clauses) return;
    a = b;
    n.remove();
    hand.stop(true);
    hand.demo(a.answer);
  }

  const shines = (e) => torch && !over_() && (torch.at = [e.clientX / rem(), e.clientY / rem()]);
  el.addEventListener(
    'pointerdown',
    (e) => {
      by = 'mouse';
      shines(e);
    },
    true
  );
  el.addEventListener('pointermove', (e) => {
    if (e.movementX || e.movementY) by = 'mouse';
    shines(e);
  });
  el.addEventListener('click', (e) => {
    const b = e.target.closest?.('[data-clause], [data-mark], [data-next], [data-cover], [data-today]');
    if (!b) return;
    const d = b.dataset;
    if ('next' in d) next();
    else if ('cover' in d) cover();
    else if ('today' in d) today();
    else if ('mark' in d) mark(b);
    else if (!mine() && !over_()) hand.press(+d.clause);
  });
  el.addEventListener('focusin', ({ target: t }) => {
    if (by !== 'keys') return;
    const r = t.getBoundingClientRect();
    if (torch && r.width && !over_()) torch.at = [(r.left + r.width / 2) / rem(), (r.top + r.height / 2) / rem()];
    // With keys the stamp goes wherever the cursor goes.
    if (over_() || (mine() && !pen.done)) return;
    if (t.dataset.clause && !mine()) hand.hang(+t.dataset.clause);
    else if (t.dataset.grip) hand.hang(0);
    else hand.back();
  });

  /** Columns of things the cursor can stand on: the clauses and KEPT, the sentences, and Nell. */
  const columns = () =>
    [[...(mine() ? [pen?.box] : rows().map((r) => r.querySelector('.clause'))), hand.for(0)?.grip], a.can?.mark ? lines() : [], [...el.querySelectorAll('.sticker, .nells')]].map((c) => c.filter((x) => x && !x.disabled && x.offsetParent)).filter((c) => c.length);
  /** Where the cursor last stood in each of them. */
  const stood = [];
  function walk(dx, dy) {
    const all = columns();
    const now = document.activeElement;
    let c = all.findIndex((x) => x.includes(now));
    if (c < 0) return all[0]?.[0]?.focus({ preventScroll: true });
    stood[c] = all[c].indexOf(now);
    if (dx) {
      const to = clamp(c + dx, 0, all.length - 1);
      if (to === c) return;
      c = to;
    }
    const n = all[c].length;
    const i = dx ? Math.min(stood[c] ?? 0, n - 1) : (stood[c] + dy + n) % n;
    all[c][i].focus({ preventScroll: true });
    play('point', 0.2);
  }

  function key(e, act) {
    by = 'keys';
    const now = document.activeElement;
    const yes = ['Enter', 'NumpadEnter', 'Space'].includes(e.code);
    const used = () => (e.preventDefault(), true);
    if (over_()) {
      if (!yes && act !== 'call' && act !== 'use') return false;
      // While somebody else still has the stamp, one can only watch.
      if (!e.repeat && (slip || post.querySelector('.proof'))) next();
      return used();
    }
    if (mine() && !pen.done && (yes || act === 'call')) {
      if (!e.repeat && pen.t < 0) pen.t = 0;
      return used();
    }
    if (hand.key(e, act, now?.dataset?.clause && !mine() ? +now.dataset.clause : now?.dataset?.grip ? 0 : null)) {
      // The cursor stays with the stamp.
      const n = /[0-9]$/.exec(e.code)?.[0];
      if (n && hand.held) (+n ? row(+n)?.querySelector('.clause') : hand.for(0)?.grip)?.focus({ preventScroll: true });
      return used();
    }
    if (yes && now?.dataset?.mark !== undefined) {
      if (!e.repeat) mark(now);
      return used();
    }
    if (e.code === 'Tab') {
      const all = columns();
      if (all.length > 1) walk(all.at(-1).includes(now) ? -all.length : 1, 0);
      return used();
    }
    const way = { ArrowDown: [0, 1], ArrowUp: [0, -1], ArrowRight: [1, 0], ArrowLeft: [-1, 0] }[e.code] ?? { back: [0, 1], forward: [0, -1], right: [1, 0], left: [-1, 0] }[act];
    if (!way) return false;
    walk(...way);
    return used();
  }

  // ---------------------------------------------------------- Time

  /** The picture has another size, or the letters have. */
  function resize() {
    furnish();
    hand.place();
    settle();
    flags();
    if (over_() && slip) {
      slip.remove();
      slip = null;
      says.replaceChildren();
      finished();
    } else refresh(a);
  }
  function step(dt) {
    const px = rem();
    if (innerWidth / px !== size[0] || innerHeight / px !== size[1]) resize();
    life += dt;
    hand.step(dt);
    // While the stamp is down for the first sixty milliseconds, nothing else moves either.
    if (hand.still > 0) return;
    hops.step(dt);
    clock += dt;
    while (cues.length && clock >= cues[0][0]) cues.shift()[1]();
    if (quake > 0) {
      quake = Math.max(0, quake - dt * 3.4);
      top.style.transform = quake ? `translateY(${(quake ** 2 * 0.42 * Math.cos((1 - quake) * 30)).toFixed(3)}rem)` : '';
    }
    ripple = Math.max(0, ripple - dt / 1.1);
    if (ripple || (!still() && (a.coffee === 'steaming' || a.coffee === 'warm'))) {
      // Steam is slow, and nobody counts its pictures.
      pot.wait = (pot.wait ?? 0) - dt;
      if (pot.wait <= 0) {
        pot.again();
        pot.wait = 0.045;
      }
    }
    if (torch) {
      const k = still() ? 1 : 1 - Math.exp(-dt * 9);
      if (over_()) torch.at = [size[0] / 2, size[1] / 2 - 2];
      storm(dt);
      torch.now = torch.now.map((v, i) => v + (torch.at[i] - v) * k);
      torch.style.transform = `translate(${torch.now.map((v) => `${v.toFixed(2)}rem`).join()})`;
    }
    if (pen && pen.t >= 0 && !pen.done) {
      pen.t += dt / (still() ? 0.05 : 0.62);
      pen.pts = stroke(ease(0, 1, pen.t));
      ink();
      if (pen.t >= 1) struck();
    }
    // The core tells nobody that the coffee has cooled. One has to look.
    asked += dt;
    if (asked < 0.5 || over_() || hand.busy || going) return;
    asked = 0;
    const b = ui.ask('desk');
    if (b?.clauses && b.id === a.id && b.state === a.state) refresh(b);
  }

  /** Outside it is still Wednesday. */
  function storm(dt) {
    torch.next = (torch.next ?? 7) - dt;
    if (torch.next > 0) return;
    torch.next = 11 + 14 * Math.random();
    if (still() || !app.settings.flash) return;
    torch.animate([{ opacity: 1 }, { opacity: 0.35, offset: 0.12 }, { opacity: 0.8, offset: 0.3 }, { opacity: 0.45, offset: 0.42 }, { opacity: 1 }], { duration: 620 });
    setTimeout(() => el.isConnected && play('thunder', 0.3), 900);
  }

  // The style sheets need the window in the page before anything can be measured.
  furnish();
  arm();
  requestAnimationFrame(() => {
    if (!el.isConnected) return;
    furnish();
    hand.place();
    deal(false);
    legends();
    if (!touched()) columns()[0]?.[0]?.focus({ preventScroll: true });
  });

  return {
    el,
    step,
    key,
    /** X underlines. Everything else a gamepad does here, keys do as well. */
    pad(i) {
      by = 'keys';
      if (i !== 2) return false;
      const now = document.activeElement;
      if (now?.dataset?.mark !== undefined) mark(now);
      else if (a.can?.mark && !over_()) lines()[0]?.focus({ preventScroll: true });
      return true;
    },
    close: () => hand?.close(),
  };
}
