// The alphabet that Breach is written in where it shouts: heavy, narrow, and drawn here, because no two
// computers own the same fat face. Everything that is meant to be read comfortably is set in the system's
// own letters; see style.css. Capitals are 100 high, y grows downwards, and stems are 20 wide.
//
// Used for the title, for stamps, for the days of the week on the manga page, for its noises, and for the
// few words that go right across the picture.
import { fracture } from './crack.js';

/** Round letters are all the same tin can: `w` wide, with a slot in the middle. */
const can = (w) => {
  const [m, r, i] = [w / 2, w, w - 20];
  return `M${m}-1C${r - 7}-1 ${r} 6 ${r} 20V80C${r} 94 ${r - 7} 101 ${m} 101S0 94 0 80V20C0 6 7-1 ${m}-1ZM${m} 16C${m - 3} 16 20 18 20 22V78C20 82 ${m - 3} 84 ${m} 84S${i} 82 ${i} 78V22C${i} 18 ${m + 3} 16 ${m} 16Z`;
};
const BOWL = 'M0 0H31C43 0 49 7 49 19V43C49 55 43 62 31 62H20V100H0ZM20 16.500V45.500H24C27.500 45.500 29 43.500 29 40V22C29 18.500 27.500 16.500 24 16.500Z';

/** What each one looks like and how much room it takes. Strokes that end in the open are cut a little askew, as if with a knife. */
const GLYPHS = {
  A: ['M14 0H37L52 100H31.500L29.300 82H21.200L19 100H-1ZM25.300 27 21 66.500H29.600Z', 51],
  B: ['M0 0H31C42 0 47.500 6 47.500 17V33C47.500 42 44.500 46.500 38.500 49C46 51 49.500 56 49.500 65V82C49.500 94 43.500 100 32 100H0ZM20 16V42H23.500C26.500 42 28 40.500 28 37V21C28 17.500 26.500 16 23.500 16ZM20 57V84H24C27.500 84 29.500 82 29.500 78.500V63C29.500 59 27.500 57 24 57Z', 49.5],
  C: ['M47.500 38H28V22C28 18 26.500 16 24 16S20 18 20 22V78C20 82 21.500 84 24 84S28 82 28 78V61L47.500 58V80C47.500 94 40 101 24 101S0 94 0 80V20C0 6 8-1 24-1S47.500 6 47.500 20Z', 47.5],
  D: ['M0 0H30C43 0 49 7 49 20V80C49 93 43 100 30 100H0ZM20 16.500V83.500H24C27.500 83.500 29 81.500 29 77.500V22.500C29 18.500 27.500 16.500 24 16.500Z', 49],
  E: ['M0 0H42.500L40 16.500H20V41H37.500L35.500 57.500H20V83.500H43.500L41 100H0Z', 43],
  F: ['M0 0H42L39.500 16.500H20V42H36.500L34.500 58.500H20V100H0Z', 40],
  G: ['M47.500 37H28V22C28 18 26.500 16 24 16S20 18 20 22V78C20 82 21.500 84 24 84S28 82 28 78V64.500H23.500V48.500H47.500V100H34L32 92.500C29 98.500 24.500 101 18.500 101C6 101 0 93 0 79V20C0 6 8-1 24-1S47.500 6 47.500 20Z', 47.5],
  H: ['M0 0H20V40H29V0H49V100H29V57H20V100H0Z', 49],
  I: ['M0 0H20V100H0Z', 20],
  J: ['M18.500 0H38.500V79C38.500 94 31.500 100 17 100H0L2 83.500H12C16.500 83.500 18.500 82 18.500 77Z', 38.5],
  K: ['M0 0H20V37L31 0H52L38 43.500 53 100H31.500L23.500 63 20 71.500V100H0Z', 51.5],
  L: ['M0 0H20V83.500H41.500L39 100H0Z', 40],
  M: ['M0 0H25L33.500 52 42 0H67V100H48.500V40L38.500 100H28.500L18.500 40V100H0Z', 67],
  N: ['M0 0H19.500L31 47V0H49.500V100H31L18.500 48V100H0Z', 49.5],
  O: [can(49), 49],
  P: [BOWL, 48],
  Q: [can(49), 49, 'M24 74H40L55 109H36Z'],
  R: ['M0 0H31C42.500 0 48.500 6 48.500 18V38C48.500 46.500 45.500 51.500 39.500 54.500L51 100H30L21.500 59H20V100H0ZM20 16.500V43.500H23.500C27 43.500 28.500 41.500 28.500 38V22C28.500 18.500 27 16.500 23.500 16.500Z', 49.5],
  S: ['M46 36 27 34V22C27 18 25.500 16 23 16S19.500 17.500 19.500 21V27C19.500 31 21 33.500 25 36.500L37 46C44 51.500 47 57 47 66V80C47 94 39 101 23.500 101S0 94 0 80V63L19.500 65V78C19.500 82 21 84 23.500 84S27.500 82.500 27.500 78.500V71C27.500 67 26 64.500 22 61.500L10 52C3 46.500 0 41 0 32V20C0 6 7.500-1 23-1S46 6 46 20Z', 47],
  T: ['M0 0H48L45.500 16.500H34V100H14V16.500H2.500Z', 48],
  U: ['M0 0H20V78C20 82 21.500 84 24.500 84S29 82 29 78V0H49V80C49 94 41 101 24.500 101S0 94 0 80Z', 49],
  V: ['M-1 0H19.500L26 60 32.500 0H53L37.500 100H14.500Z', 52],
  W: ['M-1 0H19L24.500 58 31 0H46L52.500 58 58 0H78L66.500 100H46L38.500 47 31 100H10.500Z', 77],
  X: ['M-1 0H20.500L26 26 32 0H53L37.500 49 54 100H32.500L25.500 71 18.500 100H-2L14.500 49Z', 52],
  Y: ['M-1 0H19.500L26 37 32.500 0H53L36 62V100H16V62Z', 52],
  Z: ['M2.500 0H45V15L22 83.500H46L43.500 100H-1V85L22 16.500H0Z', 45],
  0: [can(47), 47],
  1: ['M8 0H28V100H8V21L0 23V9C5 8 7.500 5 8 0Z', 28],
  2: ['M0 36V20C0 6 7.500-1 23-1S46 6 46 20V31C46 40 43 47 37 55L20 83.500H46.500L44 100H0V84L22 47C25.500 41 27 37 27 32V21C27 17.500 25.500 16 23 16S19.500 18 19.500 22V34Z', 46],
  3: ['M0 34V20C0 6 7.500-1 23-1S46 6 46 19V33C46 41 43 46 37 49C43.500 52 47 57 47 65V80C47 94 39 101 23.500 101S0 94 0 80V64L19.500 62V78C19.500 82 21 84 23.500 84S27.500 82 27.500 78V64C27.500 59 25.500 57 21 57H15V41H21C25 41 27 39 27 35V22C27 18 25.500 16 23 16S19.500 18 19.500 22V36Z', 47],
  4: ['M22 0H42V64H49V80H42V100H23.500V80H-1V65ZM23.500 64V32L14.500 64Z', 48],
  5: ['M3 0H44L41.500 16.500H20V36C23 33.500 26 32.500 30 32.500C41.500 32.500 47 40 47 54V79C47 94 39 101 23.500 101S0 94 0 80V64L19.500 62V78C19.500 82 21 84 23.500 84S27.500 82 27.500 78V56C27.500 51.500 26 49 23.500 49C21 49 19.500 51 19 54H1.500Z', 47],
  6: ['M47 34 28 36V22C28 18 26.500 16 24 16S20 18 20 22V42C23 39 26 38 30 38C41.500 38 47.500 45 47.500 58V79C47.500 94 39.500 101 24 101S0 94 0 80V20C0 6 8-1 24-1S47 6 47 20ZM24 54C21.500 54 20 56 20 60V78C20 82 21.500 84 24 84S28 82 28 78V60C28 56 26.500 54 24 54Z', 47.5],
  7: ['M2.500 0H45V15L28.500 100H8L24 16.500H0Z', 43],
  8: ['M24-1C39-1 46.500 6 46.500 19V32C46.500 40 43.500 45.500 38 48.500C45 51.500 48 57 48 65V80C48 94 40 101 24 101S0 94 0 80V65C0 57 3 51.500 10 48.500C4.500 45.500 1.500 40 1.500 32V19C1.500 6 9-1 24-1ZM24 15C21.500 15 20 17 20 21V36C20 40 21.500 42 24 42S28 40 28 36V21C28 17 26.500 15 24 15ZM24 56C21.500 56 20 58 20 62V79C20 83 21.500 85 24 85S28 83 28 79V62C28 58 26.500 56 24 56Z', 48],
  9: ['M.500 66 19.500 64V78C19.500 82 21 84 23.500 84S27.500 82 27.500 78V58C24.500 61 21.500 62 17.500 62C6 62 0 55 0 42V21C0 6 8-1 23.500-1S47.500 6 47.500 20V80C47.500 94 39.500 101 23.500 101S.500 94 .500 80ZM23.500 46C26 46 27.500 44 27.500 40V22C27.500 18 26 16 23.500 16S19.500 18 19.500 22V40C19.500 44 21 46 23.500 46Z', 47.5],
  '!': ['M0 0H21L16.500 68H4.500ZM0 79H20.500V100H0Z', 20.5],
  '?': ['M0 35V20C0 6 7.500-1 23-1S46 6 46 20V33C46 42 43 47.500 36 53C31 57 29.500 60 29.500 67V69H11V64C11 54 14 48.500 21 43C25.500 39.500 26.500 37 26.500 32V21C26.500 17.500 25.500 16 23 16S19.500 18 19.500 22V33ZM10 79H30.500V100H10Z', 46],
  '.': ['M0 79H20.500V100H0Z', 20.5],
  ',': ['M0 79H20.500V98L10 116H0L6 100H0Z', 20.5],
  ':': ['M0 79H20.500V100H0ZM0 36H20.500V57H0Z', 20.5],
  '-': ['M0 42H27.500L25.500 58.500H0Z', 26],
  '\u2013': ['M0 42H42L40 58.500H0Z', 40],
  '\u2019': ['M0 0H20.500V19L11 36H1L6.500 21H0Z', 20.5],
  '\u2026': ['M0 79H18V100H0ZM27 79H45V100H27ZM54 79H72V100H54Z', 72],
  '/': ['M22 0H38L16 100H0Z', 38],
  // Where the Unmaker has been: three strokes of an eraser.
  '\uE000': ['M3 24 34 14 40 27 6 38ZM0 47 41 38 38 54 4 61ZM7 72 37 65 32 80 10 84Z', 42],
  '&': ['M21-1C33-1 39 5 39 16V24C39 33 35.500 38.500 28.500 44.500L36 59C37 55 37.500 51 37.500 46H53C53 56 50.500 66 46 75L58 100H38L35 93C30 98.500 25 101 18.500 101C6 101 0 94 0 81V70C0 59 4 53 12 46.500C7 37 4.500 31 4.500 22V16C4.500 5 10-1 21-1ZM21.500 13C19.500 13 18.500 14.500 18.500 17V21C18.500 24.500 19.500 28 22 33C24.500 30 25.500 27.500 25.500 24V17C25.500 14.500 24 13 21.500 13ZM19 60C17 62 16 64.500 16 68V77C16 81.500 17.500 84 21 84C24 84 26.500 82 28.500 78.500Z', 56],
};
/** Pairs that would stand too far apart. */
const CLOSER = { AT: 9, TA: 9, AV: 10, VA: 10, AY: 10, YA: 10, LT: 9, LY: 11, LV: 10, AW: 8, WA: 8, FA: 6, PA: 8, TO: 3, OT: 3, RT: 2, RY: 4, KO: 2, LO: 2, AC: 2, CH: 0, EA: 1, 'T.': 10, 'Y.': 10, 'P.': 10, 'V.': 8, 'W.': 7, '7.': 8, 11: 4 };
const GAP = 8.5;
const SPACE = 24;

/** Where every letter of a word stands: [character, x], and how long all of it is. */
export function lay(text, gap = GAP) {
  let x = 0;
  const out = [];
  const all = [...text.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toUpperCase().replaceAll("'", '\u2019')];
  all.forEach((c, i) => {
    if (c === ' ') return void (x += SPACE);
    const g = GLYPHS[c];
    if (!g) return;
    if (i) x -= CLOSER[all[i - 1] + c] ?? 0;
    out.push([c, x]);
    x += g[1] + gap;
  });
  return { all: out, long: Math.max(0, x - gap) };
}
const drawn = (c) => {
  const [d, , more] = GLYPHS[c];
  return `<path fill-rule="evenodd" d="${d}"/>${more ? `<path d="${more}"/>` : ''}`;
};
/** A word as a group of paths, for whoever builds a larger drawing. */
export const paths = (text, gap) => {
  const { all, long } = lay(text, gap);
  return { long, html: all.map(([c, x]) => `<g transform="translate(${+x.toFixed(2)} 0)">${drawn(c)}</g>`).join('') };
};

let used = 0;
/**
 * A word as a picture that is as high as the text around it. `crack` is a number that decides how it is
 * broken, or nothing; `slip` is how far the halves have come apart; `more` goes into the tag.
 */
export function word(text, { gap, crack = 0, slip = 5, lean = 0, cls = '', pad = 2 } = {}) {
  const { long, html } = paths(text, gap);
  const skew = Math.tan((lean * Math.PI) / 180) * 100;
  const [w, h] = [long + pad * 2 + Math.abs(skew), 100 + pad * 2];
  const box = `viewBox="${-pad} ${-pad} ${w.toFixed(1)} ${h}"`;
  const tilt = lean ? ` transform="translate(${Math.max(0, skew).toFixed(1)} 0) skewX(${-lean})"` : '';
  const head = `<svg class="word ${cls}" ${box} style="--r:${(w / h).toFixed(3)}" role="img" aria-label="${text.replace(/[&<>"]/g, '').replaceAll('\uE000', '_')}">`;
  if (!crack) return `${head}<g${tilt}>${html}</g></svg>`;
  const n = ++used;
  // The line goes through the middle, from the upper right to the lower left.
  const line = fracture(crack, [long * 0.5 + 16, -12], [long * 0.5 - 14, 112], { jag: 6, bits: 9 }).main;
  const pts = line.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`);
  const half = (at, side, dx, dy) =>
    `<clipPath id="w${n}${at}"><polygon points="${pts.join(' ')} ${side},112 ${side},-12"/></clipPath><g clip-path="url(#w${n}${at})" transform="translate(${dx} ${dy})" class="half-${at}">${html}</g>`;
  return `${head}<g${tilt}>${half('a', -60, -slip / 2, slip * 0.35)}${half('b', long + 60, slip / 2, -slip * 0.35)}</g></svg>`;
}

/** The same letters for a canvas: draws them with the baseline at `y`, and returns how long the word was. */
const kept = new Map();
const shape = (c) => {
  if (!kept.has(c)) {
    const [d, , more] = GLYPHS[c];
    kept.set(c, [new Path2D(d), more ? new Path2D(more) : null]);
  }
  return kept.get(c);
};
/**
 * @param {CanvasRenderingContext2D} g
 * @param {{fill?: string, line?: string, thick?: number, align?: 'left'|'center'|'right', gap?: number, lean?: number, grow?: number}} o
 *   `thick` in hundredths of the height; `grow` makes every letter larger than the one before.
 */
export function write(g, text, x, y, size, { fill = '#fff', line = '', thick = 14, align = 'left', gap = GAP, lean = 0, grow = 1 } = {}) {
  const { all, long } = lay(text, gap);
  let total = long;
  const at = [];
  if (grow !== 1) {
    // Larger from letter to letter, so everybody moves up.
    let to = 0;
    all.forEach(([c, was], i) => {
      const k = grow ** i;
      const wide = (all[i + 1]?.[1] ?? long + gap) - was;
      at.push([c, to, k]);
      to += wide * k;
    });
    total = to - gap;
  } else for (const [c, was] of all) at.push([c, was, 1]);
  const k = size / 100;
  g.save();
  g.translate(x - (align === 'center' ? (total * k) / 2 : align === 'right' ? total * k : 0), y);
  g.scale(k, k);
  if (lean) g.transform(1, 0, -Math.tan((lean * Math.PI) / 180), 1, 0, 0);
  const each = (go) => {
    for (const [c, u, s] of at) {
      g.save();
      g.translate(u, -100 * s);
      g.scale(s, s);
      for (const p of shape(c)) p && go(p, s);
      g.restore();
    }
  };
  if (line) {
    g.strokeStyle = line;
    g.lineJoin = 'miter';
    g.miterLimit = 3;
    each((p, s) => {
      g.lineWidth = (thick * 2) / s;
      g.stroke(p);
    });
  }
  g.fillStyle = fill;
  each((p) => g.fill(p, 'evenodd'));
  g.restore();
  return total * k;
}
/** How long a word would be, in the same units as `size`. */
export const length = (text, size, gap) => (lay(text, gap).long * size) / 100;
