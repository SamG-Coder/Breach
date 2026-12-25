// Heads, drawn with a pen. The numbers are those the engine models them with (looks/faces.rs, head.rs) and the curves
// those it paints them with (face.wgsl), so that whoever stands on a tile is whoever will stand in the room.
//
// Millimetres from the middle of the head: x to the right of whoever it belongs to, y up, z forward.
import { clamp, ease } from '../../parts.js';

export const mix = (a, b, t) => a + (b - a) * t;
const sat = (x) => clamp(x);
const rad = (d) => (d * Math.PI) / 180;

// ------------------------------------------------------------ Colours

export const rgb = (h) => (typeof h === 'number' ? [h >> 16, (h >> 8) & 255, h & 255] : [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)));
/** Two colours, mixed the way the eye does it. */
export const blend = (a, b, t) => {
  const [p, q] = [rgb(a), rgb(b)];
  return `#${p.map((v, i) => Math.round(mix(v, q[i], sat(t))).toString(16).padStart(2, '0')).join('')}`;
};
const veil = (c, a) => `rgb(${rgb(c).join(' ')} / ${a})`;

// ------------------------------------------------------------ What there is to choose from, by name

/** Half width, half height, tilt, roundness, size of the iris; how far the lids hang, how far the lower ones are up, the fold. */
const EYES = {
  Level: [21.5, 13, 0.08, 0.26, 1.1, 0, 0, 1], Almond: [22, 12.8, 0.2, 0.12, 1.1, 0, 0, 1], Round: [20.8, 16.8, 0, 0.85, 0.98, 0, 0, 1], Bright: [22.2, 18.2, 0.06, 0.52, 0.97, 0, 0, 1],
  Narrow: [22.6, 9.4, 0.12, 0.08, 1.24, 0, 0, 1], Upswept: [22, 14.2, 0.36, 0.2, 1.04, 0, 0, 1], Drooping: [21.4, 14.8, -0.24, 0.62, 1.04, 0, 0, 1], Sleepy: [22, 14.2, -0.05, 0.4, 1.04, 0.36, 0, 1],
  Keen: [22.4, 11.2, 0.3, 0, 1.14, 0, 0, 1], Hooded: [20.6, 12.4, -0.04, 0.34, 1.1, 0.22, 0, 1.6], Small: [16.6, 9.8, 0.02, 0.6, 1.14, 0, 0, 0.8], Smooth: [21.4, 11.2, 0.17, 0.38, 1.16, 0, 0.1, 0],
  Laughing: [21, 13.6, 0.1, 0.7, 1.06, 0.06, 0.55, 1], Shut: [21, 12, 0.06, 0.5, 1, 0.94, 0, 0.7],
};
/** Height over the eye, half length, thickness, slope, arch, and what is odd about it. */
const BROWS = {
  Even: [5.6, 21, 3.6, 0.07, 0.08, 0], Soft: [7, 19, 2.5, 0.03, 0.16, 0], Arched: [7.4, 19.5, 2.4, 0.09, 0.27, 0], Fierce: [4, 22, 5, 0.23, 0.05, 0], Worried: [7.4, 18.5, 3, -0.17, 0.12, 0],
  Heavy: [5.2, 21, 7.4, 0.03, 0.12, 0], Pencilled: [8.4, 18.5, 1.5, 0.05, 0.22, 0], Short: [8.6, 9.5, 5.4, 0.04, 0.1, 0], Cut: [5.8, 21, 4, 0.12, 0.08, 1], Doubtful: [6.4, 20, 3.4, 0.05, 0.12, 2],
};
/** Thickness in eye heights, how far they run out past the corner, points. */
const LASHES = { Plain: [0.24, 0.1, 1], Firm: [0.4, 0.22, 1], Winged: [0.38, 0.52, 1], Full: [0.33, 0.22, 2], Long: [0.4, 0.4, 2], Doll: [0.42, 0.24, 3] };
/** Half width, curve, how much of its colour shows, how full it is, one corner up, a tooth. */
const MOUTHS = {
  Level: [15, 0.02, 0.16, 1, 0, 0], Friendly: [15.5, 0.17, 0.2, 1, 0, 0], Small: [10.8, 0.05, 0.34, 1, 0, 0], Wide: [19.5, 0.08, 0.14, 1, 0, 0],
  Full: [14, 0.04, 0.85, 1.55, 0, 0], Crooked: [15.5, 0.06, 0.18, 1, 0.6, 0], Toothy: [15, 0.14, 0.18, 1, 0, 1], Sullen: [13, -0.15, 0.34, 1.15, 0, 0],
};
/** Size, how much higher the tip ends, a hump or a hollow, width. */
const NOSES = { Small: [0.6, 2.5, -0.15, 0.92], Straight: [0.98, 0, 0.1, 1], Snub: [0.82, 4, -0.95, 1.08], Hooked: [1.26, -2.5, 1.15, 1.02], Broad: [1.02, 0.5, -0.1, 1.65], Long: [1.3, -4.5, 0.25, 0.92], Sharp: [1.22, -1, 0.45, 0.74], Broken: [1.12, -0.5, 0.85, 1.38] };
/** Whole faces, by what they are made of. Slides count from 0 to 8, blush and lines to 4. */
const whole = (eyes, trim, brows, weight, lashes, mouth, nose, big, jaw, long, cheeks, age = 0, lines = 0, blush = 0, iris = '') => ({ eyes, trim, brows, weight, lashes, mouth, nose, big, jaw, long, cheeks, age, lines, blush, iris });
const WHOLE = {
  Open: whole('Level', [5, 4, 5], 'Soft', 4, 'Full', 'Friendly', 'Small', 4, 2, 3, 5, 0, 4, 1, 'Hazel'),
  Easy: whole('Level', [4, 4, 4], 'Even', 5, 'Firm', 'Friendly', 'Straight', 4, 4, 5, 4, 0, 0, 0, 'Steel'),
  Boyish: whole('Round', [3, 4, 4], 'Even', 5, 'Plain', 'Toothy', 'Snub', 4, 3, 3, 6, 0, 1, 1, 'Chestnut'),
  Composed: whole('Almond', [4, 4, 5], 'Arched', 3, 'Full', 'Small', 'Straight', 2, 1, 4, 4, 1, 4, 0, 'Coal'),
  Mild: whole('Small', [5, 4, 5], 'Soft', 5, 'Plain', 'Level', 'Broad', 3, 4, 4, 7, 2, 1, 0, 'Walnut'),
  Frank: whole('Level', [4, 5, 6], 'Even', 4, 'Full', 'Full', 'Broad', 4, 3, 4, 5, 3, 3, 0, 'Walnut'),
  Dry: whole('Hooded', [4, 4, 4], 'Doubtful', 4, 'Firm', 'Crooked', 'Sharp', 3, 2, 6, 2, 4, 2, 0, 'Rain'),
  Solid: whole('Narrow', [5, 3, 5], 'Heavy', 3, 'Plain', 'Level', 'Broken', 4, 7, 5, 5, 4, 0, 0, 'Steel'),
  Merry: whole('Laughing', [4, 4, 4], 'Soft', 4, 'Firm', 'Friendly', 'Snub', 5, 4, 3, 8, 5, 3, 2, 'Sky'),
  Hawkish: whole('Keen', [3, 3, 5], 'Even', 5, 'Plain', 'Level', 'Hooked', 5, 4, 7, 1, 5, 0, 0, 'Hazel'),
  Fine: whole('Drooping', [3, 5, 4], 'Pencilled', 4, 'Plain', 'Small', 'Long', 2, 1, 5, 2, 7, 4, 0, 'Rain'),
  Craggy: whole('Hooded', [3, 3, 4], 'Heavy', 5, 'Plain', 'Wide', 'Long', 6, 6, 6, 1, 8, 0, 0, 'Sky'),
  Steadfast: whole('Almond', [5, 4, 4], 'Even', 5, 'Firm', 'Level', 'Straight', 4, 4, 5, 4, 0, 0, 0, 'Sky'),
  Dauntless: whole('Bright', [4, 4, 4], 'Soft', 5, 'Full', 'Friendly', 'Small', 4, 2, 3, 5, 0, 4, 2, 'Amber'),
  Sly: whole('Keen', [5, 6, 4], 'Arched', 5, 'Winged', 'Crooked', 'Sharp', 3, 2, 6, 3, 0, 1, 0, 'Leaf'),
  Dreaming: whole('Sleepy', [5, 4, 5], 'Soft', 3, 'Long', 'Small', 'Small', 4, 1, 3, 5, 0, 4, 1, 'Lilac'),
  Wild: whole('Upswept', [4, 5, 3], 'Fierce', 5, 'Firm', 'Toothy', 'Snub', 4, 4, 4, 4, 0, 1, 0, 'Gold'),
  Solemn: whole('Almond', [3, 4, 4], 'Pencilled', 6, 'Long', 'Sullen', 'Straight', 3, 1, 5, 3, 0, 4, 0, 'Violet'),
  Gentle: whole('Drooping', [5, 4, 5], 'Worried', 4, 'Plain', 'Friendly', 'Broad', 3, 5, 4, 6, 0, 1, 0, 'Moss'),
  Regal: whole('Almond', [5, 5, 5], 'Arched', 4, 'Long', 'Full', 'Hooked', 3, 3, 6, 3, 2, 3, 0, 'Dawn'),
  Battered: whole('Narrow', [5, 4, 4], 'Cut', 6, 'Plain', 'Wide', 'Broken', 5, 8, 6, 2, 5, 0, 0, 'Steel'),
  Serene: whole('Shut', [4, 4, 4], 'Soft', 4, 'Winged', 'Friendly', 'Straight', 3, 3, 5, 4, 0, 2, 0, 'Ember'),
  Ancient: whole('Drooping', [4, 4, 4], 'Heavy', 5, 'Plain', 'Friendly', 'Hooked', 6, 4, 7, 1, 8, 1, 0, 'Rain'),
  Uncanny: whole('Round', [7, 5, 3], 'Short', 4, 'Doll', 'Small', 'Small', 2, 0, 4, 3, 0, 4, 0, 'Fracture'),
};
/** Shade, line, blush, lips, light, and how much of that; by the name of the skin. Whatever is not in here is worked out. */
const INKS = {
  Chalk: ['#cb9189', '#84474c', '#f8b1ab', '#d88a8a', '#ffffff', 0], Linen: ['#cc9672', '#864d3a', '#fab495', '#d98a76', '#ffffff', 0], Shell: ['#c88877', '#844648', '#f3a193', '#cf7870', '#ffffff', 0],
  Sand: ['#c58a5d', '#7f4630', '#f1a37a', '#cc7b60', '#ffffff', 0], Fawn: ['#b2725a', '#6d3636', '#df8674', '#b7625a', '#fbe0cb', 0.12], Wheat: ['#b4773f', '#6d3d1e', '#e18d5b', '#ba6a4a', '#fde4be', 0.12],
  Clay: ['#90543f', '#502528', '#c96a5a', '#9b4b48', '#ebc0a6', 0.28], Ochre: ['#925829', '#502813', '#cc713f', '#9f5339', '#efc692', 0.28], Russet: ['#5f352a', '#2e1417', '#a64c40', '#7c3837', '#c99b84', 0.46],
  Bronze: ['#613a1b', '#2f1509', '#a8522a', '#833f29', '#d0a270', 0.46], Umber: ['#3d2213', '#190b07', '#8a3b29', '#632f25', '#b08360', 0.58], Ebony: ['#301c1b', '#12070b', '#7b3338', '#582a2e', '#9b766c', 0.58],
  Delft: ['#8295bf', '#39477a', '#b7afe9', '#8688c6', '#ffffff', 0.26], Moss: ['#687d4e', '#2b3820', '#bfa06c', '#7a784a', '#dfeab8', 0.26], Ash: ['#6d6b7a', '#312f3c', '#b98f9b', '#7d6975', '#dcdce6', 0.3],
  Ember: ['#7a2a22', '#340c10', '#e4702f', '#8a2a26', '#ffb272', 0.46], Heather: ['#775fa4', '#35265a', '#d287c6', '#8c589f', '#e9d8ff', 0.3], Ink: ['#1d2747', '#090c1d', '#5e4c90', '#2b3464', '#8fb4ea', 0.6],
};
const ink = ([name, lit, shade]) => {
  const [s, line, blush, lips, gleam, shine] = INKS[name] ?? [shade, blend(shade, '#200a10', 0.55), blend(lit, '#e0503c', 0.35), blend(shade, '#c04048', 0.4), '#ffffff', 0.2];
  return { lit, shade: s, line, blush, lips, gleam, shine };
};

/**
 * Everything about a face that can be drawn, out of a look (see sitter.js): the same steps, and the same numbers, as
 * `face()` in the engine.
 */
export function faceOf(l) {
  // By day only whole faces are on offer, by night a whole one is where one begins.
  const w = l.eyes ? null : (WHOLE[l.face] ?? WHOLE.Easy);
  const s = (v) => v / 4 - 1;
  const trim = w ? w.trim.map(s) : [l['eyes.size'] ?? 0, l['eyes.tilt'] ?? 0, l['eyes.soft'] ?? 0];
  const [e, b, a, m, n] = [EYES[w?.eyes ?? l.eyes] ?? EYES.Level, BROWS[w?.brows ?? l.brows] ?? BROWS.Even, LASHES[w?.lashes ?? l.lashes] ?? LASHES.Firm, MOUTHS[w?.mouth ?? l.mouth] ?? MOUTHS.Level, NOSES[w?.nose ?? l.nose] ?? NOSES.Straight];
  const slide = (k, v) => (w ? s(v) : (l[k] ?? 0));
  const part = (k, v, of) => (w ? v / of : ((l[k] ?? -1) + 1) / 2);
  const [grace, age, blush] = [part('lines', w?.lines, 4), part('age', w?.age, 8), part('blush', w?.blush, 4)];
  const [jaw, cheeks, big] = [slide('jaw', w?.jaw), slide('cheeks', w?.cheeks), slide('nose.size', w?.big)];
  const chin = mix(0.8, 1.05, (slide('long', w?.long) + 1) / 2);
  const down = (k) => -12 - 97.5 * chin * k;
  const size = 1 + 0.16 * trim[0];
  const hh = e[1] * size * mix(0.97, 1.06, grace) * (1 - 0.1 * age);
  const hw = e[0] * mix(1, size, 0.55);
  const weight = Math.max(0.3, 1 + 0.55 * slide('brows.weight', w?.weight)) * mix(1, 0.86, grace);
  const skin = ink(l.skin);
  const hair = l['hair.tint'];
  const deep = parseInt(l.skin[1].slice(1, 3), 16) < 0xa8;
  const line = blend(blend(hair[2], '#120a0c', 0.45), '#120c0c', deep ? 0.5 : 0);
  return {
    skin, grace, age, blush, chin, cheeks,
    jaw: mix(0.83, 1.12, (jaw + 1) / 2), square: Math.max(0, jaw) * 0.8 + Math.min(0, jaw) * 0.5, cheek: cheeks - 0.35 * ease(0.5, 1, age),
    line: age > 0.75 ? blend(line, '#8c8a90', 0.35) : line,
    nose: Math.max(0.3, n[0] * (1 + 0.34 * big)) * mix(1, 0.8, grace) * (1 + 0.12 * age), broad: n[3] * (1 + 0.1 * big), bridge: n[2], tip: down(mix(0.427, 0.402, grace)) + n[1] - 1.5 * age,
    eye: { x: 35 + 0.5 * grace + 0.3 * (hw - 21.5), y: -11.3 - 9 * Math.max(0, 0.98 - chin), hw, hh, tilt: e[2] + 0.16 * trim[1] - 0.05 * age, soft: sat(e[3] + 0.4 * trim[2]), iris: e[4] * (1 - 0.05 * age), droop: Math.min(0.96, e[5] + 0.2 * ease(0.45, 1, age) * (1 - e[5])), squint: e[6], fold: e[7] },
    lash: a, brow: { up: hh + b[0] - 1.6 * age, long: b[1], thick: b[2] * weight, slope: b[3] - 0.05 * age, arch: b[4], odd: b[5] },
    mouth: { y: down(mix(0.657, 0.624, grace)), w: m[0] * mix(1, 0.92, grace), curve: m[1], lips: m[2] * mix(1, 0.5, age) + 0.14 * grace, full: m[3] * mix(1, 0.8, age), smirk: m[4], fang: m[5] },
    iris: l.iris ?? IRIS[w.iris] ?? IRIS.Steel, odd: l['iris.other']?.[0] === 'Both alike' ? null : l['iris.other'], pupil: l.pupil ?? 'Round', glow: ((l['eyes.glow'] ?? -1) + 1) / 2,
    marks: [l.mark, l['mark.more']].filter((x) => x && x !== 'None'), paint: l['mark.tint']?.[1] ?? '#e9c39c',
  };
}
/** The parts a whole face is made of, by the names of their rows; slides as they are counted there. */
export function partsOf(name) {
  const w = WHOLE[name] ?? WHOLE.Easy;
  return { eyes: w.eyes, 'eyes.size': w.trim[0], 'eyes.tilt': w.trim[1], 'eyes.soft': w.trim[2], brows: w.brows, 'brows.weight': w.weight, lashes: w.lashes, mouth: w.mouth, nose: w.nose, 'nose.size': w.big, jaw: w.jaw, long: w.long, cheeks: w.cheeks, age: w.age, lines: w.lines, blush: w.blush, iris: w.iris };
}
/** Eyes that whole faces bring along by day. */
const IRIS = { Coal: ['Coal', '#1a1210', '#6e4a36'], Walnut: ['Walnut', '#36200f', '#9a6234'], Chestnut: ['Chestnut', '#5e2e10', '#cf8338'], Hazel: ['Hazel', '#4a3a14', '#a9a24a'], Sky: ['Sky', '#124a8c', '#5cc0f8'], Steel: ['Steel', '#2c3a4c', '#92b0c8'], Rain: ['Rain', '#3c4452', '#b4bcc8'] };

// ------------------------------------------------------------ The shape of a head

/** From crown to throat, a ring a row: height and depth of its front, height, half width and depth of its side, height and depth of its back. */
const RINGS = [
  [106, -16, 106, 0, -16, 106, -16], [102.5, 10, 102.5, 21, -16, 102.5, -42], [91.5, 35, 91.5, 41, -16, 91.5, -67], [73, 56, 73, 57.5, -16, 73, -87], [50, 69.5, 49.5, 69, -16, 49.5, -101], [27, 76.5, 25, 74, -16, 25, -107],
  [8, 78, 7, 74, -14, 4, -105.5], [-12, 75, -9, 72.5, -12, -12, -100], [-30, 76.5, -24, 71.6, -10, -26, -92], [-46, 78, -38, 69.4, -8, -38, -84], [-62, 78, -51, 65.8, -6, -47, -77], [-78, 76.5, -63.5, 60.6, -4, -51, -72],
  [-93, 74.5, -74, 53.4, -3, -53, -68], [-104, 70, -81.5, 45.4, -4, -54.5, -64], [-109.5, 60, -85.5, 38.4, -7, -55.5, -61], [-107, 44, -86.5, 34, -10, -56, -58], [-100, 20, -85.5, 32, -14, -56.5, -54], [-92, -4, -83, 24, -20, -57, -50],
];
const ring = (t) => {
  const i = Math.min(RINGS.length - 2, Math.floor(t));
  const x = t - i;
  const at = (k) => (k < 0 ? RINGS[-k].map((_, j, r) => [r[5], r[6], r[2], -r[3], r[4], r[0], r[1]][j]) : RINGS[Math.min(k, RINGS.length - 1)]);
  const [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
  return b.map((q, k) => q + 0.5 * x * (c[k] - a[k] + x * (2 * a[k] - 5 * q + 4 * c[k] - d[k] + x * (3 * (q - c[k]) + d[k] - a[k]))));
};
/** Young faces are short below the eyes. */
const lower = (f, y) => (y < -12 ? -12 + (y + 12) * f.chin : y);

function surface(f, t, a) {
  const [yf, front, ys0, w0, zs, yb, back] = ring(t);
  const corner = ease(9, 11, t) * ease(14.6, 12.4, t);
  const round = ease(7.4, 9.4, t) * ease(12.8, 10.4, t);
  const w = w0 * mix(1, f.jaw, ease(-18, -60, ys0)) * (1 + 0.08 * f.square * corner + 0.05 * f.cheek * round);
  const [y1, ys] = [lower(f, yf), lower(f, ys0)];
  const n = mix(mix(2, 2.95, ease(4.4, 6.5, t)), 1.68 + 2.08 * Math.max(0, f.jaw - 1) + 0.34 * f.square, ease(8, 13, t));
  const [sn, cs] = [Math.sin(a), Math.cos(a)];
  const e = 2 / (cs > 0 ? n : 2);
  const [sx, cz] = [Math.abs(sn) ** e * Math.sign(sn), Math.abs(cs) ** e];
  if (cs <= 0) return [w * sx, mix(ys, yb, cz ** (1 + 0.9 * ease(8, 13, t))), mix(zs, back, cz)];
  const [x, y] = [w * sx, mix(ys, y1, cz ** 1.15)];
  return [x, y, mix(zs, front, cz) + (t > 5 ? relief(f, x, y) : 0)];
}
/** Hollow eyes, full cheeks, a nose, two lips and a chin: how far out of the egg they stand. */
function relief(f, x, y) {
  const near = (u, v, ru, rv) => Math.exp(-(((Math.abs(x) - u) / ru) ** 2) - ((y - v) / rv) ** 2);
  const dent = 6.2 * near(44, -8, 23, 12) - 1.6 * near(36, 15, 26, 8) - (3 + 4 * f.cheek) * near(48, -34, 20, 15);
  const m = f.mouth.y;
  const lips = 2.4 * near(0, m + 3.6, 13, 3.6) + 2 * near(0, m - 4.4, 11, 3.6) - 1.6 * near(0, m - 12.5, 14, 4.8) + 2.6 * near(0, m - 23.5, 15, 8);
  return ridge(f, x, y) + lips - dent;
}
function ridge(f, x, y) {
  const up = sat((y - 4) / (f.tip - 4));
  const hump = f.bridge * (0.27 * Math.exp(-(((up - 0.44) / 0.2) ** 2)) - 0.1 * Math.exp(-(((up - 0.98) / 0.16) ** 2)));
  const rise = y > f.tip ? Math.max(0, up ** 1.45 + hump) : ease(f.tip - 8.5, f.tip, y) * (1 + hump);
  const wide = mix(4.5, 8, up) * mix(1, f.broad, up);
  return 14.5 * f.nose * rise * Math.exp(-((x / wide) ** 2));
}
/** How far forward the face reaches at a place. */
export function depth(f, x, y) {
  const y0 = y < -12 ? -12 + (y + 12) / f.chin : y;
  let i = 1;
  while (i < 13 && RINGS[i + 1][0] > y0) i++;
  const k = sat((y0 - RINGS[i][0]) / (RINGS[i + 1][0] - RINGS[i][0]));
  const [fr, w, zs] = [1, 3, 4].map((j) => mix(RINGS[i][j], RINGS[i + 1][j], k));
  const q = Math.max(0, 1 - (Math.abs(x) / (w * mix(1, f.jaw, ease(-18, -60, y0)) + 6)) ** 2.9) ** (1 / 2.9);
  return mix(zs, fr, q);
}

const COLS = 44;
const kept = new Map();
/** The skin of a head as a net of points. A page of haircuts is the same head two dozen times, so the last few are kept. */
function net(f) {
  const key = [f.jaw, f.square, f.cheek, f.chin, f.nose, f.broad, f.bridge, f.tip, f.mouth.y].map((v) => v.toFixed(3)).join();
  let n = kept.get(key);
  if (n) return n;
  n = [];
  for (let t = 0; t <= 17; t += 0.5) n.push(Array.from({ length: COLS + 1 }, (_, i) => surface(f, t, (i / COLS) * Math.PI * 2 - Math.PI)));
  if (kept.size > 24) kept.delete(kept.keys().next().value);
  kept.set(key, n);
  return n;
}

// ------------------------------------------------------------ Who looks at it, and from where

/** The eye of whoever looks: `turn` in radians. Gives back where a point of the head is seen, x to the right, y down, and how near it is. */
export function eyeing(turn = 0, nod = 0) {
  const [c, s] = [Math.cos(turn), Math.sin(turn)];
  const [cn, sn] = [Math.cos(nod), Math.sin(nod)];
  const to = (x, y, z) => {
    const w = z * c - x * s;
    return [-(x * c + z * s), -(y * cn - w * sn), w * cn + y * sn];
  };
  to.turn = turn;
  return to;
}
/** The outline of a net of points as it is seen: for every way out from the middle the last edge that crosses it. */
export function outline(rows, to, mid = [0, -4], n = 120) {
  const [mx, my] = to(mid[0], mid[1], 0);
  const seen = rows.map((r) => r.map((p) => to(...p)));
  const far = new Float32Array(n);
  const edge = (p, q) => {
    const [ax, ay, bx, by] = [p[0] - mx, p[1] - my, q[0] - mx, q[1] - my];
    let [a, b] = [Math.atan2(ay, ax), Math.atan2(by, bx)].map((v) => (v / (Math.PI * 2)) * n);
    if (Math.abs(a - b) > n / 2) a < b ? (a += n) : (b += n);
    if (a > b) [a, b] = [b, a];
    if (b - a > n / 3) return;
    const cross = ax * by - ay * bx;
    for (let i = Math.ceil(a); i <= b; i++) {
      const w = (i / n) * Math.PI * 2;
      const den = Math.cos(w) * (by - ay) - Math.sin(w) * (bx - ax);
      const r = Math.abs(den) < 1e-6 ? Math.hypot(ax, ay) : cross / den;
      const k = ((i % n) + n) % n;
      if (r > far[k]) far[k] = r;
    }
  };
  seen.forEach((r, j) =>
    r.forEach((p, i) => {
      if (i) edge(r[i - 1], p);
      if (j) edge(seen[j - 1][i], p);
    })
  );
  return Array.from(far, (r, i) => [mx + Math.cos((i / n) * Math.PI * 2) * r, my + Math.sin((i / n) * Math.PI * 2) * r]);
}

// ------------------------------------------------------------ The pen

export const poly = (pts, p = new Path2D()) => {
  pts.forEach((q, i) => (i ? p.lineTo(q[0], q[1]) : p.moveTo(q[0], q[1])));
  p.closePath();
  return p;
};
/** Round, through the middle of every edge. */
export const round = (pts, p = new Path2D()) => {
  const n = pts.length;
  const mid = (a, b) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
  p.moveTo(...mid(pts[n - 1], pts[0]));
  pts.forEach((q, i) => p.quadraticCurveTo(q[0], q[1], ...mid(q, pts[(i + 1) % n])));
  p.closePath();
  return p;
};
const steps = (a, b, n) => Array.from({ length: n + 1 }, (_, i) => mix(a, b, i / n));
/** A line that is `thick(t)` strong on its way: this is what tells a pen from a wire. */
export function stroke(at, thick, n = 14) {
  const p = steps(0, 1, n).map(at);
  const side = p.map((q, i) => {
    const [a, b] = [p[Math.max(0, i - 1)], p[Math.min(n, i + 1)]];
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
    const t = thick(i / n) / 2;
    return [(-(b[1] - a[1]) / l) * t, ((b[0] - a[0]) / l) * t];
  });
  return poly([...p.map((q, i) => [q[0] + side[i][0], q[1] + side[i][1]]), ...p.map((q, i) => [q[0] - side[i][0], q[1] - side[i][1]]).reverse()]);
}
const swell = (w) => (t) => w * Math.sqrt(Math.max(0, 4 * t * (1 - t)));

// ------------------------------------------------------------ Eyes

const bow = (x, a, b, h, at, p, q) => {
  const left = x < at;
  const t = sat(left ? (at - x) / (1 + at) : (x - at) / (1 - at));
  return mix(left ? a : b, h, Math.max(0, 1 - t ** p) ** q);
};
const upper = (x, hh, soft) => bow(x, -0.36 * hh, mix(0.12, -0.04, soft) * hh, hh, mix(0.18, 0.02, soft), mix(2.35, 2.55, soft), mix(0.82, 0.62, soft));

/** `side`: 1 is the right eye of whoever it belongs to. `mood` is what the face is doing: see `face`. */
function eye(g, f, on, side, mood) {
  const e = f.eye;
  const { hw, hh, soft } = e;
  const lids = mix(e.droop, 1, sat(mood.lids ?? 0));
  const brow = mood.brow ?? 0;
  const inner = -0.36 * hh;
  const outer = mix(0.12, -0.04, soft) * hh;
  const shut = (x) => mix(inner, outer, (x + 1) / 2) + hh * mix(-0.5, 0.55, ease(0.45, 0.9, mood.smile ?? 0)) * (1 - x * x) - hh * 0.1;
  const top = (x) => mix(upper(x, hh, soft) - hh * Math.max(0, -brow) * 0.34 * ease(0.75, -0.75, x) * (1 - x * x), shut(x), lids);
  const low = (x) => mix(bow(x, inner, outer, -hh * mix(0.7, 0.9, soft), 0.2, 2.2, 0.74) + hh * 0.62 * e.squint * (1 - x * x), shut(x), lids);
  /** From the corner by the nose, -1, to the other one, and over the middle of the eye. */
  const at = (x, y) => on(side * (e.x + x * hw), e.y + e.tilt * hh * x + y);
  const xs = steps(-1, 1, 22);
  const ball = poly([...xs.map((x) => at(x, top(x))), ...xs.toReversed().map((x) => at(x, low(x)))]);
  if (lids < 0.9) {
    g.save();
    g.clip(ball);
    g.fillStyle = '#eceaf0';
    g.fill(ball);
    // It lies in the shade of the lashes, and it is a ball.
    g.fillStyle = 'rgb(118 112 156 / .42)';
    g.fill(poly([...xs.map((x) => at(x, top(x) + 4)), ...xs.toReversed().map((x) => at(x, top(x) - hh * mix(0.42, 0.34, soft)))]));
    iris(g, f, at, side, mood);
    g.restore();
  }
  // The fold over it, and the outer half of the lower lid.
  const lash = f.lash[0] * hh;
  if (e.fold > 0.1) {
    g.fillStyle = blend(f.skin.shade, f.skin.line, 0.35);
    g.fill(stroke((t) => { const x = mix(-0.7, 1.06, t); return at(x, top(Math.min(1, x)) + lash * mix(0.45, 1.05, ease(-1, 0.6, x)) + hh * mix(0.2, 0.26, soft) * (1 - lids * 0.5) + hh * 0.05 * x); }, (t) => 0.75 * e.fold * Math.sin(Math.PI * Math.min(1, t * 1.05)) ** 0.6));
  }
  g.fillStyle = blend(f.line, f.skin.line, 0.5);
  g.fill(stroke((t) => { const x = mix(-0.25, 1, t); return at(x, low(x)); }, (t) => 0.85 * ease(0, 0.4, t)));
  lashes(g, f, at, top, lids);
}

function iris(g, f, at, side, mood) {
  const e = f.eye;
  const [, deep, clear] = side < 0 && f.odd ? f.odd : f.iris;
  const ry = e.hh * e.iris;
  const rx = ry * mix(0.86, 0.82, e.soft);
  const [gx, gy] = mood.gaze ?? [0, 0];
  // Across it, 1 is its rim.
  const x0 = -0.03 + side * gx * 0.4;
  const y0 = e.hh * mix(0.13, 0.08, e.soft) + gy * e.hh * 0.35;
  const spot = (u, v) => at(x0 + (u * rx) / e.hw, y0 + v * ry - e.tilt * e.hh * (x0 + (u * rx) / e.hw) * 0.7);
  const disc = (u, v, ru, rv, lean = 0) => poly(steps(0, Math.PI * 2, 26).slice(1).map((w) => { const [c, s] = [Math.cos(w) * ru, Math.sin(w) * rv]; return spot(u + c * Math.cos(lean) - s * Math.sin(lean), v + c * Math.sin(lean) + s * Math.cos(lean)); }));
  const whole = disc(0, 0, 1, 1);
  const [up, dn] = [spot(0, 1), spot(0, -1)];
  const paint = g.createLinearGradient(...up.slice(0, 2), ...dn.slice(0, 2));
  paint.addColorStop(0, blend(deep, '#05050a', 0.62));
  paint.addColorStop(0.36, blend(deep, '#05050a', 0.42));
  paint.addColorStop(0.4, deep);
  paint.addColorStop(0.78, blend(deep, clear, 0.72 + 0.28 * f.glow));
  paint.addColorStop(1, clear);
  g.fillStyle = paint;
  g.fill(whole);
  g.save();
  g.clip(whole);
  // A crescent of light at the bottom, in the colour next to its own.
  g.fillStyle = veil(blend(clear, '#ffffff', 0.32), 0.85);
  const belly = disc(0, 0, 0.86, 0.86);
  belly.addPath(disc(0, 0.4, 0.98, 0.94));
  g.fill(belly, 'evenodd');
  g.restore();
  g.save();
  g.clip(whole);
  g.lineWidth = ry * 0.24;
  g.strokeStyle = blend(deep, '#05050a', 0.72);
  g.stroke(whole);
  g.restore();
  if (f.glow > 0.05) {
    g.fillStyle = veil(blend(clear, '#ffffff', 0.35), f.glow * 0.8);
    g.fill(disc(0, -0.1, 0.72, 0.72));
  }
  g.fillStyle = f.pupil === 'Star' ? blend(clear, '#ffffff', 0.55) : blend(deep, '#030308', 0.85);
  if (f.pupil === 'Slit') g.fill(disc(0, 0.03, 0.13, 0.74));
  else if (f.pupil === 'Star') g.fill(poly(Array.from({ length: 8 }, (_, i) => { const w = (i / 8) * Math.PI * 2 + Math.PI / 2; const r = i % 2 ? 0.17 : 0.62; return spot(Math.cos(w) * r * 0.82, 0.03 + Math.sin(w) * r); })));
  else if (f.pupil !== 'None') g.fill(disc(0, 0.03, 0.35, 0.41));
  // Glints sit on the same side of both eyes, towards the light.
  g.fillStyle = '#fff';
  g.fill(disc(side * 0.34, 0.38, 0.25, 0.34, side * 0.25));
  g.fill(disc(side * -0.38, -0.42, 0.13, 0.15));
}

function lashes(g, f, at, top, lids) {
  const { hw, hh } = f.eye;
  const [thick, flick, points] = f.lash;
  const full = thick * hh;
  const xs = steps(-1.02, 1 + flick, 26);
  const base = (x) => top(clamp(x, -1, 1)) + Math.max(0, x - 1) * hw * mix(0.1, 0.26, f.grace) - hh * 0.03;
  const high = (x) => full * mix(1, 0.92, lids) * mix(0.3, 1, ease(-0.95, 0.6, x)) * sat(1 - Math.max(0, x - 1) / flick);
  const line = poly([...xs.map((x) => at(x, base(x) + high(x))), ...xs.toReversed().map((x) => at(x, base(x)))]);
  const p = new Path2D();
  const thorn = (x0, y0, x1, y1, w) => {
    const [a, b] = [at(x0, y0), at(x1, y1)];
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
    const [nx, ny] = [(-(b[1] - a[1]) / l) * w, ((b[0] - a[0]) / l) * w];
    p.addPath(poly([[a[0] + nx, a[1] + ny], b, [a[0] - nx, a[1] - ny]]));
  };
  // The point by the nose, and the corner where the stroke turns down round the outside.
  const inner = mix(-0.36, -0.46, lids) * hh;
  thorn(-0.9, inner + hh * mix(0.17, 0.05, lids), -1.13, inner - hh * 0.25, full * 0.16);
  thorn(1.0, top(1) + full * 0.3, 0.66, top(1) - hh * 0.42 * (1 - lids), full * 0.24);
  if (points > 1) {
    const r = hh * 0.62;
    const y = [mix(0.62, 0.2, lids), mix(0.36, 0.08, lids), mix(-0.04, -0.1, lids)].map((v) => v * hh);
    thorn(0.6, y[0] + full * 0.5, 0.88, y[0] + full * 0.6 + r * 0.72, full * 0.3);
    thorn(0.8, y[1] + full * 0.4, 1.22, y[1] + full * 0.5 + r * 0.5, full * 0.34);
    thorn(0.95, y[2] + full * 0.3, 1.42, y[2] + r * 0.36, full * 0.34);
    thorn(0.7, -hh * mix(0.6, 0.16, lids), 0.86, -hh * mix(0.6, 0.16, lids) - r * 0.36, full * 0.13);
    thorn(0.87, -hh * mix(0.38, 0.14, lids), 1.1, -hh * mix(0.38, 0.14, lids) - r * 0.3, full * 0.13);
  }
  if (points > 2) for (let i = 0; i < 4; i++) { const x = -0.18 + 0.27 * i; const y = bow(x, -0.36 * hh, 0, -hh * 0.86, 0.2, 2.2, 0.74) * (1 - lids); thorn(x, y, x + 0.09 + 0.05 * i, y - hh * 0.62 * (0.3 + 0.07 * i), full * 0.15); }
  g.fillStyle = blend(f.line, '#0a0608', 0.45);
  g.fill(line);
  g.fill(p);
}

export function brows(g, f, on, mood = {}) {
  const b = f.brow;
  const m = mood.brow ?? 0;
  g.fillStyle = f.line;
  for (const side of [1, -1]) {
    const raised = side > 0 && b.odd === 2;
    const y = (x) => f.eye.y + b.up + b.long * (b.slope * x + (b.arch + (raised ? 0.1 : 0)) * (1 - x * x) - m * 0.32 * x) + m * 4.2 + (raised ? 3 : 0);
    const thick = (x) => b.thick * ease(1.04, mix(0.36, 0.1, f.grace), x) * ease(-1.04, -0.82, x);
    const bit = (from, to) => g.fill(stroke((t) => { const x = mix(from, to, t); return on(side * (f.eye.x + x * b.long), y(x)); }, (t) => thick(mix(from, to, t)), 16));
    // Something has gone through this one.
    if (side > 0 && b.odd === 1) bit(-1.04, 0.24), bit(0.42, 1.04);
    else bit(-1.04, 1.04);
  }
}

// ------------------------------------------------------------ Nose, mouth, marks

function nose(g, f, on, turn) {
  // The side that lies in the shade: away from the light, which comes from the upper left.
  const off = turn > 0.25 ? -1 : turn < -0.25 ? 1 : -1;
  const far = ease(0.14, 0.62, Math.abs(turn));
  const at = (x, y) => on(x, y, ridge(f, x, y));
  const k = f.skin;
  if (f.grace < 0.4) {
    const start = mix(f.tip + 17, f.eye.y - 10, far);
    g.fillStyle = veil(k.shade, 0.55);
    g.fill(poly([at(0, mix(f.tip + 14, f.eye.y - 13, far)), at(off * mix(8.6, 10.4, far) * f.broad, f.tip + 4.2), at(0, f.tip)]));
    g.fillStyle = blend(k.shade, k.line, 0.5);
    g.fill(stroke((t) => at(off * mix(0.4, 2.1, t * t), mix(start, f.tip, t)), (t) => 0.2 + 1.5 * ease(0, 1, t)));
    g.fill(stroke((t) => at(mix(off * 2.4, -off * 6 * f.broad, t), f.tip - 0.6 - 1.2 * t - 1.4 * Math.sin(t * Math.PI)), swell(1.5)));
  } else {
    g.fillStyle = blend(k.lit, k.shade, 0.72);
    g.fill(stroke((t) => at(mix(off * 1.6, off * 3.4, t), mix(f.tip + 6.4, f.tip - 0.4, t)), swell(2.5)));
    g.fill(stroke((t) => at(mix(-off * 3 * f.broad, off * 2 * f.broad, t), mix(f.tip - 1.4, f.tip - 2.2, t)), swell(1.1)));
  }
  if (f.broad > 1.12) {
    g.fillStyle = blend(k.shade, k.line, 0.3);
    for (const s of [1, -1]) g.fill(stroke((t) => at(s * (6.6 + 0.8 * Math.sin(t * Math.PI)) * f.broad, f.tip + mix(4.6, -0.6, t)), swell(1.3)));
  }
  if (k.shine) {
    // On dark skin it is light that draws a nose.
    g.fillStyle = veil(k.gleam, Math.min(0.8, k.shine * 1.2));
    g.fill(stroke((t) => at(-off * 1.4, mix(f.tip + 15, f.tip + 4.6, t)), swell(2.2)));
  }
}

function mouth(g, f, on, mood) {
  const k = f.mouth;
  const { open = 0, smile = 0 } = mood;
  const w = k.w * (1 - 0.18 * open);
  const bend = (k.curve + smile * 0.5) * w;
  const line = (x) => k.y - open + bend * (x * x - 0.45) + k.smirk * w * (0.16 * x + 0.24 * x * x * (x > 0));
  const arch = (x) => Math.sqrt(Math.max(0, 1 - x * x));
  const at = (x, y) => on(x * w, y);
  const xs = steps(-1, 1, 20);
  const up = (x) => line(x) + open * 2.6 * arch(x);
  const low = (x) => line(x) - open * 17 * arch(x);
  if (k.lips > 0.05) {
    const v = k.full * k.lips ** 0.3;
    g.fillStyle = veil(f.skin.lips, sat(k.lips * 0.95 + 0.05));
    g.fill(poly([...xs.map((x) => at(x * 0.86, low(x) - 0.2)), ...xs.toReversed().map((x) => at(x * 0.72, low(x * 0.9) - 4.6 * v * arch(x) ** 1.2))]));
    g.globalAlpha = 0.8;
    g.fill(poly([...xs.map((x) => at(x * 0.86, up(x) + 0.2)), ...xs.toReversed().map((x) => at(x * 0.8, up(x) + (2.1 + 0.7 * Math.abs(Math.sin(x * 3.1))) * v * arch(x)))]));
    g.globalAlpha = 1;
    if (k.lips > 0.4) {
      g.fillStyle = 'rgb(255 255 255 / .4)';
      g.fill(stroke((t) => at(mix(-0.3, 0.14, t), low(0) - 2.4 * v), swell(1.1)));
    }
  }
  if (open > 0.04) {
    const hole = poly([...xs.map((x) => at(x, up(x))), ...xs.toReversed().map((x) => at(x, low(x)))]);
    g.save();
    g.clip(hole);
    g.fillStyle = '#5a1418';
    g.fill(hole);
    g.fillStyle = '#c9545a';
    g.fill(round(xs.map((x) => at(x * 0.7, low(0) + 6 * arch(x) * open)).concat([at(0.7, low(0) - 4), at(-0.7, low(0) - 4)])));
    g.fillStyle = '#fbf7f2';
    g.fill(poly([...xs.map((x) => at(x, up(x) + 2)), ...xs.toReversed().map((x) => at(x, up(x) - mix(3, 4.6, open)))]));
    g.restore();
  }
  g.fillStyle = blend(f.skin.shade, f.skin.line, 0.9);
  g.fill(stroke((t) => at(mix(-1.03, 1.03, t), up(mix(-1.03, 1.03, t))), (t) => { const x = Math.abs(mix(-1.03, 1.03, t)); return (0.65 + 1.35 * ease(0.2, 0.86, x)) * ease(1.04, 0.92, x); }, 22));
  if (open > 0.04) g.fill(stroke((t) => at(mix(-1, 1, t), low(mix(-1, 1, t))), () => 1.1, 18));
  g.fillStyle = blend(f.skin.lit, f.skin.shade, 0.8);
  g.fill(stroke((t) => at(mix(-0.34, 0.34, t), low(0) - 6 - 2.8 * Math.max(0, k.full - 1)), swell(1.4)));
  if (k.fang) {
    g.fillStyle = '#fff';
    const t = poly([at(0.42, up(0.42)), at(0.6, up(0.6)), at(0.5, up(0.5) - 4)]);
    g.fill(t);
    g.strokeStyle = f.skin.line;
    g.lineWidth = 0.7;
    g.stroke(t);
  }
}

/** What a skin has got over the years, or in front of a mirror this morning. */
function mark(g, name, f, on) {
  const { x: ex, y: ey, hw, hh } = f.eye;
  const under = ey - hh;
  const { tip } = f;
  const lip = f.mouth.y;
  const dot = (x, y, r, p) => { const [u, v] = on(x, y); p.moveTo(u + r, v); p.arc(u, v, r, 0, 7); };
  const line = (w, ...pts) => { g.lineWidth = w; g.lineCap = g.lineJoin = 'round'; g.stroke(poly2(pts.map((q) => on(...q)))); };
  const poly2 = (pts) => { const p = new Path2D(); pts.forEach((q, i) => (i ? p.lineTo(q[0], q[1]) : p.moveTo(q[0], q[1]))); return p; };
  const healed = (...pts) => { g.strokeStyle = blend(f.skin.lit, f.skin.shade, 0.9); line(3.2, ...pts); g.strokeStyle = blend(f.skin.lit, f.skin.blush, 0.55); line(1.5, ...pts); };
  const shape = (...pts) => g.fill(poly(pts.map((q) => on(...q))));
  const both = (go) => [1, -1].forEach(go);
  g.save();
  g.fillStyle = f.paint;
  g.globalAlpha = 0.94;
  const p = new Path2D();
  const kinds = {
    Freckles() {
      g.fillStyle = blend(f.skin.lit, f.skin.shade, 0.7);
      for (let i = 0; i < 46; i++) { const a = i * 2.39996; const r = Math.sqrt(i / 46); const s = i % 2 ? 1 : -1; dot(s * (ex - 6 + Math.cos(a) * r * 24), under - 11 + Math.sin(a) * r * 10, 0.75 + 0.45 * ((i * 7) % 5) / 5, p); }
      for (let i = 0; i < 9; i++) dot(((i * 5) % 9) * 2.6 - 10.4, tip + 10 + ((i * 7) % 5) * 2, 0.8, p);
      g.fill(p);
    },
    'Beauty spot'() { g.fillStyle = blend(f.skin.shade, f.skin.line, 0.65); dot(-ex - 3.5, under - 12, 1.7, p); g.fill(p); },
    'Scar over the eye'() { healed([ex + 6, ey + f.brow.up + 13], [ex - 2, ey], [ex - 5.5, under - 20]); },
    'Scar across the nose'() { healed([-26, tip + 19], [0, tip + 15.6], [24.5, tip + 13]); for (const i of [-1, 0, 1]) healed([i * 13.6 + 1, tip + 19.6 - i * 1.6], [i * 13.6 - 1, tip + 12.4 - i * 1.6]); },
    Stitches() { healed([-54, under - 7], [-27, lip + 11]); g.strokeStyle = f.skin.line; for (let i = 0; i < 5; i++) { const t = 0.14 + 0.18 * i; const [x, y] = [mix(-54, -27, t), mix(under - 7, lip + 11, t)]; line(0.9, [x + 2, y + 2.6], [x - 2, y - 2.4]); } },
    Plaster() { const c = [ex + 5.5, under - 17]; const at = (u, v) => [c[0] + u * 0.943 - v * 0.333, c[1] + u * 0.333 + v * 0.943]; const box = (w, h) => poly([at(-w, -h), at(w, -h), at(w, h), at(-w, h)].map((q) => on(...q))); g.globalAlpha = 1; g.lineJoin = 'round'; g.strokeStyle = blend(f.paint, '#1a0c08', 0.6); g.lineWidth = 5; g.stroke(box(11, 3)); g.strokeStyle = blend(f.paint, '#ffffff', 0.12); g.lineWidth = 3.6; g.stroke(box(11, 3)); g.fillStyle = blend(f.paint, '#ffffff', 0.12); g.fill(box(11.5, 3.5)); g.fillStyle = blend(f.paint, '#402010', 0.22); g.fill(box(4.2, 4.8)); },
    'Broad band'() { const xs = steps(-66, 66, 16); g.fill(poly([...xs.map((x) => on(x, under - 3.5 - 0.08 * Math.abs(x))), ...xs.toReversed().map((x, i) => on(x, under - 17 + (i % 2 ? 1.8 : -1)))])); },
    'Two stripes'() { both((s) => [0, 1].forEach((i) => shape([s * (ex + 23), under - 2 - 9 * i], [s * (ex - 15), under - 8.5 - 8.2 * i], [s * (ex + 22), under - 7 - 9 * i]))); },
    'Three dots'() { both((s) => [-1, 0, 1].forEach((i) => dot(s * (ex + 10 * i + 1), under - 7.8 + 1.6 * i * i, 2.2, p))); g.fill(p); },
    Diamond() { const y = ey + f.brow.up + 17; shape([0, y + 8.6], [4.6, y], [0, y - 8.6], [-4.6, y]); both((s) => dot(s * 10.8, y - 1, 1.5, p)); g.fill(p); },
    'Tear lines'() { both((s) => shape([s * (ex - 2.8), under + 2], [s * (ex + 2.8), under + 2], [s * (ex - 2.5), lip - 6])); },
    'Half a face'() { g.globalAlpha = 0.9; shape([0, 60], [-90, 60], [-90, -120], [0, -120], [1.4, -90], [-1.2, -70], [1, -50], [-1, -20], [1, 10]); },
    'Lines on the chin'() { for (const [x, a, b] of [[0, 8.5, 27], [7.8, 10.5, 23.5], [-7.8, 10.5, 23.5]]) shape([x - 1.2, lip - a], [x + 1.2, lip - a], [x + 1.2, lip - b], [x - 1.2, lip - b]); },
    'Coal round the eyes'() { g.globalAlpha = 0.88; both((s) => { g.fill(round(steps(0, Math.PI * 2, 20).slice(1).map((w) => on(s * (ex + Math.cos(w) * hw * 1.2), ey + f.eye.tilt * hh * Math.cos(w) + Math.sin(w) * hh * 1.5)))); shape([s * (ex + hw * 0.6), ey + hh * 1.2], [s * (ex + hw * 0.7), ey - hh], [s * (ex + hw * 1.85), ey + hh * (0.75 + 1.9 * f.eye.tilt)]); }); },
    Crack() { const way = [[-62, ey + 20], [-52, ey - 6], [-37, under - 14], [-42, lip + 6], [-30, lip - 11]]; g.globalAlpha = 1; g.strokeStyle = blend(f.skin.line, '#000000', 0.3); line(4, ...way); line(3, way[1], [-64, under - 6]); line(3, way[2], [-17, under - 17]); g.strokeStyle = blend(f.paint, '#ffffff', 0.45); line(1.9, ...way); line(1.2, way[1], [-64, under - 6]); line(1.2, way[2], [-17, under - 17]); },
    Stamp() { const [u, v] = on(-ex - 7.5, under - 18.5); g.translate(u, v); g.rotate(-0.3); g.strokeStyle = f.paint; g.lineWidth = 1.5; g.beginPath(); g.arc(0, 0, 11.2, 0, 7); g.stroke(); g.lineWidth = 0.7; g.beginPath(); g.arc(0, 0, 8.6, 0, 7); g.stroke(); g.fillRect(-13, -3, 26, 6); g.fillStyle = f.skin.lit; for (let i = -3; i <= 3; i++) g.fillRect(i * 3 - 0.9, -1.5, 1.8, 3); },
  };
  kinds[name]?.();
  g.restore();
}

/** Lines of the years. */
function years(g, f, on) {
  const { x: ex, y: ey, hw, hh, tilt } = f.eye;
  const old = ease(0.5, 0.75, f.age);
  const lined = ease(0.35, 0.95, f.age);
  if (f.age < 0.4) return;
  g.fillStyle = blend(f.skin.lit, blend(f.skin.shade, f.skin.line, 0.25), 0.55 + 0.35 * f.age);
  const needle = (a, b, w) => w > 0.1 && g.fill(stroke((t) => on(mix(a[0], b[0], t), mix(a[1], b[1], t)), swell(w)));
  for (const s of [1, -1]) {
    needle([s * 16.5, f.tip + 1], [s * 27, f.mouth.y + 3], 1.5 * old + 0.4);
    needle([s * (ex - 16), ey - hh - 4.5], [s * (ex + 6), ey - hh - 9], 1.3);
    needle([s * 50, ey - 24], [s * 42, f.mouth.y - 4], 1.2 * old);
    const c = [s * (ex + hw + 4), ey + tilt * hh * 0.8];
    needle([c[0], c[1] + 3], [c[0] + s * 7.2, c[1] + 7], 1.1 * lined);
    needle([c[0], c[1]], [c[0] + s * 8.8, c[1] + 1], 1.1 * lined);
    needle([c[0], c[1] - 3], [c[0] + s * 7, c[1] - 6], 1 * lined);
    needle([s * (f.mouth.w + 3.4), f.mouth.y - 3], [s * (f.mouth.w + 5.2), f.mouth.y - 12], 1.2 * lined);
  }
  if (lined > 0.4) for (const i of [0, 1]) needle([-26 + 4 * i, ey + f.brow.up + 12 + 7 * i], [26 - 5 * i, ey + f.brow.up + 12.8 + 7 * i], 1.1 * lined);
}

// ------------------------------------------------------------ All of it

/**
 * A face, with whatever it is doing: `lids` 0 open to 1 shut, `open` the mouth, `smile`, `brow` -1 to 1, `gaze` [x, y].
 * `shadow` is the hair over it, if there is any: it throws a shade.
 */
export function face(g, f, to, mood = {}, shadow = null, w = 1.7) {
  const line = outline(net(f), to);
  const shape = round(line);
  const k = f.skin;
  g.lineJoin = 'round';
  g.strokeStyle = INK;
  g.lineWidth = w * 2;
  g.stroke(shape);
  g.fillStyle = k.lit;
  g.fill(shape);
  const seen = Math.cos(to.turn);
  if (seen < -0.15) return shape;
  const on = (x, y, out = 0) => to(x, y, depth(f, x, y) + out);
  g.save();
  g.clip(shape);
  // The side away from the light, and what the hair throws.
  const side = Math.sin(to.turn) > 0.55 ? 1 : -1;
  g.fillStyle = blend(k.lit, k.shade, 0.52);
  if (Math.abs(Math.sin(to.turn)) < 0.8) g.fill(poly([on(side * 74, 26), on(side * 66, 4), on(side * 63, -14), on(side * 54, f.tip + 6), on(side * 52, f.tip - 12), on(side * 41, f.mouth.y - 4), on(side * 30, f.mouth.y - 20), on(side * 12, -112), on(side * 100, -120), on(side * 110, 26)]));
  if (shadow) {
    g.save();
    g.translate(side * -1.5, 7);
    g.fill(shadow);
    g.restore();
  }
  if (f.blush > 0.02) {
    for (const s of [1, -1]) {
      const [x, y] = on(s * (f.eye.x + 6), f.eye.y - f.eye.hh * 0.9 - 14);
      g.save();
      g.translate(x, y);
      g.scale(1, 0.52);
      const red = g.createRadialGradient(0, 0, 2, 0, 0, 19);
      red.addColorStop(0, veil(k.blush, 0.95 * Math.min(1, f.blush * 1.4)));
      red.addColorStop(1, veil(k.blush, 0));
      g.fillStyle = red;
      g.fillRect(-20, -20, 40, 40);
      g.restore();
    }
  }
  if (f.cheeks < -0.4) {
    g.fillStyle = veil(k.shade, 0.35 * -f.cheeks);
    for (const s of [1, -1]) g.fill(poly([on(s * 64, f.eye.y - 24), on(s * 40, f.mouth.y + 9), on(s * 56, f.mouth.y - 14)]));
  }
  years(g, f, on);
  f.marks.filter((m) => !/^Scar over/.test(m)).forEach((m) => mark(g, m, f, on));
  nose(g, f, on, to.turn);
  mouth(g, f, on, mood);
  for (const s of [1, -1]) eye(g, f, on, s, mood);
  brows(g, f, on, mood);
  f.marks.filter((m) => /^Scar over/.test(m)).forEach((m) => mark(g, m, f, on));
  g.restore();
  return shape;
}
export const INK = '#17161f';
export { rad };
