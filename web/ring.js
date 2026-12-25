// The ring. There is one, and it is the same for a parry, for a late dodge, for the blow that can kill, and
// for a nod in a meeting: a mark of the stamp left of the middle was early, right of it was late, and dead
// centre is *to the letter*. Whoever has learned it at the office can read it in a fight.
import { esc } from './parts.js';

/** What it is called, by the grade the core gives. */
export const GRADES = { early: 'early', time: 'in time', clean: 'clean', letter: 'to the letter', late: 'late' };
const f = (v) => +v.toFixed(2);

/**
 * How an answer came: `t` from -1, much too early, through 0 to 1, too late; `g` is the grade. `word` writes
 * something under it, `name` goes to whoever cannot see it. As high as `--size` says, 7rem if nothing does.
 */
export function ring({ t = 0, g = 'time', word = '' } = {}) {
  const x = f(Math.max(-1, Math.min(1, t)) * 40);
  const exact = g === 'letter';
  // The print of a small stamp: square where it missed, a full seal where it did not.
  const mark = exact
    ? `<g class="mark exact"><circle r="17"/><path d="M-9 .500-2.500 7.500 10-7.500" class="cut"/></g>`
    : `<g class="mark" transform="translate(${x} 0)"><rect x="-7" y="-15" width="14" height="30"/></g>`;
  return `<svg class="ring g-${g}" viewBox="-60 -60 120 120" role="img" aria-label="${GRADES[g] ?? g}">
    <circle class="disc" r="55"/><path class="disc" d="M-6-60H6V60H-6Z"/><circle class="line" r="49"/>
    <path class="line thin" d="M-49 0H49M-21-8V8M21-8V8"/><path class="line" d="M0-58V-38M0 58V38"/>${mark}
    ${word ? `<text y="82" text-anchor="middle">${esc(word)}</text>` : ''}</svg>`;
}

/**
 * The same ring on a canvas, closing: `k` runs from 1, wide open, to 0, now. In the last fifth of a second,
 * which is all there is to a parry, it is gold.
 */
export function closing(g, x, y, r, k, { gold = false, ink = 'rgb(20 21 31)', paper = '#fff', amber = '#fb4' } = {}) {
  const out = r * (1 + 1.6 * k);
  g.lineCap = 'butt';
  for (const [w, c] of [[0.2, ink], [0.09, gold ? amber : paper]]) {
    g.lineWidth = Math.max(1.5, r * w);
    g.strokeStyle = c;
    g.beginPath();
    g.arc(x, y, r, 0, Math.PI * 2);
    g.stroke();
    g.lineWidth = Math.max(2, r * w * (gold ? 2 : 1.4));
    g.beginPath();
    g.arc(x, y, out, 0, Math.PI * 2);
    g.stroke();
  }
}
