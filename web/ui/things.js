// Things, drawn flat with ink and two tones, like everything one can touch in this game: what is paid with, what is
// sold, and what the people who sell it hold in their hands. Each stands on the lower edge of its picture.
import { luck } from '../crack.js';
import { icon } from '../icons.js';
import { esc } from '../parts.js';

export const INK = '#14151f';
const LINE = `stroke="${INK}" stroke-width="3.2" stroke-linejoin="round" stroke-linecap="round"`;
/** A shape with a line round it. */
const inked = (d, fill, more = '') => `<path d="${d}" fill="${fill}" ${LINE} ${more}/>`;
/** A shape without one: light or shade. */
const wash = (d, fill, a = 1) => `<path d="${d}" fill="${fill}"${a < 1 ? ` opacity="${a}"` : ''}/>`;
const stroke = (d, color, w, more = '') => `<path d="${d}" fill="none" stroke="${color}" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round" ${more}/>`;
const drawing = (w, h, body, cls = '', name = '') => `<svg class="drawn ${cls}" viewBox="0 0 ${w} ${h}" ${name ? `role="img" aria-label="${esc(name)}"` : 'aria-hidden="true"'}>${body}</svg>`;

// ------------------------------------------------------------ What is paid with

/** `n` crowns in a pile, its foot in the middle of the picture. */
function pile(n, x, y, seed) {
  const die = luck(seed);
  let out = '';
  let dx = 0;
  for (let i = 0; i < n; i++) {
    dx = (die() - 0.5) * 5;
    const [cx, cy] = [x + dx, y - i * 6.4];
    out += `<path fill="#c98d2b" ${LINE} stroke-width="2.600" d="M${cx - 21} ${cy - 6}v6a21 7.500 0 0 0 42 0v-6"/><ellipse cx="${cx}" cy="${cy - 6}" rx="21" ry="7.500" fill="#f2bd4e" stroke="${INK}" stroke-width="2.600"/>`;
    if (i === n - 1) out += `<ellipse cx="${cx}" cy="${cy - 6.300}" rx="14" ry="4.600" fill="#ffd98a"/><path fill="#a86f1c" d="M${cx - 7} ${cy - 4}l-1.500-5 4 2.200 4.500-3.200 4.500 3.200 4-2.200-1.500 5Z"/>`;
  }
  return out;
}
const purse = (x, y) => `${inked(`M${x - 24} ${y}C${x - 44} ${y - 8} ${x - 42} ${y - 48} ${x - 12} ${y - 60}H${x + 12}C${x + 42} ${y - 48} ${x + 44} ${y - 8} ${x + 24} ${y}Z`, '#9a5f38')}${wash(`M${x + 6} ${y - 58}C${x + 40} ${y - 46} ${x + 42} ${y - 9} ${x + 23} ${y - 2}H${x}C${x + 18} ${y - 14} ${x + 20} ${y - 40} ${x + 6} ${y - 58}Z`, INK, 0.2)}${inked(`M${x - 13} ${y - 60}C${x - 20} ${y - 70} ${x - 20} ${y - 76} ${x - 14} ${y - 78}L${x - 6} ${y - 72} ${x} ${y - 79} ${x + 7} ${y - 72} ${x + 14} ${y - 78}C${x + 20} ${y - 75} ${x + 19} ${y - 69} ${x + 13} ${y - 60}Z`, '#b87848')}${stroke(`M${x - 14} ${y - 60}H${x + 14}`, '#e9d7a8', 5)}<text x="${x}" y="${y - 20}" text-anchor="middle" style="font:700 22px var(--f-cond)" fill="#f6e3b8">100</text>`;

/**
 * So many crowns: piles of ten, and purses of a hundred if it gets serious. How wide the picture is depends on the
 * price, which is as it should be.
 */
export function crowns(n, cls = '') {
  const bags = Math.min(6, Math.floor((n - 1) / 100));
  const rest = n - bags * 100;
  const piles = Array.from({ length: Math.ceil(rest / 10) }, (_, i) => Math.min(10, rest - i * 10));
  // Two rows, the full ones behind.
  const back = Math.ceil(piles.length / 2);
  const wide = Math.max(60, bags * 76 + Math.max(back, 1) * 48 + 34);
  let out = '';
  for (let i = 0; i < bags; i++) out += purse(44 + i * 76, 112);
  const x0 = bags * 76 + 32;
  piles.forEach((k, i) => i < back && (out += pile(k, x0 + i * 48, 100, n * 7 + i)));
  piles.forEach((k, i) => i >= back && (out += pile(k, x0 + 20 + (i - back) * 48, 113, n * 7 + i)));
  return drawing(wide, 120, out, `crowns ${cls}`);
}

const T = {
  coins: () => `<g transform="translate(18 -1)">${pile(5, 22, 102, 3)}${pile(3, 62, 104, 5)}${pile(2, 41, 113, 8)}</g>`,
  ash: () => `${wash('M16 111c8-26 28-42 46-42s34 16 44 42Z', '#7d7a80')}${inked('M14 112c10-28 28-43 47-43s34 15 46 43Z', '#8d8a90')}${wash('M66 70c16 4 30 20 38 40H74c4-16 2-30-8-40Z', INK, 0.24)}${wash('M34 92l12-9 8 7-11 9ZM62 86l9-5 5 6-9 5ZM52 104l8-5 9 6-9 5Z', '#c9c6cb')}${stroke('M44 100l5 3M70 98l5-2M83 104l6 1', '#ff7a35', 4)}${stroke('M52 60c-9-9 7-14 0-27M71 56c-7-8 6-13 1-23', '#b9b6bd', 4)}`,
  ink: () => `${inked('M42 24H78V40H42Z', '#b98d5c')}${inked('M36 38H84L86 48C104 55 108 68 108 80V104Q108 113 99 113H21Q12 113 12 104V80C12 68 16 55 34 48Z', '#cfe3ea')}${wash('M16 84C22 70 34 80 46 74S70 62 82 72 100 74 105 82V104Q105 110 99 110H21Q15 110 15 104Z', '#1c1d2b')}<ellipse cx="50" cy="90" rx="7.500" ry="9" fill="#fff"/><ellipse cx="76" cy="90" rx="7.500" ry="9" fill="#fff"/><circle cx="52" cy="92" r="3.400" fill="${INK}"/><circle cx="74" cy="92" r="3.400" fill="${INK}"/>${stroke('M40 79l16 6M86 79l-16 6', '#1c1d2b', 6)}${stroke('M56 104q7-4 14 0', '#fff', 3)}${stroke('M22 68c1-6 6-10 13-13', '#fff', 5)}`,
  paper: () => `${inked('M22 112V52L10 20 42 40H78L110 20 98 52V112L79 100 60 112 41 100Z', '#fbf5e6')}${wash('M60 112V46L98 52V112L79 100Z', '#cfc2a4')}${wash('M42 40 10 20 22 52 41 62Z', '#e9dec4')}${stroke('M41 100V46M79 100V46M60 112V48M22 52l19-10M98 52 79 42', INK, 2.4)}${stroke('M46 60h9M46 68h7M66 74l8 2M66 82l7 2', '#9a8f78', 2.4)}`,
  wax: () => `<g transform="rotate(-7 40 80)">${inked('M58 38C34 34 14 52 14 76S32 112 54 112L48 92 58 78 47 60Z', '#c22d1c')}${stroke('M27 62c4-9 11-13 19-14', '#f08a6e', 5)}</g><g transform="translate(9 -4) rotate(9 80 80)">${inked('M58 38C84 36 104 54 104 77S84 113 60 112L52 92 62 78 51 60Z', '#a82415')}${stroke('M94 66c2 12-3 24-14 31', INK, 5, 'opacity=".22"')}</g><path fill="none" stroke="#7a140a" stroke-width="4" d="M36 62a22 22 0 0 0 4 32M88 58a22 22 0 0 1-2 34"/>`,
  key: () => `${stroke('M60 40V106M60 96H78M60 84H74', INK, 15)}${stroke('M60 40V106M60 96H78M60 84H74', '#5b606e', 8.4)}<circle cx="60" cy="24" r="17" fill="none" stroke="${INK}" stroke-width="13"/><circle cx="60" cy="24" r="17" fill="none" stroke="#5b606e" stroke-width="6.600"/>${stroke('M50 13a16 16 0 0 1 10-4', '#a7adba', 3)}<g transform="rotate(9 46 58)"><circle cx="44" cy="60" r="21" fill="#d8a768" ${LINE}/>${stroke('M31 52q13-7 26 0M30 62q14-6 28 1', '#b8854a', 2.6)}<text x="44" y="70" text-anchor="middle" style="font:700 27px var(--f-cond)" fill="#5a2a1c">7</text></g>`,
  draught: () => `${inked('M47 14H73V30H47Z', '#b98d5c')}${inked('M44 28H76V36C74 44 76 48 84 56 100 70 106 82 102 96 98 108 88 113 60 113S22 108 18 96C14 82 20 70 36 56 44 48 46 44 44 36Z', '#e8d9cf')}${wash('M27 74C40 66 52 80 66 74S88 68 95 76C101 88 100 98 93 104 86 109 78 110 60 110S34 109 27 104C20 98 20 86 27 74Z', '#c22d1c')}${wash('M76 74C88 68 92 72 95 76 101 88 100 98 93 104 86 109 78 110 66 110 84 102 88 88 76 74Z', INK, 0.2)}${stroke('M34 82c-3 7-2 13 2 17M50 40c0 6-4 11-9 16', '#fff', 5)}`,
  wicksteel: () => `${inked('M14 112 26 78H98L110 112Z', '#343747')}${wash('M14 112 26 78H98L95 86H36L26 112Z', '#5a5f76')}${inked('M26 78 36 62H88L98 78Z', '#474b60')}<path class="wick" fill="#ffb648" d="M32 72 35 68H89L92 72Z"/><path class="wick" fill="#ffb648" d="M24 98H100L102 103H22Z"/>${stroke('M60 52c-5-7 4-9 0-17M46 54c-4-5 3-8 1-12M76 54c-4-5 3-8 1-12', '#ffcf7a', 3.4)}`,
};
/** The same under other names. */
const LIKE = { coin: 'coins', crowns: 'coins', flask: 'draught', letter: 'paper', seal: 'wax' };

/** One of a kind, or its icon if nobody has drawn it. */
export function thing(k, name = '', cls = '') {
  const f = T[k] ?? T[LIKE[k]];
  return f ? drawing(120, 120, f(), cls, name) : `<span class="drawn none ${cls}">${icon(k)}</span>`;
}
export const drawnThing = (k) => !!(T[k] ?? T[LIKE[k]]);

// ------------------------------------------------------------ The forge

/** Joss Ferrow says that anybody can hit hard. Its head is at 0, 0, and it strikes downwards. */
const hammer = `<g ${LINE}><path d="M4-6 96-12 98-3 6 5Z" fill="#c99a62"/><path d="M58-10.500 72-11.500 73-2.500 59-1Z" fill="#b8382a"/><path d="M-13-20H11V-10L6-6V6L11 10V20H-13V10L-9 6V-6L-13-10Z" fill="#b3bccd"/></g>${wash('M4-18H9V-10L4-6V6L9 10V18H4Z', INK, 0.22)}${stroke('M-9-16v5', '#fff', 3)}`;

/** Her right hand with the smallest hammer in the world, seen from the other side of the anvil. */
export const hammerhand = (cls = '') =>
  `<svg class="drawn ${cls}" viewBox="0 0 420 470" aria-hidden="true">
    ${inked('M150-20C128 60 120 120 132 196L298 206C322 130 330 60 332-20Z', '#8a5538')}${wash('M262-20C262 70 258 140 246 203L298 206C322 130 330 60 332-20Z', INK, 0.24)}${stroke('M164 20C152 80 148 120 152 160', '#b67b56', 9)}
    ${inked('M122 176C160 192 268 196 312 182L318 236C270 252 158 250 116 230Z', '#5a3822')}${stroke('M128 192c50 12 130 14 178 4M124 220c50 14 136 16 188 6', '#c79a6a', 3, 'stroke-dasharray="9 7"')}${wash('M262 192 312 184 318 236 262 245Z', INK, 0.25)}
    ${inked('M116 236C92 262 84 300 98 332L150 372H290C328 356 344 300 318 238 262 256 160 254 116 236Z', '#8a5538')}${wash('M318 238C344 300 328 356 290 372H242C286 340 292 290 276 249Z', INK, 0.22)}
    <g transform="rotate(14 330 330)">${inked('M296 300C300 276 326 268 340 280 372 300 400 268 414 244 428 236 440 248 434 264 420 306 380 344 336 344 306 344 292 326 296 300Z', '#8a5538')}${stroke('M414 252l8 4', '#d9a987', 5)}</g>
    ${inked('M242 330C240 306 262 296 280 304S304 330 300 356C298 388 284 408 266 408S240 388 242 330Z', '#925c3d')}${inked('M192 336C188 310 212 298 232 306S256 336 254 366C252 400 238 420 218 420S192 396 192 336Z', '#925c3d')}
    <g class="tap"><g transform="translate(52 432) rotate(-24)">${hammer}</g></g>
    ${inked('M142 334C138 306 162 296 182 304S208 334 204 362C200 392 184 408 166 406 146 404 142 384 142 334Z', '#9a6343')}${stroke('M152 330c0-12 8-18 18-18M204 328c2-10 8-15 16-16M254 322c2-8 7-12 14-13', '#c48c66', 6)}
    ${inked('M100 330C78 312 60 318 58 338 56 362 84 392 120 404 142 410 158 402 156 386 154 372 138 366 126 356Z', '#9a6343')}${stroke('M70 336c4 16 18 30 38 40', '#c48c66', 6)}${stroke('M140 398q10 0 11-9', INK, 2.4)}
  </svg>`;

/** Her left one, which holds down whatever would like to be somewhere else. */
export const holdhand = (cls = '') =>
  `<svg class="drawn ${cls}" viewBox="0 0 420 330" aria-hidden="true">
    ${inked('M120-20C116 30 118 60 130 104L306 100C320 60 322 24 322-20Z', '#8a5538')}${wash('M258-20C262 30 258 70 246 102L306 100C320 60 322 24 322-20Z', INK, 0.24)}
    ${inked('M118 86C160 104 270 104 316 84L322 134C272 154 160 152 112 134Z', '#5a3822')}${stroke('M124 102c50 12 136 12 186 0M120 126c50 14 144 14 194 2', '#c79a6a', 3, 'stroke-dasharray="9 7"')}
    ${inked('M112 140C74 166 62 204 74 236H336C356 200 350 164 322 140 266 160 166 158 112 140Z', '#8a5538')}${wash('M322 140C350 164 356 200 336 236H270C292 206 292 176 282 152Z', INK, 0.22)}
    ${inked('M340 176C366 178 392 196 398 220 402 242 384 250 368 240L322 214Z', '#8a5538')}
    ${[[82, 0], [146, 8], [210, 8], [274, 0]].map(([x, y]) => `${inked(`M${x} ${212 + y}C${x} ${190 + y} ${x + 58} ${190 + y} ${x + 58} ${212 + y}L${x + 56} ${270 + y}C${x + 54} ${300 + y} ${x + 6} ${300 + y} ${x + 4} ${270 + y}Z`, '#9a6343')}${stroke(`M${x + 12} ${222 + y}c0-8 6-12 14-12`, '#c48c66', 6)}${inked(`M${x + 15} ${272 + y}q14-9 28 0v8q-14 12-28 0Z`, '#c9906c', 'stroke-width="2.400"')}`).join('')}
  </svg>`;

/** The anvil. Its upper side is wide enough to do business on. */
export const anvil = (cls = '') =>
  `<svg class="drawn ${cls}" viewBox="0 0 1200 520" preserveAspectRatio="xMidYMin slice" aria-hidden="true">
    ${inked('M20 118C70 172 190 214 320 222 372 226 404 262 404 320V540H852V320C852 262 884 230 940 226H1150V150Z', '#4a4e5c')}${wash('M720 224H1150V152H700Z M640 224H940C884 230 852 262 852 320V540H700Z', INK, 0.24)}
    ${inked('M20 118C110 72 210 54 318 50H1098L1172 152H300C200 156 90 150 20 118Z', '#9aa3b4')}${wash('M20 118C110 72 210 54 318 50H470L420 152H300C200 156 90 150 20 118Z', '#b9c1cf')}${wash('M1000 50H1098L1172 152H1040Z', INK, 0.13)}
    ${stroke('M318 60H1088', '#e6eaf2', 6)}${stroke('M516 112l70-8M640 88l44 4M760 124l90-10M906 92l52 6M360 98l60-6M470 132l34-4', '#6d7484', 3.4)}<rect x="1016" y="82" width="38" height="24" fill="#2b2d38" ${LINE} transform="skewX(24) translate(-46 0)"/>
    ${stroke('M404 330c6-60 40-84 80-92M150 176c60 24 130 36 190 40', '#6d7484', 5)}<text x="628" y="352" text-anchor="middle" style="font:700 62px var(--f-cond);letter-spacing:.06em" fill="#363945">FERROW</text><path fill="none" stroke="#363945" stroke-width="5" d="M500 376H756"/>
  </svg>`;
