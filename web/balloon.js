// Six voices, six frames. Replace every letter by an x, and one must still be able to say who is speaking:
//
//   people    round paper, a thin line; whoever shouts gets torn corners and a thick one
//   addie     a narrow strip with one folded corner
//   you       pencil, slanted, no frame at all
//   office    a typed label
//   game      dark glass with the fracture
//   old       places, Signatories and oaths: an old serif, and no box
import { slab } from './crack.js';

const WHO = {
  addie: 'addie',
  you: 'you', hero: 'you', avatar: 'you',
  bartleby: 'office', office: 'office',
  tallowgate: 'game', terms: 'game', game: 'game',
  hal: 'old', toll: 'old', registrar: 'old', dogear: 'old', oath: 'old', tidewright: 'old', unmaker: 'old', choir: 'old', weigher: 'old',
};
export const voiceOf = (who) => WHO[who] ?? 'people';
/** Big Quiet has no other way of speaking, everybody else needs a reason. */
export const shouts = (who, text) => who === 'quiet' || /[A-Z]{4,}[^a-z]*!|!!|!\?/.test(text ?? '');

/**
 * The outline of what somebody says, around a box `w` by `h`: nearly an oval, because words are wide.
 * `to` is where the mouth is, seen from the upper left corner of the box.
 */
export function balloon(w, h, { shout = false, to = null } = {}) {
  const [a, b] = [w / 2, h / 2];
  const pts = [];
  const n = 96;
  const k = shout ? 7 : 4.2;
  for (let i = 0; i < n; i++) {
    const t = (i / n) * Math.PI * 2;
    const [c, s] = [Math.cos(t), Math.sin(t)];
    let r = 1 / (Math.abs(c) ** k + Math.abs(s) ** k) ** (1 / k);
    if (shout) {
      // Torn at the corners, and only there. Always the same way, or it would flicker.
      const corner = Math.max(0, 1 - Math.abs(Math.abs(Math.atan2(Math.abs(s), Math.abs(c)) - Math.PI / 4)) / 0.42);
      r *= 1 + corner * (i % 3 === 0 ? 0.2 + 0.07 * Math.sin(i * 12.9) : i % 3 === 1 ? -0.035 : 0.02);
    }
    pts.push([a + c * r * a, b + s * r * b, t]);
  }
  const line = pts.map(([x, y]) => `${x.toFixed(1)} ${y.toFixed(1)}`);
  let tail = '';
  if (to) {
    const [dx, dy] = [to[0] - a, to[1] - b];
    const way = Math.atan2(dy / b, dx / a);
    const at = Math.round((((way / (Math.PI * 2)) % 1) + 1) * n) % n;
    const root = shout ? 3 : 2;
    const one = pts[(at - root + n) % n];
    const two = pts[(at + root) % n];
    const mid = [(one[0] + two[0]) / 2, (one[1] + two[1]) / 2];
    const far = Math.hypot(to[0] - mid[0], to[1] - mid[1]) || 1;
    // It points at the mouth, but does not reach it.
    const go = Math.min(1, (h * (shout ? 0.62 : 0.5)) / far);
    const tip = [mid[0] + (to[0] - mid[0]) * go, mid[1] + (to[1] - mid[1]) * go];
    const side = [(two[1] - one[1]) * 0.16, -(two[0] - one[0]) * 0.16];
    const f = ([x, y]) => `${x.toFixed(1)} ${y.toFixed(1)}`;
    const bend = (p) => f([(p[0] + tip[0]) / 2 + side[0], (p[1] + tip[1]) / 2 + side[1]]);
    tail = shout ? `L${f(tip)}L` : `Q${bend(one)} ${f(tip)}Q${bend(two)} `;
    // The outline runs round, and goes out to the tip once on its way.
    const run = [];
    for (let i = 0; i <= n - 2 * root; i++) run.push(line[(at + root + i) % n]);
    return `M${run.join('L')}${tail}${line[(at + root) % n]}Z`;
  }
  return `M${line.join('L')}Z`;
}

/** The frame of a voice, as something that lies behind the words. Balloons are drawn by [`fit`]. */
export const frame = (voice, seed = 3) => (voice === 'people' ? '<svg class="frame" aria-hidden="true"><path/></svg>' : voice === 'game' ? slab(seed, 71, 63, { twigs: 2 }) : '');
/** Draws the balloon round whatever is in `el` now. `to` is the mouth, on the page. */
export function fit(el, { shout = false, to = null } = {}) {
  const p = el.querySelector('.frame path');
  if (!p) return;
  const [w, h] = [el.offsetWidth, el.offsetHeight];
  const r = to && el.getBoundingClientRect();
  p.setAttribute('d', balloon(w, h, { shout, to: to && [to[0] - r.left, to[1] - r.top] }));
  p.parentNode.classList.toggle('loud', shout);
}
