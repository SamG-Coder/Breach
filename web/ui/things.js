// What lies and stands on a desk on the fourteenth floor. Everything is made in code out of the parts of toy.js, in
// rems, and drawn once; only what is moved is drawn again.
import { lay, write } from '../letters.js';
import { face } from '../parts.js';
import { bent, dim, draw, moved, plate, prism, shadow, turned } from '../toy.js';

const INK = '#14151f';
const [WOOD, BRASS, STEEL, RED, GREEN, PAPER, MANILA, TEAL, ENAMEL] = ['#c98d55', '#e2a63e', '#a9b1b8', '#d43a24', '#2b8157', '#f6efe1', '#e6cb94', '#3f6c6d', '#f3ede0'];

// ------------------------------------------------------------ Rubber stamps

/** How high a print is, in rems, and how wide it gets with a word: the same shape as `stamp()` in paper.js. */
export const HIGH = 4.6;
export const wide = (word, high = HIGH) => ((lay(word, 9).long + 62) / 160) * high;

/**
 * The stamp itself. BREACH has been in use for years: its lacquer has come off where the thumb goes. KEPT
 * stood behind the radiator.
 */
export function rubber(word, kind) {
  const w = wide(word);
  const [x, y] = [w / 2 + 0.35, HIGH / 2 + 0.35];
  const old = kind === 'red';
  const color = old ? RED : GREEN;
  // The word stands on both sides of the handle, which happens to break it in the middle.
  const cut = Math.floor(word.length / 2);
  const ferrule = old ? 1.72 : 1.42;
  const label = {
    at: [-x + 0.5, -y + 0.5, 2.001], u: [1, 0, 0], v: [0, 1, 0],
    draw(g) {
      const [W, H] = [2 * x - 1, 2 * y - 1];
      g.fillStyle = '#fbf4e3';
      g.fillRect(0, 0, W, H);
      g.fillStyle = old ? '#b02a16' : '#1f6a45';
      for (const y of [0.3, H - 0.45]) g.fillRect(0.35, y, W - 0.7, 0.15);
      g.strokeStyle = INK;
      g.lineWidth = 0.07;
      g.strokeRect(0, 0, W, H);
      const ink = { fill: g.fillStyle, gap: 8, align: 'center' };
      const high = 2.05;
      const off = (W / 2 + ferrule) / 2 + 0.04;
      write(g, word.slice(0, cut), W / 2 - off, H / 2 + high / 2 + 0.05, high, ink);
      write(g, word.slice(cut), W / 2 + off, H / 2 + high / 2 + 0.05, high, ink);
    },
  };
  // One reads it from the other side, and only while it is in the air.
  const under = {
    at: [w / 2, -HIGH / 2, -0.001], u: [-1, 0, 0], v: [0, 1, 0],
    draw(g) {
      g.strokeStyle = old ? '#ff6a4c' : '#57b98a';
      g.lineWidth = 0.24;
      g.strokeRect(0.25, 0.25, w - 0.5, HIGH - 0.5);
      g.save();
      g.translate(w, 0);
      g.scale(-1, 1);
      write(g, word, w / 2, HIGH * 0.79, HIGH * 0.6, { fill: old ? '#ff6a4c' : '#57b98a', align: 'center', gap: 9 });
      g.restore();
    },
  };
  const grain = {
    at: [-x, y + 0.001, 1.78], u: [1, 0, 0], v: [0, 0, -1],
    draw(g) {
      g.strokeStyle = 'rgb(70 34 40 / .4)';
      g.lineWidth = 0.06;
      for (const [a, b, c] of [[0.35, 0.3, 0.62], [0.8, 0.05, 0.45], [1.12, 0.4, 0.97]]) {
        g.beginPath();
        g.moveTo(2 * x * b, a);
        g.bezierCurveTo(2 * x * (b + 0.1), a - 0.14, 2 * x * (c - 0.1), a + 0.12, 2 * x * c, a);
        g.stroke();
      }
    },
  };
  const handle = old
    ? [turned([[1.18, 2.45], [0.92, 3.3], [0.98, 4.3], [1.3, 5.0]], color), turned([[1.15, 4.75], [1.75, 5.25], [2.02, 6.05], [1.92, 6.85], [1.45, 7.5], [0.75, 7.82], [0.001, 7.9]], color, { gloss: 0.972 })]
    : [turned([[1.0, 2.45], [0.78, 3.1], [0.82, 3.7], [1.1, 4.1]], color), turned([[1.35, 4.05], [1.6, 4.3], [1.35, 4.55]], BRASS), turned([[1.05, 4.5], [1.42, 5.0], [1.55, 5.75], [1.3, 6.55], [0.7, 7.05], [0.001, 7.15]], color, { gloss: 0.968 })];
  const base = [
    prism(plate(w, HIGH, 0.12), 0, 0.42, old ? '#7c2a28' : '#2c4f45', { marks: [under], gloss: 0 }),
    prism(plate(2 * x, 2 * y, 0.34), 0.42, 2, WOOD, { bevel: 0.2, marks: [label, grain], gloss: 0, warm: true }),
    turned([[ferrule, 2], [ferrule, 2.3], [ferrule - 0.3, 2.55]], BRASS),
  ];
  return [...base, ...handle];
}
/** The tin with the ink, and how high the felt in it is. */
export const FELT = 0.9;
export const pad = (word, kind) => {
  const w = wide(word);
  const color = kind === 'red' ? '#9c2416' : '#1f5b41';
  return [
    prism(plate(w + 2.5, HIGH + 2.3, 0.75), 0, 0.85, '#525e66', { bevel: 0.16, gloss: 0 }),
    prism(plate(w + 1.7, HIGH + 1.5, 0.5), 0.85, FELT, color, { gloss: 0, dark: -1, bright: 0.9 }),
  ];
};

// ------------------------------------------------------------ Dom's terrible coffee

const COFFEE = { steaming: ['#5a3420', '#7a4a2c', 4.35], warm: ['#4a2c1e', '#5d3a28', 4.2], cold: ['#4b4038', '#5f5349', 4.0], none: ['#39312f', '#4a4140', 4.0] };
/** Draws the mug with its foot at 0, 0. `wave` runs from 0 to 1 while something shakes it. */
export function mug(g, how = 'steaming', wave = 0, look = {}) {
  const [r, z] = [2.75, 5.1];
  const grip = Array.from({ length: 13 }, (_, i) => {
    const t = -1.42 + (i / 12) * 2.84;
    return [r + 0.05 + 1.5 * Math.cos(t), 0.15, 2.7 + 1.72 * Math.sin(t)];
  });
  const wall = turned([[2.2, 0], [2.5, 0.2], [2.68, 0.9], [r, z - 0.25], [r - 0.07, z]], ENAMEL, { open: true });
  draw(g, [{ ...bent(grip, 0.36, ENAMEL), over: -9 }, wall], look);
  // What Dom writes under everything, set round the belly.
  g.save();
  const says = 'Kind regards';
  g.font = `700 1.06px ${face('script')}`;
  g.fillStyle = '#7d2417';
  let a = -0.74;
  for (const c of says) {
    const step = (g.measureText(c).width / r) * 1.02;
    const m = a + step / 2;
    g.save();
    g.transform(Math.cos(m), -Math.sin(m), 0, 0.62, r * Math.sin(m), r * Math.cos(m) - 2.0 * 0.5);
    g.fillText(c, -g.measureText(c).width / 2, 0);
    g.restore();
    a += step;
  }
  g.restore();
  // Into it one looks from above: the far wall, and the coffee.
  const top = -z / 2;
  g.save();
  g.beginPath();
  g.arc(0, top, r - 0.28, 0, 7);
  g.fillStyle = '#cfc3b4';
  g.fill();
  g.clip();
  const [dark, light, level] = COFFEE[how] ?? COFFEE.none;
  const y = -level / 2;
  // The rim throws its own shadow on the wall across.
  g.fillStyle = '#b3a49b';
  g.beginPath();
  g.arc(0.35, top + 0.4, r - 0.3, 0, 7);
  g.fill();
  g.fillStyle = dark;
  g.beginPath();
  g.arc(0, y, r - 0.42, 0, 7);
  g.fill();
  g.strokeStyle = light;
  g.lineWidth = 0.16;
  g.beginPath();
  g.arc(0, y, r - 0.56, 0, 7);
  g.stroke();
  if (how === 'cold' || how === 'none') {
    // It has grown a skin.
    g.strokeStyle = 'rgb(255 240 220 / .3)';
    g.lineWidth = 0.09;
    g.beginPath();
    g.moveTo(-1.5, y - 0.3);
    g.quadraticCurveTo(-0.6, y - 0.75, 0.2, y - 0.35);
    g.moveTo(-0.5, y + 0.55);
    g.quadraticCurveTo(0.5, y + 0.2, 1.3, y + 0.6);
    g.stroke();
  } else {
    g.fillStyle = 'rgb(255 236 206 / .8)';
    g.beginPath();
    g.ellipse(-0.95, y - 0.85, 0.62, 0.2, -0.62, 0, 7);
    g.fill();
  }
  for (let i = 0; wave > 0 && i < 3; i++) {
    const k = (wave * 1.6 + i / 3) % 1;
    g.strokeStyle = `rgb(255 232 200 / ${(0.55 * (1 - k) * Math.min(1, (1 - wave) * 2)).toFixed(3)})`;
    g.lineWidth = 0.12;
    g.beginPath();
    g.arc(0, y, 0.2 + k * (r - 0.7), 0, 7);
    g.stroke();
  }
  g.restore();
  g.strokeStyle = INK;
  g.lineWidth = 0.1;
  g.beginPath();
  g.arc(0, top, r - 0.28, 0, 7);
  g.stroke();
  g.lineWidth = 0.13;
  g.beginPath();
  g.arc(0, top, r - 0.01, Math.PI * 0.98, Math.PI * 2.02);
  g.stroke();
  g.strokeStyle = '#3f6c6d';
  g.lineWidth = 0.17;
  g.beginPath();
  g.arc(0, top, r - 0.145, 0, 7);
  g.stroke();
}
/** One picture of the steam, `t` in seconds. `how much` is 1 while it steams and less when it is only warm. */
export function steam(g, t, much = 1) {
  const ribbons = much > 0.6 ? [[-0.95, 0], [0.15, 2.1], [1.05, 4.4]] : [[0.1, 1]];
  for (const [x0, seed] of ribbons) {
    const n = 26;
    const high = 5.6 * (0.55 + 0.45 * much);
    const life = (t * 0.33 + seed * 0.37) % 1;
    const left = [];
    const right = [];
    for (let i = 0; i <= n; i++) {
      const k = i / n;
      const x = x0 + Math.sin(k * 5.2 - t * 1.5 + seed) * (0.14 + 0.75 * k) + Math.sin(k * 2.3 + t * 0.6 + seed * 2) * 0.35 * k;
      const w = (0.32 + 0.1 * Math.sin(seed + k * 7 - t * 2)) * Math.sin(Math.PI * Math.min(1, k * 1.08)) ** 0.7;
      left.push([x - w, -k * high]);
      right.push([x + w, -k * high]);
    }
    const fade = g.createLinearGradient(0, 0, 0, -high);
    const a = 0.62 * (0.8 + 0.2 * Math.sin(life * 2 * Math.PI)) * much;
    fade.addColorStop(0, `rgb(255 255 255 / ${(a * 0.2).toFixed(3)})`);
    fade.addColorStop(0.22, `rgb(255 255 255 / ${a.toFixed(3)})`);
    fade.addColorStop(1, 'rgb(255 255 255 / 0)');
    g.fillStyle = fade;
    g.beginPath();
    [...left, ...right.reverse()].forEach(([x, y], i) => (i ? g.lineTo(x, y) : g.moveTo(x, y)));
    g.closePath();
    g.fill();
  }
}

// ------------------------------------------------------------ Paper to come

/** The tray with the cases that wait. Each is a folder with its number on the tab. */
export function tray(names, high = 17) {
  const [w, d] = [13.4, high];
  const out = [
    prism(plate(w, d, 0.5), 0, 0.3, '#34565a', { bevel: 0.08 }),
    prism(plate(0.4, d, 0, -w / 2 + 0.2), 0.3, 3, TEAL, { gloss: 0 }),
    prism(plate(0.4, d, 0, w / 2 - 0.2), 0.3, 3, TEAL, { gloss: 0, over: 1 }),
    prism(plate(w - 0.8, 0.4, 0, 0, -d / 2 + 0.2), 0.3, 3, TEAL, { gloss: 0, over: -4 }),
  ];
  names.forEach((name, i) => {
    const z = 0.3 + i * 0.42;
    const tab = -w / 2 + 3.2 + ((names.length - 1 - i) % 3) * 3.1;
    const sheet = {
      at: [tab - 1.35, -d / 2 + 0.75, z + 0.401], u: [1, 0, 0], v: [0, 1, 0],
      draw(g) {
        g.fillStyle = '#fbf5e6';
        g.fillRect(0.3, 0.32, 2.1, 1.0);
        g.fillStyle = INK;
        g.font = `700 0.86px ${face('type')}`;
        g.textAlign = 'center';
        g.fillText(name, 1.35, 1.12);
      },
    };
    out.push(prism([[-w / 2 + 0.7, -d / 2 + 2.1], [tab - 1.6, -d / 2 + 2.1], [tab - 1.3, -d / 2 + 0.7], [tab + 1.3, -d / 2 + 0.7], [tab + 1.6, -d / 2 + 2.1], [w / 2 - 0.7, -d / 2 + 2.1], [w / 2 - 0.7, d / 2 - 0.5], [-w / 2 + 0.7, d / 2 - 0.5]], z, z + 0.4, i % 2 ? '#d9b877' : MANILA, { marks: [sheet], gloss: 0, over: i * 0.2 }));
  });
  return out;
}

// ------------------------------------------------------------ Things to write with. They lie along x

const lying = (p, r) => moved(p, [0, 0, r], [0, Math.PI / 2, 0]);
const bar = (from, to, r, color, more) => lying(turned([[r, from], [r, to]], color, { n: 20, ...more }), 0);
export const pencil = (long = 13) => {
  const r = 0.36;
  const lift = (p) => moved(p, [0, 0, r]);
  return [
    lift(bar(-long / 2, -long / 2 + 0.75, r * 0.95, '#ef8f8a')),
    lift(bar(-long / 2 + 0.75, -long / 2 + 1.7, r * 1.06, BRASS)),
    lift(bar(-long / 2 + 1.7, long / 2 - 1.5, r, '#ffb52e', { gloss: 0.9 })),
    lift(lying(turned([[r, long / 2 - 1.5], [0.12, long / 2 - 0.35]], '#ecc594'), 0)),
    lift(lying(turned([[0.12, long / 2 - 0.35], [0.001, long / 2]], '#2b2c38'), 0)),
  ];
};
export const marker = () => {
  const r = 0.72;
  const lift = (p) => moved(p, [0, 0, r]);
  return [lift(bar(-4.6, 1.5, r, '#ffe14a', { gloss: 0.9 })), lift(bar(1.5, 1.75, r * 1.05, '#d8b417')), lift(bar(1.75, 4.8, r * 1.08, '#2c2d3a', { gloss: 0.92 })), lift(lying(turned([[r * 0.86, -4.8], [r * 0.9, -4.6]], '#d8b417'), 0))];
};
export const pen = (long = 12) => {
  const r = 0.42;
  const lift = (p) => moved(p, [0, 0, r]);
  return [lift(bar(-long / 2, long / 2 - 3.2, r, '#26407e', { gloss: 0.92 })), lift(bar(long / 2 - 3.2, long / 2 - 2.9, r * 1.12, BRASS)), lift(lying(turned([[r * 0.95, long / 2 - 2.9], [r * 0.6, long / 2 - 1.2]], '#26407e'), 0)), lift(lying(turned([[r * 0.55, long / 2 - 1.2], [0.02, long / 2]], BRASS), 0))];
};

// ------------------------------------------------------------ Things one is given

/** From Tam's trolley. Eleven teeth a turn, less whatever is missing. */
export function biscuit(bite = true, r = 2.5) {
  const pts = [];
  const n = 110;
  for (let i = 0; i < n; i++) {
    const a = (i / n) * 2 * Math.PI;
    const d = r * (1 + 0.035 * Math.cos(a * 22));
    pts.push([Math.cos(a) * d, Math.sin(a) * d]);
  }
  const eaten = (p) => bite && Math.hypot(p[0] - r * 0.98, p[1] + r * 0.5) < r * 0.62;
  let shape = pts;
  if (bite) {
    // The rim as far as the teeth, and then along three of them.
    const first = pts.findIndex((p, i) => !eaten(p) && eaten(pts[(i + n - 1) % n]));
    shape = Array.from({ length: n }, (_, i) => pts[(first + i) % n]).filter((p) => !eaten(p));
    const [a, b] = [shape.at(-1), shape[0]];
    for (let i = 1; i < 18; i++) {
      const k = i / 18;
      const [x, y] = [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
      const deep = Math.sin(k * Math.PI) * 0.82 + 0.16 * Math.abs(Math.sin(k * Math.PI * 3));
      const l = Math.hypot(x, y) || 1;
      shape.push([x - (x / l) * deep * 0.9 - 0.12, y - (y / l) * deep * 0.9 + 0.05]);
    }
  }
  const holes = {
    at: [0, 0, 0.751], u: [1, 0, 0], v: [0, 1, 0],
    draw(g) {
      g.strokeStyle = 'rgb(120 62 24 / .55)';
      g.lineWidth = 0.1;
      g.beginPath();
      g.arc(0, 0, r * 0.8, bite ? 0.35 : 0, bite ? 5.05 : 7);
      g.stroke();
      g.fillStyle = 'rgb(96 48 20 / .75)';
      for (const [x, y] of [[0, 0], [-1, 0], [1, 0.1], [-0.5, 0.9], [0.5, 0.9], [-0.5, -0.9], [-1.4, 0.95], [-1.45, -0.85], [0, 1.65], [0.35, -0.85]]) {
        if (eaten([x * 1.25, y * 1.25])) continue;
        g.beginPath();
        g.arc(x, y, 0.13, 0, 7);
        g.fill();
      }
    },
  };
  return [prism(shape, 0, 0.75, '#e5ac5c', { bevel: 0.14, round: true, marks: [holes], gloss: 0, bright: 0.72, warm: true })];
}

/** Somebody's sixth birthday, on a paper plate. */
export function cake() {
  const [tip, half] = [[-3.7, 1.1], 0.5];
  const wedge = (r, z0, z1, color, more = {}) => {
    const pts = [tip];
    for (let i = 0; i <= 12; i++) {
      const a = -half + (i / 12) * 2 * half - 0.16;
      pts.push([tip[0] + Math.cos(a) * r, tip[1] + Math.sin(a) * r]);
    }
    return prism(pts, z0, z1, color, { gloss: 0, warm: true, fine: 0.4, ...more });
  };
  const top = 3.5;
  const puff = (x, y, k = 1) => moved(turned([[0.75 * k, 0], [0.82 * k, 0.25 * k], [0.55 * k, 0.6 * k], [0.18 * k, 0.95 * k], [0.001, 1.02 * k]], '#fff6f0', { gloss: 0, n: 18, bright: 0.45 }), [x, y, top]);
  return [
    { ...turned([[4.9, 0], [5.05, 0.05], [5.05, 0.4]], '#efe9dc', { gloss: 0, n: 48 }), over: -3 },
    { ...turned([[3.7, 0.12], [5, 0.42]], '#fffdf6', { inside: true, open: true, gloss: 0, n: 48 }), over: -2.6 },
    { ...turned([[3.7, 0.1], [3.7, 0.14]], '#f7f1e4', { gloss: 0, n: 48, bare: true }), over: -2.5 },
    { ...wedge(6.6, 0.2, 1.25, '#f6c878'), over: 1 },
    { ...wedge(6.6, 1.25, 1.62, '#d92f45'), over: 2 },
    { ...wedge(6.6, 1.62, 2.75, '#f6c878'), over: 3 },
    { ...wedge(6.75, 2.75, top, '#fff1ee', { bevel: 0.2, bright: 0.45 }), over: 4 },
    { ...puff(1.75, 0.2, 1.05), over: 6 },
    { ...puff(1.2, 1.75, 0.8), over: 7 },
    { ...puff(0.9, -1.25, 0.8), over: 5 },
    { ...moved(turned([[0.001, 0], [0.42, 0.1], [0.62, 0.5], [0.5, 0.95], [0.2, 1.12], [0.001, 1.1]], '#d21f3a', { gloss: 0.95 }), [1.75, 0.2, top + 0.7]), over: 8 },
    { ...moved(turned([[0.19, 0], [0.19, 2.3]], '#7cc6ee', { n: 14 }), [-0.9, 0.85, top]), over: 8 },
  ];
}

// ------------------------------------------------------------ Onto a canvas of its own

/**
 * A canvas `w` by `h` with one thing on it, its foot `x`, `y` from the upper left corner; one unit is `k` rems. Gives
 * back the canvas and `again(look)`, which draws it once more. `over(g)` may add what is no solid.
 */
export function stand(thing, { w, h, x = w / 2, y = h * 0.75, k = 1, look = {}, dark = 0.34, soft = 0.28, over = null } = {}) {
  const el = document.createElement('canvas');
  el.className = 'toy';
  el.setAttribute('aria-hidden', 'true');
  el.style.width = `${w * k}rem`;
  el.style.height = `${h * k}rem`;
  const me = {
    el,
    /** Where its foot is, in rems from the upper left corner. */
    foot: [x * k, y * k],
    again(more = {}, what = thing) {
      const px = rem() * k * Math.min(devicePixelRatio || 1, 3);
      const [W, H] = [Math.round(w * px), Math.round(h * px)];
      if (el.width !== W || el.height !== H) [el.width, el.height] = [W, H];
      const g = el.getContext('2d');
      g.setTransform(1, 0, 0, 1, 0, 0);
      g.clearRect(0, 0, W, H);
      g.setTransform(px, 0, 0, px, x * px, y * px);
      const l = { ...look, ...more };
      if (what.length) {
        dim(g, shadow(what, l), { a: dark, soft });
        draw(g, what, l);
      }
      over?.(g, l);
    },
  };
  me.again();
  return me;
}
/** One rem, in pixels. */
export const rem = () => parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
