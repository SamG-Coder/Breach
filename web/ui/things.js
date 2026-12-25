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
    ${inked('M196-560C176-300 128 40 132 196L298 206C322 130 400-300 412-560Z', '#8a5538')}${wash('M330-560C322-300 262 60 246 203L298 206C322 130 400-300 412-560Z', INK, 0.24)}${stroke('M168-120C156 0 148 90 152 160', '#b67b56', 9)}
    ${inked('M122 176C160 192 268 196 312 182L318 236C270 252 158 250 116 230Z', '#5a3822')}${stroke('M128 192c50 12 130 14 178 4M124 220c50 14 136 16 188 6', '#c79a6a', 3, 'stroke-dasharray="9 7"')}${wash('M262 192 312 184 318 236 262 245Z', INK, 0.25)}
    ${inked('M116 236C92 262 84 300 98 332L150 372H290C328 356 344 300 318 238 262 256 160 254 116 236Z', '#8a5538')}${wash('M318 238C344 300 328 356 290 372H242C286 340 292 290 276 249Z', INK, 0.22)}
    ${inked('M300 268C318 250 334 236 340 208 346 178 372 168 388 182 404 198 394 226 380 252 364 284 346 310 316 322Z', '#8a5538')}${stroke('M372 186c8-3 14 2 14 9', '#d9a987', 5)}${stroke('M352 236l14 8', INK, 2.4, 'opacity=".5"')}
    ${inked('M242 330C240 306 262 296 280 304S304 330 300 356C298 388 284 408 266 408S240 388 242 330Z', '#925c3d')}${inked('M192 336C188 310 212 298 232 306S256 336 254 366C252 400 238 420 218 420S192 396 192 336Z', '#925c3d')}
    <g transform="translate(38 440) rotate(-27) scale(1.12)">${hammer}</g>
    ${inked('M142 334C138 306 162 296 182 304S208 334 204 362C200 392 184 408 166 406 146 404 142 384 142 334Z', '#9a6343')}${stroke('M152 330c0-12 8-18 18-18M204 328c2-10 8-15 16-16M254 322c2-8 7-12 14-13', '#c48c66', 6)}
    ${inked('M100 330C78 312 60 318 58 338 56 362 84 392 120 404 142 410 158 402 156 386 154 372 138 366 126 356Z', '#9a6343')}${stroke('M70 336c4 16 18 30 38 40', '#c48c66', 6)}${stroke('M140 398q10 0 11-9', INK, 2.4)}
  </svg>`;

/** Her left one, which holds down whatever would like to be somewhere else. */
export const holdhand = (cls = '') =>
  `<svg class="drawn ${cls}" viewBox="0 0 420 330" aria-hidden="true">
    ${inked('M20-560C40-300 100 0 130 104L306 100C300-20 270-300 250-560Z', '#8a5538')}${wash('M170-560C190-300 240-20 246 102L306 100C300-20 270-300 250-560Z', INK, 0.24)}
    ${inked('M118 86C160 104 270 104 316 84L322 134C272 154 160 152 112 134Z', '#5a3822')}${stroke('M124 102c50 12 136 12 186 0M120 126c50 14 144 14 194 2', '#c79a6a', 3, 'stroke-dasharray="9 7"')}
    ${inked('M112 140C74 166 62 204 74 236H336C356 200 350 164 322 140 266 160 166 158 112 140Z', '#8a5538')}${wash('M322 140C350 164 356 200 336 236H270C292 206 292 176 282 152Z', INK, 0.22)}
    ${inked('M340 176C366 178 392 196 398 220 402 242 384 250 368 240L322 214Z', '#8a5538')}
    ${[[82, 0], [146, 8], [210, 8], [274, 0]].map(([x, y]) => `${inked(`M${x} ${212 + y}C${x} ${190 + y} ${x + 58} ${190 + y} ${x + 58} ${212 + y}L${x + 56} ${270 + y}C${x + 54} ${300 + y} ${x + 6} ${300 + y} ${x + 4} ${270 + y}Z`, '#9a6343')}${stroke(`M${x + 12} ${222 + y}c0-8 6-12 14-12`, '#c48c66', 6)}${inked(`M${x + 15} ${272 + y}q14-9 28 0v8q-14 12-28 0Z`, '#c9906c', 'stroke-width="2.400"')}`).join('')}
  </svg>`;

/** The anvil, from where somebody stands who wants something: its upper side is wide enough to do business on. */
export const anvil = (cls = '') =>
  `<svg class="drawn ${cls}" viewBox="0 0 1400 700" preserveAspectRatio="none" aria-hidden="true">
    ${inked('M24 214C96 320 208 382 352 392L372 398C424 420 440 470 440 540V720H1120V540C1120 470 1140 430 1190 412H1392V318L700 260Z', '#454957')}${wash('M900 398H1392V318L1000 290ZM860 398H1190C1140 430 1120 470 1120 540V720H930C930 560 910 470 860 398Z', INK, 0.26)}
    ${inked('M24 214C120 128 250 70 420 62H1262L1392 330H352C214 326 96 286 24 214Z', '#98a1b3')}${wash('M24 214C120 128 250 70 420 62H640L520 330H352C214 326 96 286 24 214Z', '#b4bccb')}${wash('M1130 62H1262L1392 330H1220Z', INK, 0.12)}
    ${stroke('M400 72H1250', '#e8ecf4', 7)}${stroke('M366 322H1380', '#6d7484', 5)}${stroke('M560 120l96-12M720 96l60 4M880 146l130-14M1040 104l80 8M470 176l84-10M640 250l70-6M1080 250l120-10M820 286l60 4M420 270l50-4', '#717888', 4)}<path d="M1214 84H1262L1282 122H1230Z" fill="#2b2d38" ${LINE}/>
    ${stroke('M446 552c0-66-26-110-78-128M146 316c60 34 126 52 196 58', '#6d7484', 6)}<g opacity=".85"><text x="780" y="560" text-anchor="middle" style="font:700 88px var(--f-cond);letter-spacing:.08em" fill="#30333f">FERROW</text><path fill="none" stroke="#30333f" stroke-width="7" d="M590 588H970"/></g>
  </svg>`;

/** A board on two trestles, for whoever has no anvil. */
export const plank = (cls = '') =>
  `<svg class="drawn ${cls}" viewBox="0 0 1400 700" preserveAspectRatio="none" aria-hidden="true">${inked('M20 320H1392V430H20Z', '#8a5f3c')}${inked('M120 62H1262L1392 330H20Z', '#c08d5c')}${wash('M900 62H1262L1392 330H1040Z', INK, 0.12)}${stroke('M100 130H1296M66 204H1330M40 266H1362', '#8a5f3c', 4)}${stroke('M300 96h90M620 168h140M980 236h120M420 298h80M1080 100h60', '#9d7045', 4)}${inked('M200 430H270L250 720H140ZM1130 430H1200L1260 720H1150Z', '#6f4a2e')}${stroke('M130 72H1254', '#e2b985', 6)}</svg>`;

// ------------------------------------------------------------ The inn

/** A brass hook, and what is painted on the board behind it, so that everybody sees when something is missing. */
export const hook = () => `<svg class="drawn brasshook" viewBox="0 0 60 44" aria-hidden="true"><circle cx="30" cy="11" r="9" fill="#d9a441" ${LINE} stroke-width="2.600"/><circle cx="27" cy="8" r="2.600" fill="#fff" opacity=".8"/><path d="M30 14V26C30 38 46 40 47 27" fill="none" stroke="${INK}" stroke-width="10" stroke-linecap="round"/><path d="M30 14V26C30 38 46 40 47 27" fill="none" stroke="#d9a441" stroke-width="5.400" stroke-linecap="round"/></svg>`;
const KEY = 'M78 6a21 21 0 1 1-.1 0ZM78 17a10 10 0 1 0 .1 0ZM72 46H84V134H110V148H98V156H110V170H84V182H72Z';
/** A key as long as a hand, with a disc of wood that says what it is for. `out`: only where it would hang. */
export const bigkey = (k, out = false) => {
  const own = T[k] ?? T[LIKE[k]];
  const what = own ? `<svg x="17" y="80" width="58" height="58" viewBox="0 0 120 120" overflow="visible">${own()}</svg>` : `<g transform="translate(20 82) scale(2.200)" fill="#5a2a1c">${icon(k).replace(/^<svg[^>]*>|<\/svg>$/g, '')}</g>`;
  if (out) return `<svg class="drawn bigkey" viewBox="-8 0 130 190" aria-hidden="true"><path d="${KEY}M46 62a46 46 0 1 0 .1 0Z" fill="${INK}" opacity=".36"/></svg>`;
  return `<svg class="drawn bigkey" viewBox="-8 0 130 190" aria-hidden="true"><path d="${KEY}" fill="#5b606e" fill-rule="evenodd" ${LINE}/>${stroke('M64 16a20 20 0 0 1 12-6M75.500 50V130', '#a7adba', 3.4)}<path d="M70 44C58 48 52 54 50 64" fill="none" stroke="${INK}" stroke-width="7"/><path d="M70 44C58 48 52 54 50 64" fill="none" stroke="#c2a878" stroke-width="3"/>
    <circle cx="46" cy="108" r="47" fill="#d8a768" ${LINE}/><path d="M46 61a47 47 0 0 1 0 94 56 56 0 0 0 0-94Z" fill="${INK}" opacity=".14"/>${stroke('M10 94q36-15 68 0M4 113q44-17 84 2M14 134q32-13 64 0', '#bd8a50', 2.6)}<circle cx="49" cy="69" r="4.600" fill="#7a4d28" ${LINE} stroke-width="2"/>${what}</svg>`;
};

// ------------------------------------------------------------ By mail order

const felt = (d, fill) => `<g transform="translate(3 2.500)">${wash(d, fill)}</g>`;
const pen = (d, w = 3.4) => stroke(d, INK, w);
/** As in every catalogue: a drawing by somebody who has never had to sit on it. 240 by 240. */
const GOODS = {
  chair: () => `${felt('M70 28C68 18 80 14 118 14S166 18 164 28L158 104C156 112 82 112 78 104Z', '#5f9a92')}${felt('M58 118C58 108 74 108 118 108S178 108 178 118L176 140C176 148 62 148 60 140Z', '#5f9a92')}${pen('M70 28C68 18 80 14 118 14S166 18 164 28L158 104C156 112 82 112 78 104ZM58 118C58 108 74 108 118 108S178 108 178 118L176 140C176 148 62 148 60 140Z')}${pen('M82 30c-1 24 1 50 6 70M118 24V98M154 30c1 24-1 50-6 70', 2)}${pen('M48 84V122C48 128 52 130 58 130M188 84V122C188 128 184 130 178 130M36 84H62M174 84H200', 6)}${pen('M118 148V188M118 186L62 210M118 186 174 210M118 186V214', 7)}<circle cx="60" cy="216" r="7" fill="${INK}"/><circle cx="176" cy="216" r="7" fill="${INK}"/><circle cx="118" cy="221" r="7" fill="${INK}"/>${pen('M106 160h24', 3)}`,
  curtains: () => `${felt('M52 40H188V196H52Z', '#26324d')}<circle cx="92" cy="76" r="15" fill="#ffe9a8"/>${[[140, 70], [166, 104], [120, 112], [70, 124], [150, 146], [96, 158]].map(([x, y]) => `<circle cx="${x}" cy="${y}" r="2.400" fill="#fff"/>`).join('')}${pen('M52 40H188V196H52ZM120 40V196M52 118H188', 3)}${felt('M24 30H98C98 70 92 100 62 124 48 134 40 142 40 152 42 172 46 196 46 214H24Z', '#8b5a7c')}${felt('M216 30H142C142 70 148 100 178 124 192 134 200 142 200 152 198 172 194 196 194 214H216Z', '#8b5a7c')}
    ${pen('M24 30H98C98 70 92 100 62 124 48 134 40 142 40 152 42 172 46 196 46 214H24ZM216 30H142C142 70 148 100 178 124 192 134 200 142 200 152 198 172 194 196 194 214H216Z')}${pen('M42 32C42 70 40 100 32 130M62 32C62 70 56 96 40 122M82 32C80 66 74 90 54 114M198 32C198 70 200 100 208 130M178 32C178 70 184 96 200 122M158 32C160 66 166 90 186 114M30 152q10 6 16 2M210 152q-10 6-16 2', 2)}${pen('M12 24H228', 7)}<circle cx="12" cy="24" r="8" fill="${INK}"/><circle cx="228" cy="24" r="8" fill="${INK}"/>`,
  kettle: () => `${felt('M66 104C62 150 54 176 54 196 54 206 66 210 116 210S178 206 178 196C178 176 170 150 166 104Z', '#e0654a')}${pen('M66 104C62 150 54 176 54 196 54 206 66 210 116 210S178 206 178 196C178 176 170 150 166 104ZM70 104C74 84 92 74 116 74S158 84 162 104Z')}${felt('M70 104C74 84 92 74 116 74S158 84 162 104Z', '#f2a08a')}<circle cx="116" cy="68" r="8" fill="${INK}"/>${pen('M168 116C196 112 214 128 212 156 210 180 196 192 178 190', 9)}${pen('M66 124C48 122 40 108 30 96L20 100C26 128 40 146 62 148', 3.4)}${pen('M22 78c-9-10 8-16 0-30M42 72c-7-9 7-15 0-28', 3)}${pen('M92 124C90 150 86 176 86 192M78 214H156', 3)}<rect x="104" y="138" width="38" height="24" rx="4" fill="#fff" stroke="${INK}" stroke-width="3"/><text x="123" y="156" text-anchor="middle" style="font:700 17px var(--f-type)" fill="${INK}">100\u00b0</text>`,
  tree: () => `${felt('M40 200H200V214H40Z', '#d8b98c')}${felt('M96 60H114V200H96ZM150 120H166V200H150Z', '#e4d2ac')}${felt('M66 46H146V60H66Z', '#d8b98c')}${felt('M126 108H202V121H126Z', '#d8b98c')}${felt('M44 150C44 134 52 130 72 130S98 134 98 150V174H44Z', '#d8b98c')}${pen('M40 200H200V214H40ZM66 46H146V60H66ZM126 108H202V121H126ZM96 60V200M114 60V200M150 121V200M166 121V200')}${pen('M96 74l18 6M96 86l18 6M96 98l18 6M96 110l18 6M96 122l18 6M114 142l-14-5M114 156l-16-5M114 170l-18-6M114 184l-18-6M150 134l16 5M150 148l16 5M150 162l16 5M150 176l16 5M150 190l14 5', 2.2)}${pen('M44 174V150C44 134 52 130 72 130S98 134 98 150V174Z')}<circle cx="70" cy="154" r="13" fill="${INK}"/>${pen('M186 121V142', 2)}<circle cx="186" cy="149" r="7" fill="#c5402a" stroke="${INK}" stroke-width="2.600"/>
    ${felt('M82 44C78 24 90 14 104 14L108 4 116 13C132 14 138 30 134 44Z', '#e6a860')}${pen('M82 44C78 24 90 14 104 14L106 3 114 12 124 4 125 15C134 22 138 32 134 44Z')}${pen('M104 26q3-3 6 0M118 26q3-3 6 0M112 32l2 2 2-2M136 42c14 2 16 18 8 26', 2.4)}`,
  lamp: () => `${felt('M52 98 78 26H152L180 98Z', '#ffc65c')}<path d="M52 100H180L212 206H20Z" fill="#ffe9b0" opacity=".55"/>${pen('M52 98 78 26H152L180 98Z')}${pen('M90 30 74 94M140 30l18 64M116 28V96', 2)}${felt('M108 98H124V186H108Z', '#8e7aa8')}${pen('M108 98H124V186H108Z')}${felt('M74 196C74 188 90 186 116 186S158 188 158 196V208H74Z', '#8e7aa8')}${pen('M74 196C74 188 90 186 116 186S158 188 158 196V208H74Z')}${pen('M150 98V126', 2)}<circle cx="150" cy="130" r="4" fill="${INK}"/>${pen('M158 202C184 200 190 212 214 206', 3)}${pen('M34 48 20 40M30 76H12M198 48l14-8M202 76h18M116 12V2', 3)}`,
};
/** Something out of the catalogue. */
export const goods = (k, name = '') => (GOODS[k] ? drawing(240, 230, GOODS[k](), 'goods', name) : thing(k, name));
