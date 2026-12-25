// The meeting. Gwen presents, everybody nods, and one has a single button: the one that is the guard at night. Nod as
// her pointer hits the board, and never at an offer, because in this building a nod counts as a signature.
//
// The law is docs/research/05-office-games.md, part 4; the data are `meet` in docs/PROTOCOL.md. The room is drawn by the
// engine and the core judges the nods. What happens here happens by the clock of beat.js: her sentence, in syllables, the
// ring that closes round the place she will hit, the glint, the tock, and the moment at which a key went down.
import { fit, frame } from '../balloon.js';
import { Beat } from '../beat.js';
import { luck } from '../crack.js';
import { icon } from '../icons.js';
import { Print } from '../ink.js';
import { kbd, touched } from '../keys.js';
import { clip, signature, sticky } from '../paper.js';
import { away, calm, clamp, ease, esc, face as font, lean, make, tone } from '../parts.js';
import { closing, ring } from '../ring.js';
import { dim, draw, shadow } from '../toy.js';
import { biscuit, rem, stand } from './things.js';

/** The glint comes so long before the tap, by day and by night. It never lies. */
const GLINT = 0.27;
/** How long before the tap a sentence stands there, at most, and how long after the one before. */
const [EARLY, REST] = [4, 0.85];
const DAYS = { mon: 'Monday', tue: 'Tuesday', wed: 'Wednesday', thu: 'Thursday', fri: 'Friday' };

// ------------------------------------------------------------ A sentence as she says it

/** Where the syllables of a word begin and end. English will not be pinned down, but nobody has to understand her. */
function syllables(word) {
  const all = [...word.matchAll(/[aeiouy]+/gi)];
  if (all.length > 1 && /[^aeiouyl]e$/i.test(word)) all.pop();
  if (!all.length) return [[0, word.length, 'e']];
  return all.map((m, i) => {
    const from = i ? cut(all[i - 1], m) : 0;
    return [from, i + 1 < all.length ? cut(m, all[i + 1]) : word.length, m[0][0].toLowerCase()];
  });
}
const cut = (a, b) => a.index + a[0].length + Math.floor((b.index - a.index - a[0].length) / 2);

/**
 * Gives every syllable of a line its second. Whatever comes before the tap has been said when the arm goes back, and
 * the word in bold falls on the tap itself. `after` is when the line before it was over.
 */
function score(line, after, seed) {
  const from = Math.max(after + REST, line.t - EARLY, 0.2);
  const die = luck(seed + 3);
  const tapOf = (at) => line.taps.findIndex(([a, b]) => at >= a && at < b);
  const all = [];
  for (const w of line.text.matchAll(/[\p{L}\p{N}\u2019'-]+/gu))
    for (const [a, b, vowel] of syllables(w[0])) all.push({ a: w.index + a, b: w.index + b, vowel, tap: tapOf(w.index), first: a === 0 });
  const tap0 = line.taps[0]?.[0] ?? line.text.length;
  const before = all.filter((s) => s.tap < 0 && s.a < tap0);
  // At her own pace, unless there is no time for that.
  let t = 0;
  const pace = before.map((s, i) => {
    const at = t;
    const gap = before[i + 1] ? line.text.slice(s.b, before[i + 1].a) : '';
    t += 0.158 + (/[.?!]/.test(gap) ? 0.26 : /,/.test(gap) ? 0.13 : 0) + (s.first ? 0.012 : 0);
    return at;
  });
  const start = from + 0.3;
  const room = line.t - (line.arm ?? 1) - (line.kind === 'held' ? 0.5 : 0) - 0.12 - start;
  const k = Math.min(1, Math.max(0.35, room / (t || 1)));
  before.forEach((s, i) => (s.t = start + pace[i] * k));
  line.taps.forEach((_, n) => {
    const at = line.t + n * 0.6;
    all.filter((s) => s.tap === n).forEach((s, i) => (s.t = at + i * 0.125));
    const between = all.filter((s) => s.tap < 0 && s.a > line.taps[n][0] && (!line.taps[n + 1] || s.a < line.taps[n + 1][0]));
    between.forEach((s, i) => (s.t = at + 0.2 + (i * 0.33) / between.length));
  });
  const asks = /\?\s*$/.test(line.text);
  all.forEach((s, i) => {
    s.long = s.tap >= 0 ? 0.17 : 0.128 * Math.max(0.7, k);
    s.pitch = 216 * (1.06 - (0.13 * i) / all.length) * (s.first ? 1.03 : 0.97) * (0.98 + 0.05 * die()) * (s.tap >= 0 ? (asks ? 1.32 : i === all.length - 1 ? 0.88 : 1.1) : 1);
  });
  const end = line.t + (line.taps.length - 1) * 0.6;
  return { ...line, from, end, all, taps: line.taps.map((r, n) => ({ r, t: line.t + n * 0.6 })) };
}

export default function meet(ui) {
  const m = ui.ask('meet');
  if (!m) return null;
  const { app } = ui;
  const still = () => calm.matches || !!app.settings.still;
  const el = make(
    'meeting',
    `<canvas class="sight" aria-hidden="true"></canvas><canvas class="table-top" aria-hidden="true"></canvas><div class="says" aria-live="polite"></div><div class="hows" aria-live="polite"></div><div class="signed-for"></div>
     <section class="agenda"><div class="what"><small>Agenda</small><h2>${esc(m.title ?? '')}</h2><p class="law">${lean(m.rule ?? '')}</p></div><ol></ol></section>
     <button class="skip" data-skip tabindex="-1">Let the day run</button>
     <button class="nodder" data-nod tabindex="-1" aria-label="Nod">${icon('shield')}<span>Nod</span></button><div class="lids" aria-hidden="true"><i></i><i></i></div>`
  );
  const [sight, top, says, hows, notes, agenda] = ['.sight', '.table-top', '.says', '.hows', '.signed-for', '.agenda'].map((s) => el.querySelector(s));
  const beat = new Beat(app);
  const lines = [];
  /** Every tap there will be, in order, with what became of it. */
  const taps = [];
  let now = null;
  let last = null;
  /** Biscuits that have come across the table, and how long ago. */
  const biscuits = [];
  let over = !!m.over;
  let asked = 0;
  let missed = 0;
  let bob = 0;

  // ---------------------------------------------------------- What is known before it begins

  function plan() {
    let after = -9;
    for (const l of m.lines ?? []) {
      const s = score(l, after, l.i);
      after = s.end;
      lines.push(s);
      s.taps.forEach((x) => taps.push({ t: x.t, i: l.i, offer: l.offer, how: null, el: make('', '<i></i>', 'li') }));
      for (const y of s.all) beat.syllable(y.t, { vowel: y.vowel, pitch: y.pitch, long: y.long, gain: y.tap >= 0 ? 0.42 : 0.3 });
      for (const x of s.taps) {
        beat.play('glint_soft', x.t - GLINT, 0.5, 0.1);
        beat.play('tap_board', x.t, 0.8, 0.1);
      }
    }
    // The clock on the wall is the best teacher in the room. On Thursday it has stopped.
    if (m.day !== 'thu') for (let t = 1; t <= m.len; t++) beat.play('tick', t, 0.5, 0.4);
    agenda.querySelector('ol').append(...taps.map((x) => x.el));
  }

  // ---------------------------------------------------------- Her sentence

  function say(l) {
    now = l;
    let html = '';
    let at = 0;
    const chars = (a, b) => esc(l.text.slice(a, b));
    l.all.forEach((s, i) => {
      if (l.taps.some(({ r }) => r[0] === s.a)) html += `${chars(at, s.a)}<b>`;
      else html += chars(at, s.a);
      html += `<span class="syl" data-k="${i}">${chars(s.a, s.b)}</span>`;
      at = s.b;
      if (l.taps.some(({ r }) => r[1] === s.b)) html += '</b>';
    });
    const e = make('line voice v-people', `${frame('people')}<p>${html}${chars(at)}</p><svg class="pencil" viewBox="0 0 20 44" aria-hidden="true"><path class="wood" d="M4 2H16V28L10 42 4 28Z"/><path class="lead" d="M7.500 36 10 42 12.500 36Z"/><path class="line_" d="M4 2H16V28L10 42 4 28ZM4 28 7.300 26 10 28 12.700 26 16 28M4 8H16"/></svg>`);
    says.append(e);
    l.el = e;
    l.spans = [...e.querySelectorAll('.syl')];
    l.said = 0;
    place(l);
  }
  /** The balloon round it, with its tail towards her mouth, and where the pencil has to go. */
  function place(l) {
    const px = rem();
    const mouth = app.h?.meet?.mouth ?? [innerWidth * 0.5, innerHeight * 0.42];
    fit(l.el, { to: mouth });
    const box = l.el.getBoundingClientRect();
    l.stops = l.spans.map((s) => {
      const r = s.getBoundingClientRect();
      return [(r.left + r.width / 2 - box.left) / px, (r.top - box.top) / px];
    });
    l.at = [innerWidth, innerHeight, px].join();
  }
  /** The highlight runs with her voice, and Nell's pencil hops along on it. It rests while the arm is back. */
  function read(l, t) {
    while (l.said < l.all.length && t >= l.all[l.said].t) {
      l.spans[l.said].classList.add('spoken');
      if (l.all[l.said].tap >= 0 && !still()) l.el.classList.add('hit');
      l.said++;
    }
    const i = l.said - 1;
    const p = l.el.querySelector('.pencil');
    if (i < 0 || !l.stops) return void (p.style.opacity = 0);
    const [a, b] = [l.stops[i], l.stops[i + 1] ?? l.stops[i]];
    const [s, n] = [l.all[i], l.all[i + 1]];
    // It leaves a little before the next syllable is due. Only the word in bold comes as a surprise to it as well: when that
    // falls is for the glint to say.
    const hop = n ? Math.min(0.15, n.t - s.t) : 0;
    const k = hop > 0 && n.tap < 0 ? clamp((t - n.t + hop) / hop) : 0;
    p.style.opacity = 1;
    p.style.transform = `translate(${(a[0] + (b[0] - a[0]) * k).toFixed(2)}rem, ${(a[1] + (b[1] - a[1]) * k - (still() ? 0 : 1.1 * Math.sin(k * Math.PI))).toFixed(2)}rem) rotate(14deg)`;
  }

  // ---------------------------------------------------------- Over the picture: ring, glow, glint

  const [WIDE, HALF] = [34, 17];
  function look(h, t) {
    const px = rem();
    const q = px * Math.min(devicePixelRatio || 1, 2);
    const w = Math.round(WIDE * q);
    if (sight.width !== w) sight.width = sight.height = w;
    const g = sight.getContext('2d');
    g.setTransform(1, 0, 0, 1, 0, 0);
    if (sight.dirty) g.clearRect(0, 0, w, w);
    sight.dirty = false;
    const x = taps.find((y) => y.t > t - 0.16);
    if (!x || !h) return;
    // Where she will hit the board. Without a word from the core that is where a board usually hangs.
    const at = h.at ?? [innerWidth * 0.5, innerHeight * 0.34];
    const tip = h.tip ?? at;
    const left = x.t - t;
    const l = lines[x.i] ?? {};
    const arm = l.arm ?? 1;
    sight.style.transform = `translate(${(at[0] - HALF * px).toFixed(1)}px, ${(at[1] - HALF * px).toFixed(1)}px)`;
    g.setTransform(q, 0, 0, q, HALF * q, HALF * q);
    sight.dirty = true;
    const [u, v] = [(tip[0] - at[0]) / px, (tip[1] - at[1]) / px];
    if (h.ring !== undefined && left > 0 && left < arm) {
      g.save();
      g.scale(1 / px, 1 / px);
      closing(g, 0, 0, 2.3 * px, left / arm, { gold: left < (m.parry ?? 0.19), ink: tone('ink'), paper: '#fff', amber: tone('amber') });
      g.restore();
    }
    if (h.mark && left > 0 && left < arm + 0.4) glow(g, u, v, h.mark, clamp((arm + 0.4 - left) / 0.25), t);
    // The glint. After Wednesday it is all there is.
    const s = GLINT - left;
    if (s >= 0 && left > -0.03) flash(g, u, v, clamp(s / 0.045) * (1 - 0.75 * clamp((s - 0.09) / 0.2)), h.mark === 'cross');
    if (left <= 0) strokes(g, -left, x.i);
  }
  /** Round for a nod, crossed for an offer: nobody has to tell gold from red. */
  function glow(g, x, y, mark, k, t) {
    const cross = mark === 'cross';
    const r = 1.15 + 0.07 * Math.sin(t * 9);
    const l = g.createRadialGradient(x, y, 0.2, x, y, 3.4);
    l.addColorStop(0, cross ? tone('stamp', 0.62 * k) : tone('amber', 0.75 * k));
    l.addColorStop(1, cross ? tone('stamp', 0) : tone('amber', 0));
    g.fillStyle = l;
    g.fillRect(x - 3.4, y - 3.4, 6.8, 6.8);
    g.save();
    g.translate(x, y);
    g.globalAlpha = k;
    g.scale(r, r);
    g.beginPath();
    if (cross) {
      g.rotate(Math.PI / 4);
      for (const [a, b] of [[-0.28, -1], [0.28, -1], [0.28, -0.28], [1, -0.28], [1, 0.28], [0.28, 0.28], [0.28, 1], [-0.28, 1], [-0.28, 0.28], [-1, 0.28], [-1, -0.28], [-0.28, -0.28]]) g.lineTo(a, b);
    } else
      for (let i = 0; i < 10; i++) {
        const a = (i / 10) * 2 * Math.PI - Math.PI / 2;
        g.lineTo(Math.cos(a) * (i % 2 ? 0.52 : 1.06), Math.sin(a) * (i % 2 ? 0.52 : 1.06));
      }
    g.closePath();
    g.lineJoin = 'round';
    g.strokeStyle = tone('ink');
    g.lineWidth = 0.3;
    g.stroke();
    g.fillStyle = cross ? tone('stamp') : tone('amber');
    g.fill();
    g.restore();
  }
  function flash(g, x, y, k, cross) {
    if (k <= 0) return;
    g.save();
    g.translate(x, y);
    for (const [size, color] of [[1.16, tone('ink')], [1, cross ? '#fff' : '#fffdf0']]) {
      g.beginPath();
      for (let i = 0; i < 8; i++) {
        const a = (i / 8) * 2 * Math.PI;
        const r = (i % 2 ? 0.36 : i % 4 ? 3.1 : 5) * k * size + (size > 1 ? 0.12 : 0);
        g.lineTo(Math.cos(a) * r, Math.sin(a) * r);
      }
      g.closePath();
      g.fillStyle = color;
      g.fill();
    }
    g.restore();
  }
  /** Tock. */
  function strokes(g, t, seed) {
    if (still() || t > 0.12) return;
    const die = luck(seed + 60);
    g.fillStyle = tone('ink');
    for (let i = 0; i < 11; i++) {
      const a = ((i + die() * 0.6) / 11) * 2 * Math.PI;
      const [r, l, w] = [1 + die() * 0.4 + t * 5, 0.8 + 1.5 * die(), 0.07 + 0.06 * die()];
      const [c, s] = [Math.cos(a), Math.sin(a)];
      g.beginPath();
      g.moveTo(c * r - s * w, s * r + c * w);
      g.lineTo(c * (r + l), s * (r + l));
      g.lineTo(c * r + s * w, s * r - c * w);
      g.fill();
    }
  }

  // ---------------------------------------------------------- How it was

  function told(e) {
    const x = taps.find((y) => y.i === e.i && !y.how && (e.k === undefined || y === taps.filter((z) => z.i === e.i)[e.k]));
    if (x && e.how !== 'fidget') {
      x.how = e.how;
      Object.assign(x, { at: e.t, g: e.g });
      x.el.className = `h-${e.how}${e.g === 'letter' ? ' exact' : ''}`;
      x.el.style.setProperty('--t', clamp(e.t ?? 0, -1, 1));
    }
    missed = e.how === 'missed' ? missed + 1 : 0;
    // One's lids know before one does.
    el.style.setProperty('--sleep', still() ? 0 : [0, 0.12, 0.3, 0.52][Math.min(3, missed)]);
    if (e.how === 'signed') signed(e, x);
    const [px, head] = [rem(), app.h?.meet?.head ?? [innerWidth * 0.4, innerHeight * 0.66]];
    const mark = e.t !== undefined && e.how !== 'signed' && e.how !== 'fidget';
    const w = make(`how h-${e.how}${mark ? '' : ' bare'}`, `${mark ? ring({ t: e.t, g: e.g ?? 'time' }) : ''}<span>${esc(e.word ?? '')}</span>`);
    w.style.left = `${clamp(head[0], 7 * px, innerWidth - 12 * px)}px`;
    w.style.top = `${clamp(head[1], 9 * px, innerHeight - 9 * px)}px`;
    away(hows.lastElementChild, 90);
    hows.append(w);
    setTimeout(() => away(w, 200), e.how === 'fidget' && (e.word ?? '').length > 20 ? 1900 : 1100);
  }
  /** A nod is a signature. It is written down at once, and stuck to whoever has signed. */
  function signed(e, x) {
    const l = lines[e.i];
    const p = new Print('Signed', 'red', { high: 2.7, seed: 5 + e.i, lean: 0.3 }).dry();
    const n = sticky('gwen', `<p>${esc(e.sign ?? l?.sign ?? l?.text ?? '')}</p>`, 'signed-note');
    n.append(p.el);
    n.style.setProperty('--n', notes.childElementCount);
    notes.append(n);
    if (x) x.sign = e.sign ?? l?.sign;
    if (still()) return;
    // From across the table onto one's forehead, and from there onto the table.
    const px = rem();
    const r = n.getBoundingClientRect();
    const mid = [(innerWidth / 2 - r.left - r.width / 2) / px, (innerHeight * 0.46 - r.top - r.height / 2) / px];
    const to = (dx, dy, k, turn) => `translate(${dx.toFixed(2)}rem, ${dy.toFixed(2)}rem) scale(${k}) rotate(${turn}deg)`;
    n.animate(
      [
        { transform: to(mid[0] + 9, mid[1] - 14, 0.5, 24), easing: 'cubic-bezier(.5,0,1,.6)' },
        { transform: to(...mid, 2.7, -3), offset: 0.11 },
        { transform: to(...mid, 2.56, -2), offset: 0.15 },
        { transform: to(...mid, 2.6, -2), offset: 0.62, easing: 'cubic-bezier(.5,0,.8,.5)' },
        { transform: to(mid[0] * 0.5, mid[1] * 0.35, 1.8, 13), offset: 0.8, easing: 'cubic-bezier(.3,0,.6,1)' },
        { transform: 'none' },
      ],
      { duration: 1450 }
    );
  }

  /** Tam rolls one across the table. It is not quite round. */
  function roll(t) {
    const px = rem();
    const [W, H] = [innerWidth / px, 11];
    const q = px * Math.min(devicePixelRatio || 1, 2);
    if (top.width !== Math.round(W * q)) [top.width, top.height] = [Math.round(W * q), Math.round(H * q)];
    if (!biscuits.length || !biscuits.some((b) => t - b.t < 1.9 || !b.done)) return;
    const g = top.getContext('2d');
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.clearRect(0, 0, top.width, top.height);
    g.setTransform(q, 0, 0, q, 0, 0);
    const r = 1.9;
    biscuits.forEach((b, i) => {
      const age = still() ? 9 : t - b.t;
      const end = W * 0.56 + i * 4.9;
      const k = clamp(age / 1.02);
      const x = end + (W + 4 - end) * (1 - k) ** 1.7;
      const lie = ease(1.02, 1.3, age);
      const wobble = age > 1.02 && age < 1.75 ? Math.sin((age - 1.02) * 34) * 0.16 * (1 - (age - 1.02) / 0.73) : 0;
      const tilt = (-Math.PI / 2) * (1 - lie) * 0.97 + wobble;
      const pose = { at: [0, 0, r * Math.abs(Math.sin(tilt))], turn: [tilt, wobble * 0.7, -(x - end) / r] };
      g.save();
      g.translate(x, 6.6);
      dim(g, shadow(b.it, pose), { a: 0.32, soft: 0.2 });
      draw(g, b.it, pose);
      g.restore();
      b.done = age > 1.8;
    });
  }

  // ---------------------------------------------------------- One button

  let pressed = -1e9;
  /** `stamp`: when it happened, by the clock of the browser. Not when we got round to it. */
  function nod(stamp = performance.now()) {
    if (over || el.inert || stamp - pressed < 60) return;
    pressed = stamp;
    ui.ask(`meet nod ${beat.at(stamp).toFixed(3)}`);
    bob = 1;
    app.hints.press('guard');
  }
  el.addEventListener('pointerdown', (e) => {
    if (over || e.target.closest?.('[data-skip], [data-shut]')) return;
    if (e.button > 0 && e.button !== 2) return;
    e.preventDefault();
    nod(e.timeStamp);
  });
  el.addEventListener('click', (e) => {
    const d = e.target.closest?.('button')?.dataset;
    if (!d) return;
    if ('skip' in d) {
      ui.ask('meet skip');
      asked = 9;
    } else if ('done' in d) ui.done();
  });
  app.on('nod', told);
  app.on('meeting', (e) => {
    if (e.k === 'biscuit') biscuits.push({ t: beat.now, it: biscuit(false, 1.9) });
    if (e.k === 'charts') told({ i: -1, how: 'said', word: e.word ?? 'You understand charts.' });
    if (e.k === 'asleep') {
      missed = 0;
      beat.clear();
      el.classList.add('asleep');
      if (now) away(now.el, 260);
    }
  });

  // ---------------------------------------------------------- The minutes

  /** All of one's nods in one ring. Whoever is always early can see it at a glance. */
  function posture() {
    const all = taps.filter((x) => ['dot', 'polite', 'late'].includes(x.how));
    if (!all.length) return '';
    const mean = all.reduce((s, x) => s + x.at, 0) / all.length;
    const marks = all.map((x) => `<rect x="${(x.at * 40 - 4).toFixed(1)}" y="-15" width="8" height="30"/>`).join('');
    return `<figure><svg class="ring all" viewBox="-60 -60 120 120" role="img" aria-label="All your nods: ${mean < -0.12 ? 'mostly early' : mean > 0.12 ? 'mostly late' : 'mostly on time'}"><circle class="disc" r="55"/><circle class="line" r="49"/><path class="line thin" d="M-49 0H49M-21-8V8M21-8V8"/><path class="line" d="M0-58V-38M0 58V38"/><g class="mark">${marks}</g></svg><figcaption><span>early</span><span>late</span></figcaption></figure>`;
  }
  function minutes(a) {
    if (el.querySelector('.minutes')) return;
    over = true;
    beat.clear();
    el.classList.add('is-over');
    const list = a.signed ?? [];
    const name = app.h?.name ?? 'You';
    const s = make(
      'minutes white',
      `${clip()}<header><small>Minutes</small><h2>${esc(a.title ?? m.title ?? '')}</h2><p>${DAYS[a.day ?? m.day] ?? ''}. Present: everybody.</p></header>
       <p class="reached">${lean(a.minutes ?? '')}</p>
       ${list.length ? `<div class="bound"><h3>Agreed to, by nodding</h3><ul>${list.map((t) => `<li><span>${esc(t)}</span>${signature(name)}</li>`).join('')}</ul></div>` : ''}
       <div class="after">${posture()}<div class="hands">${a.steady ? `<div>${icon('hand').repeat(Math.min(3, a.steady))}</div><p>Steady hands: ${['', 'one', 'two', 'three'][a.steady] ?? a.steady}. Tonight ${a.steady > 1 ? 'they widen' : 'it widens'} a parry that would have been too early.</p>` : '<p>Steady hands: none tonight. The coffee was strong.</p>'}</div></div>
       <footer><button class="btn" data-done autofocus>Back to work</button></footer>`,
      'section'
    );
    if (list.length) {
      const p = new Print('Signed', 'red', { high: 3.4, seed: 8, lean: -0.4 });
      s.querySelector('.bound').append(p.el);
      s.wet = p;
    }
    el.append(s);
    app.sound.play('paper', 0.6);
    if (!touched()) s.querySelector('[data-done]').focus({ preventScroll: true });
    if (list.length) setTimeout(() => el.isConnected && app.sound.play('stamp', 0.5), 420);
  }

  // ---------------------------------------------------------- Every picture

  function step(dt, h) {
    const paper = el.querySelector('.minutes');
    if (paper) return void (paper.wet && (paper.age = (paper.age ?? 0) + dt) > 0.42 && (paper.wet.el.classList.add('on'), paper.wet.step(dt)));
    if (h.meet) {
      beat.follow(h.meet.t);
      const t = beat.now;
      if (!el.classList.contains('asleep')) {
        const l = lines.find((x, i) => t >= x.from && t < (lines[i + 1]?.from ?? Infinity) - 0.12);
        if (l !== now) {
          if (now) away(now.el, 170);
          last = now;
          now = null;
          if (l) say(l);
        }
        if (now) {
          if (now.at !== [innerWidth, innerHeight, rem()].join()) place(now);
          read(now, t);
        }
        look(h.meet, t);
        const next = taps.find((x) => !x.how && x.t > t - 0.2);
        for (const x of taps) x.el.classList.toggle('next', x === next);
      } else if (sight.dirty) look(null, t);
      roll(t);
      agenda.classList.toggle('small', t > Math.min(2.6, (lines[0]?.t ?? 5) - 2.2));
    }
    void last;
    if (bob > 0) {
      bob = Math.max(0, bob - dt / 0.26);
      el.style.setProperty('--bob', still() ? 0 : Math.sin(bob * Math.PI).toFixed(3));
    }
    // It is over when the core says so, and until then it has something to say about every picture.
    asked += dt;
    if (asked < 0.3 || (h.meet && h.meet.t < (m.len ?? 60) - 0.5 && !el.classList.contains('asleep') && asked < 5)) return;
    asked = 0;
    const a = ui.ask('meet');
    if (a?.over) minutes(a);
  }

  plan();
  if (over) minutes(m);
  void font;
  void kbd;
  return {
    el,
    step,
    bare: true,
    /** Nothing has the cursor, or the space bar would press it. */
    focus() {},
    key(e, act) {
      if (over) return false;
      if (act === 'guard' || act === 'jump' || ['Space', 'Enter', 'NumpadEnter'].includes(e.code)) {
        e.preventDefault();
        if (!e.repeat) nod(e.timeStamp);
        return true;
      }
      return false;
    },
    /** The left trigger is the guard, and A is where the thumb is anyway. */
    pad(i) {
      if (over || (i !== 6 && i !== 0)) return false;
      nod();
      return true;
    },
    close: () => beat.clear(),
  };
}
