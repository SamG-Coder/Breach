// The weapons of the four disciplines, lying on their side with the point to the right: on a page of the book, across
// an anvil. They are made from the same numbers as the ones one carries (people/arms.rs), one unit is a millimetre,
// and wherever his hook has been there is a notch. It stays, through every reforging.
import { esc } from '../parts.js';

const INK = '#14151f';
/** The colours steel runs through in the fire, from the grip on. */
const TEMPER = ['#3f73b8', '#86508a', '#daa64a'];
const [IRON, GOOD, KEEN, DARK, BRASS, WICK] = ['#7f7c7a', '#a9b3c6', '#f0f3fa', '#343747', '#d9a441', '#ffb648'];

const f1 = (v) => +v.toFixed(1);
/** Lighter, or darker below nothing. */
function tint(hex, k) {
  const to = k > 0 ? 255 : 12;
  return `#${[1, 3, 5].map((i) => Math.round(parseInt(hex.slice(i, i + 2), 16) * (1 - Math.abs(k)) + to * Math.abs(k)).toString(16).padStart(2, '0')).join('')}`;
}
const way = (pts, end = 'Z') => `M${pts.map(([x, y]) => `${f1(x)} ${f1(y)}`).join('L')}${end}`;
const area = (d, fill, line = 0) => `<path d="${d}" fill="${fill}"${line ? ` stroke="${INK}" stroke-width="${line}"` : ''}/>`;
const box = (x, y, w, h, fill, line = 3, r = 2) => `<rect x="${f1(x)}" y="${f1(y)}" width="${f1(w)}" height="${f1(h)}" rx="${r}" fill="${fill}" stroke="${INK}" stroke-width="${line}"/>`;
const ball = (x, y, r, fill, line = 3) => `<circle cx="${f1(x)}" cy="${f1(y)}" r="${r}" fill="${fill}" stroke="${INK}" stroke-width="${line}"/><path d="M${f1(x - r * 0.62)} ${f1(y - r * 0.2)}a${f1(r * 0.66)} ${f1(r * 0.66)} 0 0 1 ${f1(r * 0.72)}-${f1(r * 0.5)}" fill="none" stroke="${tint(fill, 0.55)}" stroke-width="${f1(r * 0.24)}"/>`;
/** Something round and bent, like the arm of a guard: ink, colour, and the light along its upper side. */
const tube = (d, w, fill, line = 3) => `<g fill="none" stroke-linecap="round" stroke-linejoin="round"><path d="${d}" stroke="${INK}" stroke-width="${w + line * 2}"/><path d="${d}" stroke="${fill}" stroke-width="${w}"/><path d="${d}" stroke="${tint(fill, 0.5)}" stroke-width="${f1(w * 0.26)}" transform="translate(0 ${f1(-w * 0.2)})"/></g>`;

let used = 0;
/**
 * A blade: where it begins, how long it is, and its outline: how far along, where the ridge lies, and how far the
 * edges are below and above that. `inner` is the share that is flat; what is left is ground. `at` is where the notch is.
 */
function blade(x0, len, inner, shape, { flat, edge, at = 0, deep = 0, wide = 0.03, bands = [], inside = '' }) {
  if (at) {
    const row = (t) => {
      const i = Math.max(1, shape.findIndex((s) => s[0] >= t));
      const [p, q] = [shape[i - 1], shape[i]];
      const k = (t - p[0]) / Math.max(1e-6, q[0] - p[0]);
      return p.map((v, j) => (j ? v + (q[j] - v) * k : t));
    };
    const [lo, mid, hi] = [row(at - wide), row(at), row(at + wide * 0.62)];
    mid[3] -= deep;
    shape = [...shape.filter((s) => s[0] < at - wide - 1e-4), lo, mid, hi, ...shape.filter((s) => s[0] > at + wide * 0.62 + 1e-4)];
  }
  const up = (k) => shape.map(([t, ridge, , r]) => [x0 + len * t, -(ridge + r * k)]);
  const down = (k) => shape.map(([t, ridge, l]) => [x0 + len * t, -(ridge - l * k)]);
  const between = (a, b) => way([...a, ...[...b].reverse()]);
  const n = ++used;
  const whole = between(up(1), down(1));
  return `<clipPath id="wb${n}"><path d="${whole}"/></clipPath><g clip-path="url(#wb${n})">${area(whole, edge)}${area(between(down(inner), down(1.4)), tint(edge, -0.2))}${area(between(up(inner), down(0)), flat)}${area(between(up(0), down(inner)), tint(flat, -0.2))}
    ${bands.map(([t0, t1, c]) => `<path fill="${c}" opacity=".82" d="M${f1(x0 + len * t0 + 8)}-60H${f1(x0 + len * t1 + 8)}L${f1(x0 + len * t1 - 8)} 60H${f1(x0 + len * t0 - 8)}Z"/>`).join('')}${inside}</g><path d="${whole}" fill="none" stroke="${INK}" stroke-width="3.4" stroke-linejoin="round"/>`;
}
/** A grip wound with cord of two colours, from `a` to `b`. */
function grip(a, b, r, under, cord) {
  const turns = Math.max(2, Math.round((b - a) / 21));
  const step = (b - a) / turns;
  const n = ++used;
  return `<clipPath id="wb${n}"><rect x="${f1(a)}" y="${f1(-r)}" width="${f1(b - a)}" height="${f1(r * 2)}" rx="3"/></clipPath><g clip-path="url(#wb${n})"><rect x="${f1(a)}" y="${f1(-r)}" width="${f1(b - a)}" height="${f1(r * 2)}" fill="${under}"/>
    <path fill="none" stroke="${cord}" stroke-width="${f1(step * 0.5)}" d="${Array.from({ length: turns + 1 }, (_, i) => `M${f1(a + i * step - 7)} ${f1(r + 2)}L${f1(a + i * step + 7)} ${f1(-r - 2)}`).join('')}"/><rect x="${f1(a)}" y="${f1(r * 0.3)}" width="${f1(b - a)}" height="${f1(r)}" fill="${INK}" opacity=".26"/></g><rect x="${f1(a)}" y="${f1(-r)}" width="${f1(b - a)}" height="${f1(r * 2)}" rx="3" fill="none" stroke="${INK}" stroke-width="3"/>`;
}
const OLD = ['#6f5a44', '#b7a486'];
const HERS = ['#efe4c8', '#b8382a'];
const BLACK = ['#2b2833', '#e9dcc0'];
/** The mark of Joss Ferrow: a round punch with a very small hammer in it. */
const mark = (x, y, r) => `<g transform="translate(${x} ${y})"><circle r="${r}" fill="${BRASS}" stroke="${INK}" stroke-width="3"/><g transform="rotate(62) scale(${r / 22})" fill="#4a2c14"><path d="M-2.200-13H2.200V13H-2.200Z"/><path d="M-9-14H9V-6H-9Z"/></g></g>`;
/** The burner of a lamp round the root of a weapon, and the wheel that turns the wick up. */
const burner = (x, r) => `<path fill="none" stroke="${INK}" stroke-width="9" stroke-linecap="round" d="M${x + 16} ${-r * 1.2}l26-7M${x + 18} ${-r * 0.4}l28-2M${x + 18} ${r * 0.4}l28 2M${x + 16} ${r * 1.2}l26 7"/><path fill="none" stroke="${BRASS}" stroke-width="4" stroke-linecap="round" d="M${x + 16} ${-r * 1.2}l26-7M${x + 18} ${-r * 0.4}l28-2M${x + 18} ${r * 0.4}l28 2M${x + 16} ${r * 1.2}l26 7"/>
  ${tube(`M${x - 9} ${r}V${r + 26}`, 6, BRASS)}${box(x - 24, r + 20, 30, 13, BRASS, 3, 3)}${area(`M${x - 20} ${-r * 1.2}H${x - 5}L${x} ${-r}L${x + 9} ${-r * 1.1}L${x + 22} ${-r * 1.4}V${r * 1.4}L${x + 9} ${r * 1.1}L${x} ${r}L${x - 5} ${r * 1.2}H${x - 20}Z`, BRASS, 3)}<path stroke="${tint(BRASS, 0.6)}" stroke-width="4" d="M${x - 17} ${-r * 0.7}H${x + 19}"/>`;
/** A flame that has stopped for a moment, lying along the blade. */
const flame = (x, h) => `<path class="wick" fill="#ff9a2e" d="M${x} 0C${x + h * 0.12} ${-h * 0.2} ${x + h * 0.42} ${-h * 0.24} ${x + h * 0.62} ${-h * 0.12}S${x + h * 0.88}-2 ${x + h} 0C${x + h * 0.88} 2 ${x + h * 0.8} ${h * 0.06} ${x + h * 0.62} ${h * 0.12}S${x + h * 0.12} ${h * 0.2} ${x} 0Z"/><path class="wick" fill="#ffe7a6" d="M${x + h * 0.08} 0C${x + h * 0.2} ${-h * 0.12} ${x + h * 0.44} ${-h * 0.1} ${x + h * 0.62} 0C${x + h * 0.44} ${h * 0.1} ${x + h * 0.2} ${h * 0.12} ${x + h * 0.08} 0Z"/>`;
/** What his hook leaves in something too thick to be cut: a dark wedge with bright lips. */
const bite = (x, y, h, d) => `<path fill="#120f12" stroke="${INK}" stroke-width="3" d="M${x + 2} ${y - h}L${x - d} ${y}L${x + 2} ${y + h}Z"/><path fill="none" stroke="${KEEN}" stroke-width="5" stroke-linecap="round" d="M${x} ${y - h - 2}l${f1(-d * 0.55)} ${f1(h * 0.5)}M${x} ${y + h + 2}l${f1(-d * 0.3)} ${f1(-h * 0.26)}"/>`;

// ------------------------------------------------------------ Four trades, three steps

const long = [
  () => {
    const shape = [[0, 0, 27, 27], [0.17, 0, 27, 27], [0.185, 0, 21, 27], [0.2, 0, 27, 27], [0.44, 0, 26, 26], [0.455, 0, 26, 19], [0.475, 0, 26, 26], [0.71, 0, 25, 25], [0.722, 0, 18, 25], [0.74, 0, 25, 25], [0.9, 0, 24, 24], [1, 0, 21, -9]];
    return `${blade(75, 735, 0.6, shape, { flat: '#98948f', edge: '#cfcac1', at: 0.585, deep: 21, inside: '<path fill="none" stroke="#6d6965" stroke-width="2.600" d="M190-8l52 8M300 10l70-5M560-4l46 6M640 9l34-3M716-9l22 5"/><path fill="#6d6965" opacity=".55" d="M284-13q26-8 52 2-24 14-52-2Z"/>' })}
      ${tube('M49 118C66 108 72 92 75 74L75 0 79-118', 21, IRON)}${[60, -60, -98].map((y) => `<circle cx="76" cy="${y}" r="4.600" fill="#3c3836"/>`).join('')}${grip(-82, 67, 13.5, ...OLD)}${box(-121, -12.5, 14, 25, '#4a4644')}${box(-112, -24.5, 28, 49, IRON, 3, 3)}<path stroke="${INK}" stroke-width="2.600" d="M-112-9H-84M-112 9H-84"/><path stroke="${tint(IRON, 0.5)}" stroke-width="4" d="M-107-17H-89"/>`;
  },
  () => {
    const shape = [[0, 0, 26, 26], [0.02, 0, 34, 34], [0.06, 0, 30, 30], [0.195, 0, 30, 30], [0.8, 0, 28.5, 28.5], [0.9, 0, 25.5, 25.5], [1, 0, 0, 0]];
    return `${blade(75, 840, 0.5, shape, { flat: GOOD, edge: KEEN, at: 0.585, deep: 22, bands: TEMPER.map((c, i) => [0.06 + i * 0.045, 0.105 + i * 0.045, c]) })}
      ${tube('M73 0C70 40 66 70 81 106 90 128 108 141 141 134', 20, BRASS)}${tube('M73 0C70-40 66-70 81-106 90-128 108-141 141-134', 20, BRASS)}${ball(145, 134, 8, BRASS)}${ball(145, -134, 8, BRASS)}${grip(-92, 65, 13.8, ...HERS)}${ball(-112, 0, 27, BRASS)}${mark(79, 0, 22)}`;
  },
  () => {
    const shape = [[0, 0, 24, 24], [0.05, 0, 31, 31], [0.16, 0, 29, 29], [0.62, 0, 31, 31], [0.8, 0, 33, 33], [0.9, 0, 26, 26], [1, 0, 0, 0]];
    return `${blade(75, 905, 0.58, shape, { flat: DARK, edge: '#8a90a6', at: 0.56, deep: 23.5, inside: `<path class="wick" fill="${WICK}" d="M115-5L830-3V3L115 5Z"/><path class="wick" fill="#ffe2a0" d="M568-9h26l-8 9h-10Z"/>` })}${flame(775, 112)}
      ${tube('M63 0C58 40 60 80 72 128 78 142 92 148 106 150', 18, DARK)}${tube('M63 0C58-40 60-80 72-128 78-142 92-148 106-150', 18, DARK)}${ball(111, 152, 10, BRASS)}${ball(111, -152, 10, BRASS)}${grip(-100, 49, 13.8, ...BLACK)}${burner(79, 19)}${area('M-132 0C-126-14-118-21-112-20S-101-12-99-7V7C-101 12-106 21-112 20S-126 14-132 0Z', BRASS, 3)}<path fill="none" stroke="${tint(BRASS, 0.6)}" stroke-width="4" d="M-122-7q5-7 11-7"/>`;
  },
];

/** The bow round the knuckles that every one of the pair has: it used to be a pair of shears. */
const bow = (w, fill) => tube('M72 0C71-22 70-38 66-42 52-60 34-68 14-69-24-72-62-58-80-32-88-18-88-6-84 0', w, fill);
const twins = [
  (cut) => {
    const shape = [[0, 0, 17, 21], [0.1, 2, 18, 34], [0.32, 2, 17, 36], [0.345, 2, 17, 28], [0.37, 2, 17, 35], [0.7, 0, 14, 26], [0.9, -4, 9, 14], [1, -9, 2, 3]];
    return `${blade(108, 425, 0.55, shape, { flat: '#97938c', edge: '#d2cdc4', at: cut && 0.52, deep: 20, wide: 0.05, inside: '<path fill="none" stroke="#6d6965" stroke-width="2.600" d="M150-12l60 4M300 4l52-6M420-8l30 3"/>' })}${box(-88, -10, 180, 20, IRON)}${bow(17, '#a8402e')}${grip(-70, 62, 12.5, ...OLD)}<circle cx="98" r="22" fill="${IRON}" stroke="${INK}" stroke-width="3"/><circle cx="98" r="9" fill="#1d1a1a"/><path fill="none" stroke="${tint(IRON, 0.5)}" stroke-width="4" d="M84-8q4-8 12-9"/>`;
  },
  (cut) => {
    const shape = [[0, 0, 16, 18], [0.07, 2, 18, 26], [0.15, 4, 18, 28], [0.31, 8, 18, 29], [0.55, 11, 17, 30], [0.75, 9, 15, 27], [0.9, 2, 11, 18], [1, -10, 1, 2]];
    return `${blade(86, 500, 0.52, shape, { flat: GOOD, edge: KEEN, at: cut && 0.56, deep: 21, wide: 0.05, bands: TEMPER.map((c, i) => [0.07 + i * 0.08, 0.15 + i * 0.08, c]) })}${bow(16, BRASS)}${grip(-74, 64, 12.5, ...HERS)}${box(63, -21, 26, 42, BRASS)}${ball(-90, 0, 15, BRASS)}${mark(78, 0, 15)}`;
  },
  (cut) => {
    const shape = [[0, 0, 15, 17], [0.1, 4, 19, 27], [0.35, 13, 19, 30], [0.6, 16, 18, 31], [0.8, 10, 15, 26], [0.92, 0, 10, 16], [1, -14, 1, 2]];
    return `${blade(92, 530, 0.55, shape, { flat: DARK, edge: '#8a90a6', at: cut && 0.53, deep: 22, wide: 0.05, inside: `<path class="wick" fill="none" stroke="${WICK}" stroke-width="6" stroke-linecap="round" d="M108-1C220-11 350-17 430-13S530-6 552-1"/>` })}${bow(16, DARK)}${grip(-74, 56, 12.5, ...BLACK)}${burner(78, 16.5)}${area('M-106 0C-102-10-97-16-92-15.500S-80-10-78-5V5C-80 10-87 16-92 15.500S-102 10-106 0Z', BRASS, 3)}`;
  },
];

const gavel = [
  () => `${tube('M-430 2C-300-6-160 6 0-3S500 6 930-2', 37, '#8f7556')}${grip(-300, -170, 20.5, '#7a6450', '#b7a486')}${grip(-62, 62, 20.5, '#7a6450', '#b7a486')}
    ${box(811, -150, 138, 300, '#9a8a76', 3.4, 7)}${area('M811-148L880-198 949-148Z', tint('#9a8a76', 0.18), 3.4)}<rect x="902" y="-148" width="45" height="296" fill="${INK}" opacity=".17"/>${box(808, 128, 144, 58, '#5f4d3c', 3.4, 8)}
    <path fill="none" stroke="#5a4a3c" stroke-width="5" stroke-linecap="round" d="M842-92V118M880-136V58M914-32V122"/><path fill="none" stroke="#c2a878" stroke-width="13" d="M808-54L952 44M808-36L952 62M808-18L952 80M808 80L952-18M808 62L952-36M808 44L952-54"/><path fill="none" stroke="${INK}" stroke-width="2" opacity=".6" d="M808-45L952 53M808-27L952 71M808 71L952-27M808 53L952-45"/>
    <path fill="none" stroke="${INK}" stroke-width="9" d="M862-88H898"/><path fill="none" stroke="${IRON}" stroke-width="5" d="M862-88H898"/><path fill="none" stroke="${INK}" stroke-width="3" d="M872-86C850-60 846-50 852-20S820 10 806 40"/>${bite(950, 82, 26, 50)}`,
  () => `${tube('M-430 0H870', 36, '#b58a58')}${grip(-310, -170, 19, ...HERS)}${grip(-66, 74, 19, ...HERS)}${area('M-446 0C-444-16-436-24-424-24S-408-20-406-17V17C-408 20-412 24-424 24S-444 16-446 0Z', BRASS, 3)}${box(786, -34, 32, 68, BRASS, 3, 5)}
    ${area('M814-100C799-90 799-74 806-40 812-14 812 14 806 40 799 74 799 90 814 100H946C961 90 961 74 954 40 948 14 948-14 954-40 961-74 961-90 946-100Z', '#8a5630', 3.4)}<path fill="${INK}" opacity=".2" d="M918-100H946C961-90 961-74 954-40 948-14 948 14 954 40 961 74 961 90 946 100H918C930 60 922 30 922 0S930-60 918-100Z"/><path fill="none" stroke="#5f361a" stroke-width="3" d="M842-92C834-50 844-30 842 6S834 60 840 94M884-94C892-60 882-40 886-26M880 28C886 50 878 70 884 94"/>
    ${[1, -1].map((s) => `<g transform="scale(1 ${s})">${box(796, 66, 168, 16, TEMPER[0], 3)}${box(794, 100, 172, 50, GOOD, 3.4, 6)}<rect x="796" y="114" width="168" height="10" fill="${TEMPER[2]}"/><rect x="920" y="102" width="44" height="46" fill="${INK}" opacity=".17"/>${box(806, 150, 148, 8, tint(GOOD, 0.3), 3, 3)}</g>`).join('')}${box(803, -24, 154, 48, BRASS, 3)}${mark(880, 0, 24)}${bite(966, 124, 15, 34)}`,
  () => `${tube('M-470 0H870', 34, DARK)}${grip(-330, -180, 18.8, ...BLACK)}${grip(-70, 80, 18.8, ...BLACK)}${area('M-506 0C-500-14-490-22-482-22S-462-18-458-14V14C-462 18-474 22-482 22S-500 14-506 0Z', BRASS, 3)}${burner(772, 25)}
    ${[1, -1].map((s) => `<g transform="scale(1 ${s})"><rect class="wick" x="808" y="36" width="144" height="20" fill="${WICK}"/><rect class="wick" x="803" y="92" width="154" height="22" fill="${WICK}"/>${box(802, -2, 156, 40, DARK, 3.4, 3)}${box(792, 54, 176, 40, DARK, 3.4, 5)}${box(785, 113, 190, 58, DARK, 3.4, 8)}<path stroke="#8a90a6" stroke-width="4" d="M810 62H950M804 121H956"/><rect class="wick" x="820" y="171" width="120" height="9" fill="${WICK}"/>${box(840, 178, 80, 10, DARK, 3, 3)}</g>`).join('')}${bite(976, 136, 16.500, 36)}`,
];

const shaft = (fill, w, d = 'M-950 0H1060') => tube(d, w, fill);
const pike = [
  () => `${shaft('#a07c52', 30, 'M-950 3C-700-6-500 7-250-4S200 7 500-3 800 6 1060 0')}${[-620, -280, 370, 660].map((x) => `<ellipse cx="${x}" cy="4" rx="13" ry="9" fill="#6b5236"/>`).join('')}${grip(-80, 80, 16.5, '#7a6450', '#b7a486')}${tube('M862 6C930 12 996 28 1000 62 1002 100 962 124 930 112 916 106 908 94 906 82', 14, IRON)}
    <g transform="translate(985 0) rotate(1.500)">${blade(0, 360, 0.55, [[0, 0, 12, 20], [0.06, 0, 14, 27], [0.42, 0, 14, 28], [0.45, 0, 14, 21], [0.49, 0, 14, 28], [0.82, -2, 12, 22], [1, -13, 1, 3]], { flat: '#9b9791', edge: '#d6d1c8', at: 0.66, deep: 19, wide: 0.075, inside: '<path fill="none" stroke="#6d6965" stroke-width="2.600" d="M60-6l50 4M190 4l44-6"/>' })}</g>
    ${[[865, 925, 5], [985, 1052, 6]].map(([a, b, n]) => `<path fill="none" stroke="${INK}" stroke-width="${f1((b - a) / n + 5)}" d="M${a} 0H${b}" stroke-dasharray="0"/>${Array.from({ length: n }, (_, i) => `<path stroke="${INK}" stroke-width="14" stroke-linecap="round" d="M${f1(a + ((i + 0.2) * (b - a)) / n)} 18L${f1(a + ((i + 0.8) * (b - a)) / n)}-18"/><path stroke="#c2a878" stroke-width="8.500" stroke-linecap="round" d="M${f1(a + ((i + 0.2) * (b - a)) / n)} 18L${f1(a + ((i + 0.8) * (b - a)) / n)}-18"/>`).join('')}`).join('')}`,
  () => `${shaft('#b58a58', 29.5)}${grip(-300, -170, 16.5, ...HERS)}${grip(-70, 90, 16.5, ...HERS)}${area('M-1040 0L-975-11-950-18H-900L-892-15V15L-900 18H-950L-975 11Z', GOOD, 3)}${tube('M972 14C940 40 930 90 950 112 972 146 1010 154 1040 150 1070 144 1074 118 1052 100 1040 96 1030 100 1026 108', 15, BRASS)}
    ${blade(1085, 360, 0.46, [[0, 0, 11, 11], [0.1, 0, 24, 24], [0.18, 0, 34, 34], [0.26, 0, 39, 39], [0.34, 0, 40, 40], [0.42, 0, 39, 39], [0.7, 0, 26, 26], [1, 0, 0, 0]], { flat: GOOD, edge: KEEN, at: 0.56, deep: 21, wide: 0.075, bands: TEMPER.map((c, i) => [0.1 + i * 0.08, 0.18 + i * 0.08, c]) })}${area('M952-15L960-22H990L1000-19 1012-22H1058L1076-17 1100-9V9L1076 17 1058 22H1012L1000 19 990 22H960L952 15Z', BRASS, 3)}${mark(1035, 0, 18)}`,
  () => `${shaft(DARK, 28.5)}${grip(-310, -170, 16.2, ...BLACK)}${grip(-75, 95, 16.2, ...BLACK)}${area('M-1060 0L-985-10-955-18.500H-905L-895-15V15L-905 18.500H-955L-985 10Z', BRASS, 3)}${[420, 740].map((x) => box(x - 10, -19, 20, 38, BRASS)).join('')}${tube('M990 14C962 40 960 80 990 116 1010 138 1040 150 1074 136', 15, DARK)}
    <path stroke="${INK}" stroke-width="7" d="M982 104H954"/><path stroke="${BRASS}" stroke-width="3" d="M982 104H954"/>${area('M956 104L942 84H894L888 88V120L894 124H942Z', WICK, 3)}<path class="wick" fill="#fff0c4" d="M900 104q18-13 34 0-16 13-34 0Z"/>${box(944, 86, 12, 36, BRASS, 3)}${box(880, 88, 10, 32, BRASS, 3)}
    <path class="wick" fill="${WICK}" d="M1080-9L1240-10 1370-7 1490 0 1370 7 1240 10 1080 9Z"/>${blade(1098, 430, 0.4, [[0, 12, 6, 10], [0.1, 19, 10, 21], [0.34, 20, 11, 25], [0.6, 16, 9, 17], [0.88, 6, 4, 7], [1, 0, 0, 1]], { flat: DARK, edge: '#8a90a6', at: 0.4, deep: 22, wide: 0.075 })}${blade(1098, 430, 0.4, [[0, -12, 10, 6], [0.1, -19, 21, 10], [0.34, -20, 25, 11], [0.6, -16, 17, 9], [0.88, -6, 7, 4], [1, 0, 1, 0]], { flat: DARK, edge: '#8a90a6' })}${burner(1062, 20)}`,
];

const ALL = {
  long: { all: long, view: [-150, -165, 1150, 330], notch: [[505, -8], [566, -8], [582, -10]] },
  twin: { all: twins, view: [-120, -150, 790, 300], notch: [[365, -78], [402, -82], [409, -86]] },
  gavel: { all: gavel, view: [-520, -210, 1510, 420], notch: [[950, 82], [966, 124], [976, 136]] },
  // Its other end does not fit on the page.
  pike: { all: pike, view: [40, -110, 1490, 290], notch: [[1222, -8], [1287, -8], [1270, -24]] },
};
/** `longblade0`, `twins2`, `pike1`: a trade, and how far one has got with it. */
const read = (k) => {
  const [, name, step] = /^(long|twin|gavel|pike)[a-z]*(\d)?$/.exec(k) ?? [null, 'long', 0];
  return [name, Math.min(2, +(step ?? 0))];
};
/**
 * The drawing, as wide as its box, and where the notch is in it: `at` in shares of its width and height.
 * `name` is for whoever cannot see it.
 */
export function weapon(k, name = '', cls = '') {
  const [kind, step] = read(k);
  const { all, view, notch } = ALL[kind];
  // Of a pair, one has been hit. They lie the way one lays them down: point to point past each other.
  const body = kind === 'twin' ? `<g transform="translate(0 74)">${all[step](false)}</g><g transform="translate(36-62)">${all[step](true)}</g>` : all[step]();
  const [x, y] = notch[step];
  return {
    at: [(x - view[0]) / view[2], (y - view[1]) / view[3]],
    ratio: view[2] / view[3],
    svg: `<svg class="arm step-${step} ${cls}" viewBox="${view.join(' ')}" style="--r:${(view[2] / view[3]).toFixed(3)}" role="img" aria-label="${esc(name)}" stroke-linejoin="round">${body}</svg>`,
  };
}
