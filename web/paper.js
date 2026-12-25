// Everything one can hold: contracts and oaths, wax, rubber stamps, sticky notes, label tape, paper clips.
// They are used on both sides of the week, because an oath by night is the same sheet in the same place as a
// contract by day. How they look is in paper.css.
import { fracture, luck, points } from './crack.js';
import { hand, writes } from './hand.js';
import { paths } from './letters.js';
import { esc, lean, make, roman } from './parts.js';

const f1 = (v) => v.toFixed(1);

/** The edge of a sheet that was torn or is very old, as a clip-path. `by` is how deep, in rem; `sides` which of them: top, right, bottom, left. */
export function ragged(seed, by = 0.22, sides = 'trbl', steps = 26) {
  const die = luck(seed);
  const out = [];
  const bit = () => (by * die() ** 1.4).toFixed(2);
  const edge = (on, at) => {
    for (let i = 0; i <= steps; i++) out.push(at((i / steps) * 100, on ? bit() : 0));
  };
  edge(sides.includes('t'), (p, d) => `${f1(p)}% ${d}rem`);
  edge(sides.includes('r'), (p, d) => `calc(100% - ${d}rem) ${f1(p)}%`);
  edge(sides.includes('b'), (p, d) => `${f1(100 - p)}% calc(100% - ${d}rem)`);
  edge(sides.includes('l'), (p, d) => `${d}rem ${f1(100 - p)}%`);
  return `polygon(${out.join(',')})`;
}

// ------------------------------------------------------------ Wax

/** A drop of wax is never round. */
function blob(seed, r = 45, n = 15) {
  const die = luck(seed);
  const at = Array.from({ length: n }, (_, i) => {
    const a = ((i + (die() - 0.5) * 0.35) / n) * Math.PI * 2;
    const d = r * (0.9 + 0.13 * die());
    return [Math.cos(a) * d, Math.sin(a) * d];
  });
  const mid = (p, q) => [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2];
  const first = mid(at[n - 1], at[0]);
  return `M${f1(first[0])} ${f1(first[1])}${at.map((p, i) => `Q${f1(p[0])} ${f1(p[1])} ${mid(p, at[(i + 1) % n]).map(f1).join(' ')}`).join('')}Z`;
}
/** A numeral pressed into it. */
const pressed = (t, high = 30) => {
  const { long, html } = paths(t, 6);
  const k = Math.min(high / 100, 46 / Math.max(long, 1));
  return (cls, dx, dy) => `<g class="${cls}" transform="translate(${f1((-long * k) / 2 + dx)} ${f1(-50 * k + dy)}) scale(${k.toFixed(3)})">${html}</g>`;
};
const SAID = { unknown: 'not known yet', known: 'known', broken: 'broken', cracked: 'cracked', harmless: 'harmless', torn: 'torn off' };
let used = 0;
/**
 * The seal of one clause. `state` is one of the words the core uses; every one of them has a shape of its
 * own, so nobody needs to tell two reds apart. With `pic`, the inside of a picture of 24 by 24, that is
 * pressed into the wax instead of the number.
 */
export function seal(n, state = 'known', cls = '', pic = '') {
  const id = `wx${++used}`;
  const face = blob(n * 7 + 3);
  const numeral = pic ? (c, dx, dy) => `<g class="${c}" transform="translate(${dx - 18} ${dy - 18}) scale(1.5)">${pic}</g>` : pressed(state === 'unknown' ? '?' : roman(n));
  const wax = `<path class="wax" d="${face}"/><path class="shine" d="${blob(n * 7 + 3, 40)}"/><circle class="ring" r="31"/>${numeral('deep', 0, 1.6)}${numeral('face', 0, 0)}`;
  let inside = wax;
  if (state === 'torn') {
    // Only the greasy ring where it used to be.
    inside = `<path class="stain" d="${face}"/><circle class="gone" r="31"/>`;
  } else if (state === 'broken' || state === 'cracked') {
    const { main } = fracture(n * 13 + 5, [9, -56], [-10, 56], { jag: 7, bits: 6 });
    const line = points(main);
    const wide = state === 'broken' ? 7 : 1.6;
    const half = (k, side, dx, dy, turn) => `<clipPath id="${id}${k}"><polygon points="${line} ${side},56 ${side},-56"/></clipPath><g transform="translate(${dx} ${dy}) rotate(${turn})"><g clip-path="url(#${id}${k})">${wax}</g></g>`;
    inside = `${half('a', -70, -wide, wide * 0.6, -5 * (wide > 5))}${half('b', 70, wide, -wide * 0.5, 4 * (wide > 5))}${state === 'cracked' ? `<polyline class="light" points="${line}"/>` : ''}`;
  }
  return `<svg class="seal s-${state} ${cls}" viewBox="-52 -52 104 104" role="img" aria-label="Clause ${n}, ${SAID[state] ?? state}">${inside}</svg>`;
}

// ------------------------------------------------------------ Rubber

/** Ink that did not take everywhere. The filter is drawn once for all of them. */
export function inkwell() {
  if (document.getElementById('inked')) return;
  document.body.insertAdjacentHTML(
    'beforeend',
    `<svg width="0" height="0" style="position:absolute" aria-hidden="true"><filter id="inked" x="-4%" y="-8%" width="108%" height="116%">
      <feTurbulence type="fractalNoise" baseFrequency=".035 .05" numOctaves="4" seed="11" result="big"/>
      <feColorMatrix in="big" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 -10 7.300" result="holes"/>
      <feTurbulence type="fractalNoise" baseFrequency=".8" numOctaves="2" seed="4" result="fine"/>
      <feColorMatrix in="fine" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 -6 4.900" result="dust"/>
      <feComposite in="SourceGraphic" in2="holes" operator="in"/><feComposite in2="dust" operator="in"/></filter></svg>`
  );
}
/** What a stamp leaves behind: BREACH in red, KEPT in green. `kind` is a class: `red`, `green`, `grey`. */
export function stamp(word, kind = 'red', cls = '') {
  const { long, html } = paths(word, 9);
  const [w, h] = [long + 62, 160];
  return `<svg class="stamped ${kind} ${cls}" viewBox="0 0 ${f1(w)} ${h}" style="--r:${(w / h).toFixed(3)}" role="img" aria-label="${esc(word)}">
    <rect x="5" y="5" width="${f1(w - 10)}" height="${h - 10}" class="frame"/><rect x="15" y="15" width="${f1(w - 30)}" height="${h - 30}" class="fine"/><g transform="translate(31 30)">${html}</g></svg>`;
}

// ------------------------------------------------------------ Notes, labels, clips

/** Label tape, as it comes out of the machine: for names. */
export const tape = (t, cls = '') => `<span class="tape ${cls}">${esc(t)}</span>`;
/** Holds things together, mostly at the top. */
export const clip = (cls = '') => `<svg class="clip ${cls}" viewBox="0 0 26 64" aria-hidden="true"><path class="u" d="M7 20V9a6 6 0 0 1 12 0v40a9 9 0 0 1-18 0V17"/><path d="M7 20V9a6 6 0 0 1 12 0v40a9 9 0 0 1-18 0V17"/></svg>`;
/** A note in somebody's own hand. Who it is decides the paper and the pen. A plain text is really written, see hand.js. */
export const sticky = (who, html, cls = '') => make(`sticky by-${esc(who)} ${cls}`, `<div class="hand">${/[<&]/.test(html) || !writes(who) ? html : hand(html, who)}</div>`);
/** A line that somebody drew round something with a red pencil. */
export const loop = '<svg class="loop" viewBox="0 0 100 40" preserveAspectRatio="none" aria-hidden="true"><path pathLength="1" d="M58 2.500C30-1 4 5 2 18S24 39 55 38 99 30 98 17 74 1 36 4.500"/></svg>';
/** Somebody's name in a hurry, across a dotted line. The same name is always signed the same way. */
export function signature(name) {
  const die = luck([...name].reduce((a, c) => a * 31 + c.charCodeAt(0), 7) % 100000);
  let x = 4;
  let d = `M${x} ${f1(20 + die() * 6)}`;
  for (const c of name.slice(0, 14)) {
    if (c === ' ') {
      x += 5;
      d += `M${f1(x)} ${f1(18 + die() * 6)}`;
      continue;
    }
    const high = /[A-Zbdfhklt]/.test(c) ? 17 : /[gjpqy]/.test(c) ? -9 : 7;
    const w = 4.5 + die() * 4;
    d += `c${f1(w * 0.2)} ${f1(-high)} ${f1(w * 0.9)} ${f1(-high)} ${f1(w * 0.7)} ${f1(-die() * 2)}s${f1(w * 0.2)} ${f1(high * 0.7)} ${f1(w * 0.6)} ${f1((die() - 0.5) * 3)}`;
    x += w * 1.3;
  }
  d += `c6-5 14-4 ${f1(14 + die() * 16)}-7`;
  return `<svg class="signed" viewBox="0 0 ${f1(x + 36)} 40" aria-label="${esc(name)}" role="img"><path pathLength="1" d="${d}"/></svg>`;
}

// ------------------------------------------------------------ The sheet

/**
 * A contract as it lies on the desk, and an oath as it hangs in the air. Same sheet, same place, same
 * numbers in the margin, and the same keys: whoever has read one by day can read the other by night.
 *
 * `kind`: `contract` or `oath`. `clauses`: `[{n, t, s, why}]` as the core sends them; `s` only means
 * something on an oath, `why` (it was stamped, and bounced off) on both, and `case` is the number of the case
 * that taught it, which goes into the margin in one's own hand. With `pick` the clauses are buttons with
 * `data-clause`.
 */
export function deed({ kind = 'contract', no = '', title = '', sub = '', clauses = [], foot = '', pick = false }) {
  const oath = kind === 'oath';
  const row = (c) => {
    const s = c.s ?? 'known';
    const hidden = !c.t;
    // What nobody has read yet is blacked out, as long as a sentence usually is.
    const words = hidden ? `<span class="black" aria-label="${s === 'torn' ? 'Torn off' : 'Not known yet'}">${[38, 27, 33].map((w, i) => `<i style="width:${w + ((c.n * 7 + i * 5) % 9)}%"></i>`).join('')}</span>` : lean(c.t);
    const tag = pick ? 'button' : 'div';
    return `<li class="is-${s}${hidden ? ' hidden' : ''}" data-n="${c.n}"><${tag} class="clause" ${pick ? `data-clause="${c.n}"` : ''}><span class="no">${oath ? seal(c.n, s) : c.n}</span><span class="words">${words}</span></${tag}>${c.case ? `<p class="taught">${hand(`case ${c.case}`)}</p>` : ''}${c.why ? `<p class="why">${lean(c.why)}</p>` : ''}</li>`;
  };
  const el = make(`deed ${kind}`, `<div class="leafs"><div class="sheet"><header>${no ? `<small>${esc(no)}</small>` : ''}<h2>${esc(title)}</h2>${sub ? `<p>${lean(sub)}</p>` : ''}</header><ol>${clauses.map(row).join('')}</ol>${foot ? `<footer>${foot}</footer>` : ''}</div></div>`, 'article');
  if (oath) el.querySelector('.sheet').style.clipPath = ragged(clauses.length * 17 + title.length, 0.3, clauses.at(-1)?.s === 'torn' ? 'trl' : 'trbl');
  if (clauses.at(-1)?.s === 'torn') el.classList.add('torn');
  return el;
}
