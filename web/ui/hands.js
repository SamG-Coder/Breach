// Whoever writes to Breach Notices has paper of their own, a pen of their own, and something they draw when
// they have signed. The core sends what a letter says; what it looks like is decided here, by the number of
// the case. A case that nobody has heard of gets one of these all the same, and always the same one.
import { luck } from '../crack.js';
import { esc } from '../parts.js';

/** Drawn with the pen the letter was written with. `felt` is whatever else lay about. */
const pen = (d, w = 2) => `<path fill="none" stroke="currentColor" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round" d="${d}"/>`;
const full = (d) => `<path fill="currentColor" d="${d}"/>`;
const felt = (c, d) => `<path fill="${c}" d="${d}"/>`;
const dot = (x, y, r) => `<circle fill="currentColor" cx="${x}" cy="${y}" r="${r}"/>`;
const crow = (x, y, k = 1) => `<g transform="translate(${x} ${y}) scale(${k} ${Math.abs(k)})">${full('M-2 14C1 3 10-5 21-4 25-12 37-13 42-5L53-1 42 3C42 16 33 25 19 26L-6 36-1 25C-4 22-4 18-2 14Z')}<circle cx="36" cy="-5" r="1.700" fill="#fff"/>${pen('M17 26v9M25 25v10', 1.8)}</g>`;
const quaver = (x, y) => `${full(`M${x} ${y}c-4-1-8 1-8 4s4 4 7 3 4-4 4-7v-18h-3Z`)}${pen(`M${x + 1.5} ${y - 18}c1 5 7 5 7 11`, 1.8)}`;

/** 100 wide and 74 high, whatever it is. */
const DRAWN = {
  /** The cat has signed as well. */
  paw: `${pen('M6 66H94', 1.2)}<g transform="translate(50 40) rotate(-8)">${full('M0-6C8-6 14 3 15 9 16 17 8 19 0 16-8 19-16 17-15 9-14 3-8-6 0-6Z')}<g fill="currentColor"><ellipse cx="-19" cy="-5" rx="5.500" ry="7.500" transform="rotate(-24 -19 -5)"/><ellipse cx="-7.500" cy="-17" rx="5.500" ry="8" transform="rotate(-8 -7.500 -17)"/><ellipse cx="7.500" cy="-17" rx="5.500" ry="8" transform="rotate(8 7.500 -17)"/><ellipse cx="19" cy="-5" rx="5.500" ry="7.500" transform="rotate(24 19 -5)"/></g></g>`,
  crows: `${pen('M2 62C30 60 70 63 98 60M14 62v11M52 61v12M88 61v12', 2.2)}${crow(8, 27, 0.72)}${crow(92, 28, -0.6)}<g transform="translate(44 40)">${felt('#fff', 'M0 0C5-3 9-3 13 0 17-3 21-3 26 0V16C21 13 17 13 13 16 9 13 5 13 0 16Z')}${pen('M0 0C5-3 9-3 13 0 17-3 21-3 26 0V16C21 13 17 13 13 16 9 13 5 13 0 16ZM13 0V16M3 5h6M3 9h6M17 5h6M17 9h6', 1.5)}</g>`,
  parrot: `${felt('#5fae5a', 'M42 12C58 4 72 14 70 30 70 44 62 56 48 60L36 74 38 56C30 46 30 20 42 12Z')}${felt('#e4523a', 'M42 12C50 7 60 8 65 14L58 24 40 26C39 20 40 14 42 12Z')}${felt('#f0b83c', 'M40 22 30 26C28 32 31 36 36 36L42 30Z')}${pen('M42 12C58 4 72 14 70 30 70 44 62 56 48 60L36 74 38 56C30 46 30 20 42 12ZM40 22 30 26C28 32 31 36 36 36L42 30M58 28C54 40 50 48 44 54M64 32C61 42 56 50 50 55M46 62v6M54 58v8M34 67H72')}${dot(48, 19, 2.2)}<g transform="translate(74 48)">${felt('#e9b562', 'M0 4C0-2 18-2 18 4L16 16H2Z')}${pen('M0 4C0-2 18-2 18 4L16 16H2ZM5 5h8M6 9h5', 1.6)}</g>`,
  ferry: `${felt('#d95a45', 'M8 44H88L78 60H18Z')}${felt('#fff', 'M24 30H66V44H24ZM32 20H52V30H32Z')}${felt('#e8b84a', 'M57 14H66V30H57Z')}${pen('M8 44H88L78 60H18ZM24 30H66V44H24ZM32 20H52V30H32ZM57 14H66V30H57ZM31 37h4M41 37h4M51 37h4M66 10c4-6 9-2 7-7M72 13c6-3 9 1 13-4')}${pen('M2 66c6-5 10 3 16 0s10 3 16 0 10 3 16 0 10 3 16 0 10 3 16 0 8 2 12-1', 1.8)}<g transform="translate(72 30)">${felt('#fff', 'M0 6H13V14H0Z')}${pen('M0 6H13V14H0ZM0 9.500c3 2 4-1 6.500.500s4-1 6.500 0M6.500 6V1', 1.5)}</g>`,
  snowman: `<g stroke-linecap="round" fill="none" stroke-width="3"><path stroke="#5b8fd0" d="M50 71C35 72 30 58 40 50 60 40 72 58 62 67 58 71 54 71 50 71ZM49 48C38 47 38 33 49 31 61 31 64 45 54 48ZM49 31C42 29 43 18 51 18 59 18 60 29 53 31"/><path stroke="#8a5a34" d="M40 40 18 30M24 33 20 24M61 39 84 28M78 31 84 36M60 44 86 50M79 48 84 43"/><path stroke="#e0762c" stroke-width="4" d="M51 25 63 27"/><path stroke="#23242f" d="M40 18H61M44 17 45 7H57L58 17M47 23v.5M55 22v.5M50 37v.5M50 43v.5"/><path stroke="#f0b83c" d="M6 10 12 16M4 20H12M16 4 17 12"/></g>`,
  choir: `${pen('M12 52H46C46 64 40 70 29 70S12 64 12 52ZM46 55c9-3 10 9-2 9M8 73H52', 2)}${pen('M22 46c-4-5 4-8 0-13M32 46c-4-5 4-8 0-13', 1.6)}${quaver(64, 34)}${quaver(82, 26)}${quaver(74, 54)}${pen('M2 20c30-8 66-12 96-14M2 25c30-8 66-12 96-14', 0.9)}`,
  duck: `${felt('#fff', 'M8 40H92C92 58 84 66 70 66H30C16 66 8 58 8 40Z')}${felt('#f3c843', 'M46 36C46 30 52 28 55 30 53 20 60 14 67 18 72 21 71 28 67 31 74 34 72 40 70 40H50Z')}${felt('#e07a35', 'M71 22 80 24 71 27Z')}${pen('M4 40H96M8 40C8 58 16 66 30 66H70C84 66 92 58 92 40M20 66l-4 7M80 66l4 7M46 36C46 30 52 28 55 30 53 20 60 14 67 18 72 21 71 28 67 31 74 34 72 40 70 40M71 22l9 2-9 3M20 40V22c0-6 9-6 9 0M15 28h10')}${dot(65, 22, 1.7)}${pen('M34 33v.5M38 28v.5M32 23v.5', 3)}${pen('M22 52c5-5 9-5 13 0-4 5-8 5-13 0ZM22 52l-5-4v8Z', 1.5)}`,
  helmet: `<g transform="rotate(7 50 40)">${felt('#c3cdd6', 'M28 34C28 14 72 14 72 34V58L58 68H42L28 58Z')}${felt('#d8543c', 'M50 16C44 2 66-2 78 10 68 8 60 12 56 18Z')}${pen('M28 34C28 14 72 14 72 34V58L58 68H42L28 58ZM28 36H72M34 42H66V47H34ZM50 47V66M42 54v7M58 54v7M50 16C44 2 66-2 78 10 68 8 60 12 56 18')}</g><circle cx="13" cy="60" r="6.500" fill="#3a78c8"/>${pen('M10 73h7', 1.4)}`,
  umbrella: `${felt('#4a68a8', 'M46 8 40 48C38 56 44 60 50 60S62 56 60 48L54 8Z')}${pen('M46 8 40 48C38 56 44 60 50 60S62 56 60 48L54 8ZM50 2V10M50 14 47 58M52 14 55 58M50 60V66c0 7-10 7-10 1')}${pen('M22 72C34 68 66 68 80 72', 1.6)}<g fill="#6f8fc4"><path d="M28 50c3 5 4 7 0 9-4-2-3-4 0-9ZM72 44c3 5 4 7 0 9-4-2-3-4 0-9ZM68 62c2 3 3 5 0 6-3-1-2-3 0-6ZM33 64c2 3 3 5 0 6-3-1-2-3 0-6Z"/></g>`,
  anchor: `${pen('M50 14V62M38 24H62M26 46C28 60 40 66 50 68 60 66 72 60 74 46M26 46l-5 8M26 46l8 4M74 46l5 8M74 46l-8 4', 3.2)}<circle cx="50" cy="9" r="5" fill="none" stroke="currentColor" stroke-width="3"/>${pen('M62 24C76 22 70 40 82 38 92 36 90 52 82 56', 1.6)}`,
  pudding: `${felt('#f0c67a', 'M28 40C28 16 72 16 72 40Z')}${felt('#8a4b26', 'M30 34C32 16 68 16 70 34 64 38 62 30 56 34S46 38 42 33 34 39 30 34Z')}${felt('#fff', 'M16 40H84C84 60 70 68 50 68S16 60 16 40Z')}${pen('M28 40C28 16 72 16 72 40M16 40H84C84 60 70 68 50 68S16 60 16 40ZM38 73H62')}<text x="50" y="58" text-anchor="middle" font-size="13" font-weight="700" fill="currentColor" style="font-family:var(--f-quick)">JONAH</text>${pen('M41 20.500l6 2M59 20.500l-6 2M45 27.500h10', 1.8)}`,
  hat: `${felt('#2c2d42', 'M26 24H70L66 62H30Z')}${felt('#b34a9a', 'M29 50H67.500L66.500 57H29.800Z')}${pen('M26 24H70L66 62H30ZM14 62C30 70 66 70 82 62M29 50H67.500')}${felt('#fff', 'M38 24 32 8C36 4 40 8 42 13L43 2C48-1 50 3 50 8L55 1C60 2 58 8 56 12L62 9C66 13 60 18 56 24Z')}${pen('M38 24 32 8C36 4 40 8 42 13L43 2C48-1 50 3 50 8L55 1C60 2 58 8 56 12L62 9C66 13 60 18 56 24')}${pen('M80 14l3 6 6 2-6 2-3 6-3-6-6-2 6-2ZM14 34l2 4 4 1-4 2-2 4-1-4-5-2 5-1Z', 1.5)}`,
  pigeons: `${pen('M2 56H98M2 70H98M14 56V70M32 56V70M50 56V70M68 56V70M86 56V70', 2)}<g transform="translate(20 26)">${felt('#b9bfcc', 'M0 14C2 4 10 0 16 2 18-6 28-7 30 0L36 3 30 5C32 18 24 28 12 28L-8 24Z')}${pen('M0 14C2 4 10 0 16 2 18-6 28-7 30 0L36 3 30 5C32 18 24 28 12 28L-8 24ZM8 14c6-2 10 0 14 4')}${dot(25, 0, 1.6)}</g><g transform="translate(88 28) scale(-.85 .85)">${felt('#d3cbc3', 'M0 14C2 4 10 0 16 2 18-6 28-7 30 0L36 3 30 5C32 18 24 28 12 28L-8 24Z')}${pen('M0 14C2 4 10 0 16 2 18-6 28-7 30 0L36 3 30 5C32 18 24 28 12 28L-8 24ZM8 14c6-2 10 0 14 4')}${dot(25, 0, 1.6)}</g>`,
  sealed: `${felt('#fff', 'M14 24H86V68H14Z')}${pen('M14 24H86V68H14ZM14 24 50 50 86 24M14 68 40 43M86 68 60 43')}${felt('#c43a2c', 'M50 40c6-1 10 4 9 9s-6 9-11 8-8-6-7-10 4-6 9-7Z')}${pen('M46 48l3 3 6-6', 1.8)}<path fill="#7fa9d8" d="M80 6c4 7 6 10 0 13-6-3-4-6 0-13Z" opacity=".8"/>`,
  door: `${felt('#8a5a34', 'M30 72V30C30 6 70 6 70 30V72Z')}${pen('M30 72V30C30 6 70 6 70 30V72M22 72V29C22-3 78-3 78 29V72M12 72H88M43.300 14V72M56.700 14V72', 2.2)}${pen('M50 38a5.500 5.500 0 1 0 .1 0Z', 2.6)}${dot(50, 36, 2.4)}${pen('M62 56h5M20 40l-9-4M20 50H9M80 40l9-4M80 50H91', 2)}`,
};

/** A photograph with a paper clip: a bride, a dog called Professor, and somebody on the other end of the lead. */
const WEDDING = `<svg class="photo" viewBox="0 0 128 92" aria-hidden="true"><rect width="128" height="92" fill="#fff"/><path fill="#a9d7ee" d="M6 6H122V80H6Z"/><path fill="#86bf6c" d="M6 58C40 50 80 54 122 50V80H6Z"/><path fill="#e8dcc6" d="M88 20 104 10 120 20V56H88Z"/><path fill="#7d6a5a" d="M99 36h10v20H99Z"/><g stroke="#23242f" stroke-width="1.800" stroke-linejoin="round" stroke-linecap="round"><path fill="#fff" d="M44 34 34 76H62L52 34Z"/><path fill="#fff" d="M48 20C40 26 36 44 30 58 38 54 42 42 44 34"/><circle cx="48" cy="25" r="6" fill="#d9a27e"/><path fill="#5a3522" d="M42 25C41 16 55 16 54 25 51 21 46 21 42 25Z"/><path fill="none" d="M52 38 62 48"/><path fill="#c98a4b" d="M62 60C62 52 70 50 78 52L84 46 88 52 84 58 82 70H78L77 62 68 63 66 71H62ZM62 58C58 56 58 50 61 49"/><path fill="#3c6b9a" d="M98 40 112 46 106 60 94 52Z"/><circle cx="95" cy="38" r="5.500" fill="#e9b996"/><path fill="none" d="M94 52 86 56M106 60 116 68M100 56 110 74M96 48C90 48 88 50 82 52"/></g><g fill="#e8627a"><path d="M62 46c3-3 5 0 3 3s-6 1-3-3ZM66 44c3-2 5 1 2 3Z"/></g></svg>`;

/** Who wrote it: paper, hand, ink, head, what is drawn at the end. */
const HANDS = {
  1: { paper: 'laid', hand: 'script', ink: '72 52 140', drawn: 'paw' },
  2: { paper: 'kraft', hand: 'quick', ink: '44 38 40', drawn: 'crows' },
  3: { paper: 'rose', hand: 'book', ink: '30 98 66', drawn: 'parrot' },
  4: { paper: 'table', hand: 'hand', ink: '34 58 138', drawn: 'ferry', head: '<div class="hd times"><b>Ferry</b><i>08</i><i>09</i><i>10</i><i>11</i><i>12</i><i>13</i><i>14</i><i>15</i><i>16</i></div>' },
  5: { paper: 'squared', hand: 'hand', ink: '30 30 44', drawn: 'snowman' },
  6: { paper: 'staves', hand: 'script', ink: '94 58 34', drawn: 'choir' },
  7: { paper: 'carbon', hand: 'type', ink: '52 34 92', drawn: 'duck' },
  8: { paper: 'form', hand: 'hand', ink: '28 62 140', drawn: 'helmet', head: '<div class="hd report"><b>Night report</b><span>Town museum</span><i>Room</i><i>Hour</i></div>' },
  9: { paper: 'wet', hand: 'script', ink: '30 50 92', drawn: 'umbrella' },
  '4b': { paper: 'log', hand: 'hand', ink: '26 40 84', drawn: 'anchor' },
  10: { paper: 'crest', hand: 'type', ink: '66 32 28', head: `<div class="hd hotel"><svg viewBox="0 0 60 34" aria-hidden="true"><path fill="none" stroke="currentColor" stroke-width="1.700" stroke-linejoin="round" d="M4 32V18M4 26H56V32M56 26C56 18 48 17 40 18L22 19V26M6 22a4 3 0 0 1 14 0v4H6ZM22 8l1.500 3 3 .5-2.300 2 .600 3-2.800-1.500L19.200 16.500l.6-3-2.300-2 3-.500ZM34 4l1.500 3 3 .5-2.300 2 .6 3-2.800-1.500-2.800 1.500.6-3-2.300-2 3-.500ZM46 8l1.500 3 3 .5-2.300 2 .600 3-2.800-1.500-2.800 1.500.6-3-2.300-2 3-.5Z"/></svg><b>The Quiet Bay Hotel</b></div>` },
  11: { paper: 'torn', hand: 'quick', ink: '24 24 36', drawn: 'pudding' },
  12: { paper: 'card', hand: 'quick', ink: '38 62 128', photo: WEDDING },
  13: { paper: 'party', hand: 'script', ink: '112 36 116', drawn: 'hat' },
  14: { paper: 'cream', hand: 'book', ink: '84 54 32', drawn: 'pigeons' },
  15: { paper: 'town', hand: 'type', ink: '28 30 44', drawn: 'sealed', head: `<div class="hd town"><svg viewBox="0 0 30 36" aria-hidden="true"><path fill="none" stroke="currentColor" stroke-width="1.800" stroke-linejoin="round" d="M2 2H28V18C28 27 21 32 15 35 9 32 2 27 2 18ZM2 14H28M15 14V35M7 8h4M19 8h4M6 20l3-3 3 3v6H6ZM19 18v9M23 18v9"/></svg><b>Town Hall</b><span>Office of the Clerk</span></div>` },
  16: { paper: 'burnt', hand: 'old', ink: '58 26 14', drawn: 'door' },
  file: { paper: 'studio', hand: 'cond', ink: '26 28 40', head: '<div class="hd studio"><svg viewBox="0 0 100 110" aria-hidden="true"><path fill="currentColor" fill-rule="evenodd" d="M16 98V52a35 35 0 0 1 70 0v46H70V54a19 19 0 0 0-38 0v44ZM51 34c7 9 9 13 9 18a9 9 0 0 1-18 0c0-5 2-9 9-18ZM44 72h14v26H44Z"/></svg><b>Tallowgate</b><span>Player Happiness</span></div>' },
};
const ALL = Object.keys(HANDS).filter((k) => /^\d+$/.test(k));
/** A case that comes back in other words comes back on the same paper: `5r` is still Mrs. Okafor. */
export const handOf = (id, kind) => HANDS[kind === 'file' ? 'file' : id] ?? HANDS[parseInt(id, 10)] ?? HANDS[ALL[[...String(id)].reduce((a, c) => (a * 31 + c.charCodeAt(0)) % 9973, 7) % ALL.length]];

/** Which hands never slip: machines, and people who engrave. */
const EVEN = ['type', 'cond', 'old'];
/**
 * The words of one sentence. By hand no two of them stand on quite the same line. `lit` is `[from, to]`, the letters
 * that will light up, and `first` the number of the first of them.
 */
export function words(text, hand, seed, lit = null, first = 0) {
  const die = luck(seed);
  const even = EVEN.includes(hand);
  let at = 0;
  let n = first;
  return text
    .split(/(\s+)/)
    .map((w) => {
      const from = at;
      at += w.length;
      const on = lit && from < lit[1] && at > lit[0];
      const letters = on ? [...w].map((c, i) => (from + i >= lit[0] && from + i < lit[1] ? `<b class="proof" style="--i:${n++}">${/\s/.test(c) ? '\u00a0' : esc(c)}</b>` : esc(c))).join('') : esc(w);
      if (/^\s*$/.test(w)) return on ? `<b class="proof gap" style="--i:${n - 1}"> </b>` : ' ';
      return even ? `<i class="w">${letters}</i>` : `<i class="w" style="--y:${((die() - 0.5) * 0.07).toFixed(3)}em;--r:${((die() - 0.5) * 1.5).toFixed(2)}deg">${letters}</i>`;
    })
    .join('');
}
/** The whole of it. Its sentences are `[data-mark]`; with `pick` the cursor can stand on them. */
export function letter({ id = '', kind = 'case', letter: lines = [], from = '' }, { pick = false } = {}) {
  const h = handOf(id, kind);
  const el = document.createElement('article');
  el.className = `missive p-${h.paper} h-${h.hand}${h.photo ? ' has-photo' : ''}`;
  el.style.setProperty('--pen-in', h.ink);
  el.dataset.hand = h.hand;
  el.innerHTML = `<div class="paper">${h.head ?? ''}<p class="text">${h.photo ?? ''}${lines.map((t, i) => `<span class="line" data-mark="${i}"${pick ? ' role="button" tabindex="0" aria-pressed="false"' : ''}>${words(t, h.hand, i * 13 + 5)}</span>`).join(' ')}</p><footer><span class="sign">${esc(from)}</span>${h.drawn ? `<svg class="drawn" viewBox="0 0 100 74" aria-hidden="true">${DRAWN[h.drawn]}</svg>` : ''}</footer></div>`;
  return el;
}
