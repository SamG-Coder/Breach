// Haircuts, drawn with the same scissors the engine uses (looks/hairs.rs, coils.rs, head.rs): a cut is a list of locks,
// each with the place it grows from, the place it ends, its width, and how far it stands off the head. Because
// they have a depth, a head can be turned.
//
// Roots are degrees: round from the front, and up from the horizon. Tips are millimetres from the middle of the head.
import { ease } from '../../parts.js';
import { INK, blend, mix, poly, rad } from './head.js';

/** The middle of the skull, and how far it reaches to the side, up and back. */
const M = [0, 16, -16];
const R = [74.5, 90, 94];
const toward = (az, el) => [Math.sin(rad(az)) * Math.cos(rad(el)), Math.sin(rad(el)), Math.cos(rad(az)) * Math.cos(rad(el))];
/** A point `off` over the skull. */
const over = (az, el, off = 0) => toward(az, el).map((v, i) => M[i] + v * (R[i] + off));
const norm = (v) => { const l = Math.hypot(...v) || 1; return v.map((x) => x / l); };
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const lerp = (a, b, t) => a.map((v, i) => mix(v, b[i], t));
/** Through all of them, without corners. */
function curve(p, u) {
  const n = p.length;
  const f = Math.min(1, Math.max(0, u)) * (n - 1);
  const i = Math.min(n - 2, Math.floor(f));
  const t = f - i;
  const [b, c] = [p[i], p[i + 1]];
  const a = p[i - 1] ?? b.map((v, k) => 2 * v - c[k]);
  const d = p[i + 2] ?? c.map((v, k) => 2 * v - b[k]);
  return b.map((q, k) => q + 0.5 * t * (c[k] - a[k] + t * (2 * a[k] - 5 * q + 4 * c[k] - d[k] + t * (3 * (q - c[k]) + d[k] - a[k]))));
}
const chance = (i, j) => { const x = Math.sin(i * 127.1 + j * 311.7) * 43758.5453; return x - Math.floor(x); };

// ------------------------------------------------------------ Locks

class Lock {
  constructor(root, tip, w, puff) {
    Object.assign(this, { root, tip, w, puff, bends: 0, n: 1, fan: 0, flips: 0, hold: 0, fine: 0, waves: null, dyed: false, spiky: false });
  }
  with(o) { return Object.assign(Object.create(Lock.prototype), this, o); }
  bend(bends) { return this.with({ bends }); }
  split(n, fan) { return this.with({ n, fan }); }
  flip(flips) { return this.with({ flips }); }
  wave(...waves) { return this.with({ waves }); }
  held(hold) { return this.with({ hold }); }
  spike() { return this.with({ fine: 1, spiky: true, hold: 0.38 }); }
  blunt() { return this.with({ fine: 0, hold: 0.94 }); }
  get mirrored() { return this.with({ root: [-this.root[0], this.root[1]], tip: [-this.tip[0], this.tip[1], this.tip[2]], bends: -this.bends }); }
}
const lock = (root, tip, w, puff) => new Lock(root, tip, w, puff);
/** One that runs out into a long point, which is what nearly all of them do. */
const l = (root, tip, w, puff, bends = 0) => lock(root, tip, w, puff).with({ fine: 1, bends });
/** One that lies along the head from one place on it to another. */
const lay = (from, to, off, w, puff) => l(from, over(...to, off), w, puff);
const row = (n, az, el, off, w, puff, turn) =>
  Array.from({ length: n }, (_, i) => {
    const j = (k) => ((i * 7 + k * 5 + n) % 11) / 5 - 1;
    const a = mix(...az, (i + 0.5) / n) + 3 * j(0);
    return lay([a, el[0] + 3 * j(1)], [a + turn + 4 * j(2), el[1] + 5 * j(3)], off * (1 + 0.3 * j(4)), w * (1 + 0.12 * j(5)), puff + j(6)).bend(3 * j(7));
  });
const both = (v) => v.flatMap((k) => [k, k.mirrored]);
/** Nobody is the same on both sides. */
const loose = (v, mm) => v.map((k, i) => { const j = (q) => ((i * 7 + q * 5) % 11) / 5 - 1; return k.with({ tip: [k.tip[0] + j(0) * mm, k.tip[1] + j(1) * 1.3 * mm, k.tip[2] + j(2) * 0.6 * mm], w: k.w * (1 + 0.1 * j(3)), bends: k.bends + 0.5 * mm * j(4) }); });
/** How far forward a brow and a cheek reach, for whatever hangs over them. */
const front = (x, y) => mix(16, 78 - 0.004 * Math.max(0, y - 10) ** 2, Math.max(0, 1 - (Math.abs(x) / 82) ** 2.9) ** (1 / 2.9));
const swept = (tips, part, puff, gather, bend) => tips.map(([x, y, w]) => { const long = ease(8, -24, y); return lock([part + (x * 0.62 - part) * gather, 66], [x, y, front(x, y) + 7 + 3 * long], w, puff + 1.5 * long).with({ bends: (x - part) * bend, fine: 1 }); });
const fringe = (tips, part, puff) => swept(tips, part, puff, 0.85, 0.05);
/** All the way from the whorl at the back of the crown over the top of the head. */
const fall = ([az, el], tips, puff) => tips.map(([x, y, w, bends]) => { const long = ease(8, -24, y); return l([az - x * 0.5, el], [x, y, front(x, y) + 4.5 + 2.5 * long], w, puff + 1.5 * long, bends).held(0.52); });
/** Drawn back to the one place where all of it is tied. */
const drawn = (roots, knot, w, puff) => roots.map((r, i) => { const j = [0, 1, -0.8, 0.6, -0.4][i % 5]; return l(r, [knot[0] + (Math.abs(r[0]) < 179 ? Math.sign(r[0]) : 0) * 5, knot[1] + 3 * j, knot[2]], w * (1 + 0.12 * j), puff + 0.9 * j).held(0.58); });
const back = (n, az, el, y, r, w, puff) =>
  Array.from({ length: n }, (_, i) => {
    const a = mix(...az, (i + 0.5) / n);
    const d = toward(a, 0);
    const k = r + [0, -4, 4, 2][i % 4];
    return l([mix(a, 180, 0.35), el], [d[0] * k * 0.86, y + [0, 11, -7, 5][i % 4], d[2] * k - 14], w, puff, [4, -3, 1][i % 3]);
  });
const curtain = (long) => both([[150, 82, 92, -86, -34, 16, 14, 3], [160, 80, 84, -118, -62, 17, 14, 3], [166, 78, 68, -132, -88, 17, 14, 2], [170, 76, 48, -142, -106, 17, 14, 2], [174, 75, 28, -150, -116, 17, 15, 1], [178, 74, 8, -138, -121, 16, 14, 0]].map(([a, e, x, y, z, w, p, b]) => l([a, e], [x, y - long, z], w, p, b)));

// ------------------------------------------------------------ Cuts

/** What a head of hair is put together from; `long` and `full` run from -1 to 1. */
class Head {
  constructor(long, full) {
    Object.assign(this, { long, full, locks: [], ropes: [], lumps: [], extras: [], cap: null });
  }
  mm(most) { return most * this.long; }
  /** Hair of one body with locks growing out of it: how thick it lies, where it parts, how high it begins. */
  grow(full, part, recede, locks) {
    const more = 1 + 0.32 * this.full;
    this.cap = { full: full * more, part, recede, tone: 0.42 };
    this.locks.push(...locks.map((k) => k.with({ puff: k.puff * mix(1, more, 0.8) })));
  }
  /** So short that it is a colour rather than a shape: `tone` is how much of it one sees on the skin. */
  shell(recede, thick, tone) { this.cap = { shell: thick, recede, tone }; }
  /** Hair that only grows on top; the rest is somebody else's business. */
  top(full, locks, where) {
    const more = 1 + 0.32 * this.full;
    this.crown = { full: full * more, where };
    this.locks.push(...locks.map((k) => k.with({ puff: k.puff * mix(1, more, 0.8) })));
  }
  /** Hair that hangs and swings, `n` locks side by side. If it is tied, it starts from one point and arches away from the head. */
  mane(at, dir, out, len, w, n, tied = 0, wave = null) {
    [dir, out] = [norm(dir), norm(out)];
    [len, w] = [len * (1 + 0.3 * this.long), w * (1 + 0.2 * this.full)];
    const side = norm(cross(dir, out));
    for (let layer = 0; layer < 2; layer++) {
      const m = n - layer;
      for (let i = 0; i < m; i++) {
        const x = m > 1 ? ((i + 0.5) / m) * 2 - 1 : 0;
        const far = len * [1, 0.88, 0.96, 0.82, 0.92][(i * 2 + layer * 2) % 5] * (1 - 0.1 * x * x) * (layer ? 0.9 : 1);
        const way = (t) => {
          let swell = 0.62 + 0.5 * Math.max(0, Math.sin(t * 2.6)) - 0.22 * ease(0.55, 1, t);
          if (tied) swell = mix(0.16, swell, ease(0, 0.3, t));
          const arch = tied * (ease(0, 0.16, t) - 0.35 * ease(0.25, 0.8, t)) + (0.012 + layer * 0.01 - 0.03 * x * x * (1 - 0.5 * t)) * w * 6;
          const sway = wave ? wave[0] * Math.sin((far * t * Math.PI * 2) / wave[1] + 0.8 * layer + 0.35 * x) * ease(0.05, 0.35, t) : 0;
          return at.map((v, k) => v + dir[k] * far * t + side[k] * (x * w * swell + sway) + out[k] * arch);
        };
        this.locks.push({ way, out, w: (w * 1.65) / m, hold: 0.52, fine: 1, start: 0.12, under: !layer, id: i + layer * n, mane: true });
      }
    }
  }
  tie(at, r) { this.extras.push({ kind: 'tie', at, r }); }
  plait(at, dir, len, w) {
    [dir, len, w] = [norm(dir), len * (1 + 0.28 * this.long), w * (1 + 0.15 * this.full)];
    this.ropes.push({ line: Array.from({ length: 17 }, (_, i) => at.map((v, k) => v + dir[k] * len * (i / 16) + (k === 2 ? 14 * Math.sin(i / 5) : 0))), r: (t) => (w / 2) * mix(1.1, 0.62, t), kind: 'plait' });
  }
  /** What a razor leaves, or a comb: `n` lumps over the head wherever `thick` says there is any. */
  cloud(thick, n, r, lift = 0) {
    for (let i = 0; i < n; i++) {
      const y = 1 - (2 * (i + 0.5)) / n;
      const a = i * 2.399963;
      const d = [Math.sqrt(1 - y * y) * Math.sin(a), y, Math.sqrt(1 - y * y) * Math.cos(a)];
      const [az, el] = [(Math.atan2(d[0], d[2]) * 180) / Math.PI, (Math.asin(y) * 180) / Math.PI];
      const t = thick(az, el);
      if (t > 0) this.lumps.push({ at: over(az, el, t - r * 0.55 + lift), r: r * (0.88 + 0.26 * chance(i, 1)), out: d, id: i });
    }
  }
  puff(at, r, n = 90) {
    r *= 1 + 0.3 * this.full + 0.15 * this.long;
    for (let i = 0; i < n; i++) {
      const y = 1 - (2 * (i + 0.5)) / n;
      const a = i * 2.399963;
      const d = [Math.sqrt(1 - y * y) * Math.sin(a), y, Math.sqrt(1 - y * y) * Math.cos(a)];
      this.lumps.push({ at: at.map((v, k) => v + d[k] * r * 0.8), r: r * 0.27 * (0.88 + 0.26 * chance(i, 2)), out: d, id: i });
    }
  }
}
export const hairline = (az, recede = 0) => {
  const LINE = [[0, 43], [26, 41], [44, 32], [57, 10], [68, -10], [90, -15], [104, -7], [125, -24], [150, -42], [180, -48]];
  const a = Math.min(180, Math.abs(az));
  const i = Math.max(0, LINE.findLastIndex((p, k) => k < 9 && p[0] <= a));
  const t = (a - LINE[i][0]) / (LINE[i + 1][0] - LINE[i][0]);
  return mix(LINE[i][1], LINE[i + 1][1], t * t * (3 - 2 * t) * 0.5 + t * 0.5) + recede * ease(110, 60, a);
};
/** Along the head, and from the angle `to` straight down to the height `end`. */
function hang(az, el, to, turn, off, end, n) {
  const p = over(az + turn, to, off);
  const way = [over(az, el, 1), over(az + turn * 0.35, mix(el, to, 0.3), off * 0.95), over(az + turn * 0.75, mix(el, to, 0.7), off * 1.1), p, [p[0] * 1.03, mix(p[1], end, 0.5), p[2] * 1.02], [p[0] * 1.04, end, p[2] * 1.02]];
  return Array.from({ length: n + 1 }, (_, i) => curve(way, i / n));
}
/** From one place on the head to another, the shortest way. */
function along(from, to, off, n) {
  const a = norm(toward(...from));
  const b = norm(to.map((v, i) => (v - M[i]) / R[i]));
  const w = Math.max(1e-3, Math.acos(Math.min(1, Math.max(-1, dot(a, b)))));
  return Array.from({ length: n + 1 }, (_, i) => { const t = i / n; const d = a.map((v, k) => (v * Math.sin((1 - t) * w) + b[k] * Math.sin(t * w)) / Math.sin(w)); return d.map((v, k) => M[k] + v * (R[k] + off * mix(0.55, 1, ease(0, 0.2, t)))); });
}
/** Roots of what hangs in rows round the head: how high, how many, how far from the face, how far off the head, the angle down to which they lie on it. */
const TIERS = [[-24, 9, 112, 4, -34], [4, 12, 84, 8, -14], [28, 14, 60, 13, 0], [52, 15, 0, 19, 8], [74, 9, 0, 25, 14]];
const tiers = () => TIERS.flatMap(([el, n, open, off, to], t) => Array.from({ length: n }, (_, i) => { let a = mix(open, 360 - open, (i + 0.5) / n); if (a > 180) a -= 360; return { az: a + 3 * (chance(i, t) - 0.5), el, t, off, to }; }));

const CUTS = {
  Crop(s) {
    const k = 1 + 0.35 * s.long;
    s.grow(10, 0, 1, [
      ...row(9, [112, 248], [-14, -40], 2, 9, 3, 0), ...row(9, [100, 260], [16, -18], 4, 13, 6, 0), ...row(9, [96, 264], [42, 6], 7 * k, 15, 10, 0),
      ...both([lay([64, 30], [70, -8], 3, 8, 5), lay([78, 46], [84, 6], 5, 13, 9), lay([98, 46], [100, 8], 5, 13, 9), l([64, 12], [74, -30, 27], 7, 4)]),
      ...row(8, [104, 256], [70, 32], 12 * k, 16, 15, 8).map((q) => q.split(2, 16).flip(6)),
      ...[[150, 72, 62, 58, 40, 14, 6], [170, 70, 40, 70, 62, 15, 5], [190, 70, -28, 74, 66, 15, -5], [212, 72, -60, 62, 40, 14, -6], [120, 78, 54, 46, 70, 13, 5], [90, 82, 34, 52, 86, 13, 6], [40, 86, 14, 48, 92, 13, 6], [300, 84, -8, 54, 92, 12, -4], [280, 82, -28, 48, 88, 13, -5], [250, 78, -50, 44, 72, 13, -6]].map(([a, e, x, y, z, w, b]) => l([a, e], [x, y + 3 * (1 - k), z + 6 * k], w, 15, b).split(2, 15).flip(7 * k)),
      ...loose(both([l([30, 62], [64, 24, 56], 11, 12, 4).split(2, 9), l([46, 56], [73, 2, 38], 10, 11, 3)]), 3),
    ]);
  },
  'Side part'(s) {
    const mm = s.mm(12);
    s.grow(12, -30, 2, [
      ...row(9, [110, 250], [-16, -42], 1.6, 9, 3, 0), ...row(8, [98, 262], [14, -20], 3, 14, 6, 0), ...row(8, [96, 264], [50, 4], 6, 17, 12, 0),
      ...both([lay([64, 28], [71, -8], 2.6, 8, 5), lay([80, 40], [92, 4], 4, 14, 8), l([64, 12], [74, -28, 27], 7, 4)]),
      l([-28, 80], [74, 52, -52], 18, 19, -8).split(2, 16), l([-28, 74], [84, 40, -20], 18, 21, -10).split(2, 16), l([-28, 68], [86, 28 - mm * 0.4, 10], 17, 22, -12).split(2, 14), l([-27, 62], [79, 18 - mm, 38], 16, 23, -14).split(2, 14),
      l([-26, 57], [66, 26 - mm, 64], 15, 23, -14).split(2, 13), l([-25, 52], [45, 34 - mm, 84], 13, 22, -11).split(2, 11), l([-24, 48], [21, 41 - mm * 0.6, 93], 11, 19, -7),
      l([-33, 76], [-74, 40, -44], 15, 14, 6), l([-33, 68], [-82, 22, -10], 15, 14, 7), l([-33, 60], [-79, 12, 18], 13, 13, 7), l([-33, 53], [-71, 16, 44], 11, 12, 6),
      l([-20, 58], [31, 14 - mm, 96], 5, 26, -8),
    ]);
  },
  'Swept back'(s) {
    const mm = s.mm(16);
    s.grow(13, 0, 4, [
      ...[-74, -60, -46, -33, -20, -7, 7, 20, 33, 46, 60, 74].map((az, i) => { const j = [0, 5, -3, 3][i % 4]; const a = Math.abs(az); return l([az, 49 - a * 0.5], [az * 1.12, 18 + 30 * (1 - a / 74) + j, -118 + a * 0.52 - mm * 0.4], 13, 17 - a * 0.1 + j * 0.3, az * 0.1).held(0.55).flip(4); }),
      ...[-52, -30, -10, 10, 30, 52].map((az, i) => l([az, 72], [az * 1.35, 30 - (i % 2) * 14, -128 + Math.abs(az) * 0.5 - mm * 0.6], 16, 21, az * 0.12).held(0.55).split(2, 17).flip(6)),
      ...both([l([64, 14], [80, -22, -52], 11, 9, -4).held(0.5), l([70, 2], [66, -48, -78], 11, 8, -4).held(0.5), l([112, -8], [46, -70 - mm, -88], 13, 7, -3).held(0.5).split(2, 13).flip(6), l([140, -30], [18, -80 - mm, -92], 13, 6, -2).held(0.5).split(2, 13).flip(6)]),
      l([9, 47], [23, 9 - mm, 103], 4.6, 13, 9), l([15, 46], [36, -14 - mm, 96], 3.8, 12, 11),
    ]);
  },
  Curtains(s) {
    const mm = s.mm(24);
    s.grow(14, 0.01, 0, [
      ...row(6, [122, 238], [-4, -44], 7, 14, 6, 0).map((q) => q.with({ tip: [q.tip[0], q.tip[1] - 16 - mm * 0.7, q.tip[2]] }).split(2, 16).flip(7)),
      ...back(7, [104, 256], 52, -62 - mm, 98, 23, 14).map((q) => q.split(2, 26).flip(11)), ...back(5, [112, 248], 74, -14 - mm * 0.5, 114, 24, 19).map((q) => q.split(2, 28).flip(9)),
      ...loose(both([l([9, 78], [27, 26, 91], 11, 20, 9), l([12, 76], [47, 6, 83], 13, 23, 14), l([16, 74], [64, -22 - mm * 0.5, 66], 14, 25, 16).split(2, 10).flip(4), l([24, 73], [77, -50 - mm, 46], 14, 25, 14).split(2, 12).flip(7), l([38, 72], [86, -64 - mm, 22], 15, 23, 11).split(2, 15).flip(9), l([62, 70], [94, -52 - mm, -6], 18, 20, 7).split(2, 20).flip(9), l([86, 66], [99, -58 - mm, -34], 18, 17, 5).split(2, 20).flip(9)]), 4),
    ]);
  },
  Tousled(s) {
    const mm = s.mm(14);
    const w = (q) => q.wave(3, 58);
    s.grow(17, 0, 0, [
      ...row(8, [112, 248], [-6, -44], 8, 14, 6, 6).map((q) => q.with({ tip: [q.tip[0], q.tip[1] - 12 - mm, q.tip[2]] }).split(2, 16).flip(6)),
      ...row(8, [92, 268], [40, -10], 17, 20, 13, -9).map((q) => w(q).split(2, 24).flip(13)), ...row(7, [84, 276], [62, 20], 25, 23, 19, 12).map((q) => w(q).split(3, 32).flip(13)), ...row(6, [70, 290], [80, 48], 30, 22, 23, -14).map((q) => q.split(2, 26).flip(10)),
      ...loose(both([l([64, 38], [77, -46 - mm, 30], 9, 10, -3).split(2, 8), w(l([78, 54], [93, -22 - mm, 10], 17, 17, 6)).split(2, 22).flip(10), l([100, 70], [104, 26, -14], 18, 20, 8).split(2, 22).flip(9)]), 6),
      l([150, 66], [58, 132, -10], 12, 20, 16).spike(), l([172, 62], [16, 142, -30], 13, 20, 15).spike(), l([196, 62], [-30, 130, -46], 12, 20, 12).spike(), l([120, 60], [92, 104, -12], 12, 20, 14).spike(),
      ...fall([160, 74], [[68, -26 - mm, 10, 7], [55, 2 - mm * 0.6, 13, 9], [40, 12, 13, 9], [25, -6 - mm, 13, 9], [9, 14, 12, 6], [-4, 2 - mm * 0.6, 11, 5], [-19, 22, 12, -4], [-34, 4 - mm * 0.6, 13, -8], [-49, 14, 12, -8], [-60, -8 - mm * 0.6, 12, -7], [-70, -34 - mm, 9, -6]], 20).map(w),
    ]);
  },
  Spikes(s) {
    const k = 1 + 0.22 * s.long;
    const spike = ([a, e, x, y, z, w, b]) => l([a, e], [x * k, 16 + (y - 16) * k, -16 + (z + 16) * k], w, 14, b).spike();
    s.grow(17, 0, 0, [
      ...row(7, [118, 242], [-8, -46], 6, 13, 5, 0),
      ...[[178, 72, 10, 190, -78, 23, 12], [150, 68, 72, 172, -70, 22, 12], [208, 68, -56, 180, -84, 22, -10], [126, 58, 122, 124, -70, 21, 12], [232, 58, -114, 138, -76, 21, -12], [106, 40, 134, 62, -62, 19, 10], [254, 40, -138, 74, -58, 19, -10], [166, 46, 44, 110, -176, 21, 8], [196, 42, -38, 82, -184, 21, -8], [146, 26, 86, 34, -156, 19, 8], [216, 24, -90, 20, -150, 19, -8], [178, 14, 6, 8, -174, 19, 5], [160, -4, 38, -52, -140, 16, 5], [202, -6, -42, -46, -138, 16, -5], [30, 74, 44, 164, -4, 18, 10], [-24, 74, -32, 172, -12, 18, -10], [56, 62, 92, 128, 0, 17, 10], [-58, 62, -86, 134, -8, 17, -10]].map(spike),
      ...loose(both([l([64, 34], [79, -50, 30], 10, 11, -4), l([76, 44], [104, -14, 14], 14, 15, 6).flip(8), l([92, 30], [108, -22, -26], 14, 13, 5).flip(9)]), 4),
      ...fall([176, 74], [[66, -14, 11, 6], [50, 12, 14, 7], [30, -2, 14, 7], [12, 18, 12, 6], [-6, -10, 13, -5], [-26, 16, 13, -6], [-46, 0, 14, -7], [-65, -20, 11, -6]], 17),
    ]);
  },
  Bob(s) {
    const low = -92 - s.mm(26);
    const v = [];
    for (let i = 0; i < 17; i++) { const a = mix(52, 308, (i + 0.5) / 17); const d = toward(a, 0); const j = [0, 2, -1.5][i % 3]; v.push(lock([a, 62], [d[0] * 90, low + 14 * ease(110, 180, 180 - Math.abs(a - 180)) + j, d[2] * 88 - 14], 17.5, 17).blunt().flip(-9).bend(1.5 * j)); }
    for (let i = 0; i < 9; i++) { const a = mix(70, 290, (i + 0.5) / 9); const d = toward(a, 0); v.push(l([a, 82], [d[0] * 96, low + 34 + 6 * (i % 2), d[2] * 100 - 14], 21, 21).held(0.7)); }
    v.push(...both([lock([50, 58], [77, low - 3, 34], 12, 17).blunt().flip(-5), lock([58, 52], [83, low - 1, 16], 13, 16).blunt().flip(-6)]));
    [-58, -42, -25, -8.5, 8.5, 25, 42, 58].forEach((x, i) => { const y = 7 - 0.0016 * x * x + [0, 1.5, -1][i % 3]; v.push(lock([x * 0.55, 74], [x, y, front(x, y) + 8], 10, 19).blunt().bend(x * 0.03)); });
    s.grow(14, 0, 0, v);
  },
  Shag(s) {
    const mm = s.mm(30);
    s.grow(17, 0, 0, [
      ...back(7, [100, 260], 10, -128 - mm, 92, 17, 10).map((q) => q.split(2, 20).flip(20)), ...back(8, [84, 276], 50, -72 - mm * 0.5, 108, 24, 18).map((q) => q.split(3, 32).flip(20)), ...back(6, [78, 282], 72, -8, 122, 25, 22).map((q) => q.split(3, 34).flip(16)), ...row(5, [100, 260], [84, 42], 22, 21, 22, 10).map((q) => q.split(2, 24).flip(10)),
      ...loose(both([l([60, 50], [76, -96 - mm, 32], 11, 15, -5).split(2, 12).flip(8), l([74, 54], [92, -84 - mm, 8], 15, 17, 5).split(2, 20).flip(18), l([54, 60], [78, -38, 44], 12, 18, 6).split(2, 14).flip(10), l([86, 68], [104, -18, -4], 18, 20, 7).split(2, 24).flip(14)]), 5),
      ...fall([176, 78], [[66, -24, 10, 6], [54, -6, 12, 6], [40, 6, 12, 6], [27, -8, 12, 5], [14, 6, 11, 4], [1, -12, 11.5, 3], [-12, 6, 11, -4], [-26, -6, 12, -5], [-40, 7, 12, -6], [-54, -4, 12, -6], [-66, -26, 10, -6]], 19),
    ]);
  },
  'Long, cut straight'(s) {
    const v = [...curtain(s.mm(20)), ...both([l([66, 72], [88, -140, 14], 14, 16, 3), l([92, 74], [95, -120, -16], 16, 16, 3), lock([44, 66], [68, -62, 55], 9.5, 17).blunt().bend(5), lock([54, 60], [76, -66, 40], 10, 16).blunt().bend(5)])];
    [-56, -40, -24, -8, 8, 24, 40, 56].forEach((x, i) => { const y = 4 - 0.0014 * x * x + [0, 1.2, -1.2][i % 3]; v.push(lock([x * 0.55, 74], [x, y, front(x, y) + 7], 9.6, 16).blunt().bend(x * 0.03)); });
    s.grow(11, 0, 0, v);
    for (const x of [-1, 0, 1]) s.mane([x * 54, -20, -92 + 12 * Math.abs(x)], [x * 0.05, -0.99, -0.11], [x * 0.3, 0.12, -0.95], x ? 620 : 660, 48, 4);
  },
  'Long waves'(s) {
    const mm = s.mm(20);
    const w = (q) => q.wave(6, 62);
    s.grow(15, -26, 0, [
      ...curtain(mm).map((q) => w(q).with({ puff: q.puff + 4 }).flip(6)), ...row(6, [100, 260], [80, 14], 22, 24, 21, 6).map((q) => w(q).split(2, 24).flip(8)),
      w(l([-24, 74], [30, 12, 91], 13, 24, -12)), w(l([-22, 75], [52, -8, 82], 14, 26, -15)).split(2, 10), w(l([-20, 76], [69, -40, 64], 15, 27, -14)).split(2, 12), w(l([-16, 78], [81, -104 - mm, 46], 16, 27, -12)).split(2, 16).flip(6), w(l([-6, 80], [92, -130 - mm, 22], 17, 25, -8)).split(2, 18).flip(8), w(l([20, 80], [98, -116 - mm, -8], 18, 22, -5)).split(2, 18).flip(8),
      w(l([-30, 72], [-50, 6, 80], 13, 20, 9)), w(l([-32, 72], [-68, -28, 62], 14, 21, 10)).split(2, 12), w(l([-36, 72], [-82, -96 - mm, 42], 16, 21, 9)).split(2, 16).flip(6), w(l([-44, 74], [-92, -128 - mm, 18], 17, 20, 7)).split(2, 18).flip(8), w(l([-66, 76], [-98, -112 - mm, -10], 18, 19, 5)).split(2, 18).flip(8),
    ]);
    for (const x of [-1, 0, 1]) s.mane([x * 56, -24, -94 + 12 * Math.abs(x)], [x * 0.09, -0.98, -0.13], [x * 0.34, 0.13, -0.94], x ? 500 : 540, 56, 4, 0, [9, 92]);
  },
  'High tail'(s) {
    const T = [0, 78, -108];
    s.grow(11, 0, 0, [
      ...both([...drawn([[14, 78], [38, 73], [66, 69], [92, 60], [106, 46]], T, 16, 13), ...drawn([[57, 44], [61, 29], [66, 13], [74, -3]], T, 13, 12), ...drawn([[110, 16], [116, -6], [130, -28], [150, -41], [172, -46]], T, 14, 8)]),
      ...loose(both([l([54, 48], [76, -70, 32], 8, 14, -6).split(2, 8), l([60, 40], [80, -44, 20], 6, 12, -5)]), 6),
      ...swept([[70, -34, 9], [58, -8, 11], [44, 5, 12], [29, -4, 12], [14, 10, 11], [0, 2, 11], [-13, 15, 10], [-28, 20, 11], [-43, 8, 12], [-57, -6, 11], [-69, -32, 9]], -18, 15, 0.42, 0.14),
    ]);
    s.tie(T, 15);
    s.mane(T, [0, -0.93, -0.36], [0, 0.36, -0.93], 560, 54, 6, 62);
  },
  'Low tail'(s) {
    const T = [0, -46, -98];
    s.grow(12, 0.01, 0, [
      ...both([...drawn([[14, 80], [46, 77], [76, 68], [94, 54], [104, 38], [122, 60], [150, 66]], T, 17, 13), ...drawn([[58, 40], [64, 24], [71, 8]], T, 13, 12), ...drawn([[116, 12], [122, -10], [140, -30], [160, -44]], T, 12, 7)]),
      ...loose(both([l([10, 76], [30, 20, 91], 11, 18, 9), l([14, 74], [51, 0, 82], 13, 20, 12), l([22, 73], [69, -30, 58], 13, 20, 12).split(2, 10), l([34, 72], [80, -66, 34], 11, 19, 9).split(2, 10).flip(4), l([44, 72], [84, -14, -6], 14, 17, 8)]), 5),
    ]);
    s.tie(T, 13);
    s.mane(T, [0, -0.97, -0.22], [0, 0.22, -0.97], 420, 40, 5, 22);
  },
  'Two tails'(s) {
    const T = [86, 56, -52];
    s.grow(11, 0, 0, [
      ...both([...drawn([[176, 82], [177, 62], [176, 42], [174, 22], [172, 2], [168, -20], [160, -40]], T, 15, 11), ...drawn([[20, 78], [62, 76], [118, 74], [140, 50], [136, 22], [128, -4], [118, -14]], T, 15, 12), ...drawn([[56, 46], [62, 30], [68, 12], [80, -4]], T, 13, 11)]),
      ...loose(both([l([54, 50], [75, -84, 36], 8.5, 14, -6).split(2, 9)]), 5),
      ...fringe([[-68, -30, 9], [-56, -6, 11], [-43, 6, 12], [-29, -4, 12], [-15, 9, 11], [-2, -7, 11], [11, 9, 10], [25, -2, 11], [39, 8, 12], [54, -6, 11], [67, -32, 9]], 0, 16),
    ]);
    for (const x of [-1, 1]) { const at = [x * T[0], T[1], T[2]]; s.tie(at, 14); s.mane(at, [x * 0.3, -0.94, -0.16], [x * 0.9, 0.3, -0.3], 540, 48, 5, 52); }
  },
  'One braid'(s) {
    const E = [64, -60, -58];
    s.grow(13, 24, 0, [
      ...drawn([[-160, 80], [-120, 74], [-96, 58], [-100, 36], [-118, 12], [-128, -10], [-146, -32], [-168, -44], [180, 70], [170, 44], [168, 16], [166, -14], [156, -38]], E, 17, 13), ...drawn([[20, 80], [60, 76], [92, 66], [104, 44], [112, 18], [116, -6], [134, -28]], E, 16, 13), ...drawn([[-60, 40], [-64, 24], [-70, 8], [-76, 64], [-40, 76]], [-50, -40, -88], 13, 13),
      l([26, 74], [44, 10, 86], 12, 19, 8), l([32, 73], [62, -14, 68], 13, 20, 10).split(2, 10), l([40, 72], [76, -52, 42], 12, 19, 9).split(2, 11).flip(4), l([54, 70], [84, -22, 14], 14, 18, 8), l([-56, 50], [-78, -74, 30], 8, 14, 7).split(2, 9), l([12, 72], [-70, -8, 50], 14, 20, 12).split(2, 11), l([8, 76], [-80, 6, 14], 15, 19, 10), l([4, 80], [-84, 14, -24], 16, 18, 8),
      ...swept([[20, 24, 10], [7, 14, 11], [-8, 19, 11], [-23, 8, 12], [-38, 13, 12], [-52, 0, 11], [-64, -20, 10]], 24, 17, 0.2, 0.22),
    ]);
    s.plait([64, -60, 4], [0.12, -0.97, 0.1], 330, 36);
  },
  Topknot(s) {
    s.shell(2, () => 1, (el) => mix(0.42, 0.8, ease(-24, 40, el)));
    const K = [0, 110, -52];
    s.top(9, [
      ...[-66, -50, -36, -22, -8, 6, 20, 34, 50, 66].map((az, i) => { const a = Math.abs(az); return l([az, 45 - 0.1 * a - Math.max(0, a - 40) * 0.12], [Math.sign(az) * 4, K[1] - 2 + (i % 3) * 2, K[2]], 12, 11 + (i % 2) * 1.6, az * 0.05).held(0.6); }),
      ...[-150, -128, -106, -86, 86, 106, 128, 150, 172, -172].map((az) => l([az, 38], [Math.sign(az) * 4, K[1] - 6, K[2] - 4], 12, 10).held(0.6)),
      l([-12, 46], [-26, 2, 101], 4.4, 11, -8), l([-20, 44], [-41, -18, 92], 3.8, 10, -9),
    ], (az, el) => ease(34, 46, el));
    s.tie([0, 100, -50], 13);
    s.extras.push({ kind: 'knot', at: K, r: 30, ends: 6 });
  },
  Undercut(s) {
    const mm = s.mm(26);
    s.shell(0, () => 1, (el) => mix(0.5, 0.72, ease(-20, 34, el)));
    const v = [];
    [[24, 50, -22, 16, 94, 12], [25, 55, -42, 0, 88, 14], [27, 60, -58, -26, 74, 15], [30, 65, -72, -58, 56, 16], [36, 70, -84, -74, 32, 17], [48, 74, -93, -66, 4, 18], [72, 76, -96, -56, -24, 18], [110, 76, -88, -50, -54, 18], [138, 72, -68, -44, -84, 18], [152, 66, -40, -30, -108, 17], [162, 58, -10, -14, -118, 15], [164, 48, 16, 4, -118, 12]].forEach(([a, e, x, y, z, w], i) => {
      v.push(l([a, e], [x, y + [0, 6, -5, 3][i % 4] - mm * ease(20, -40, y), z], w, 24 - 0.6 * Math.abs(i - 5), 13).split(2, 15).flip(5));
      if (i % 2 === 0) v.push(l([a + 4, e + 4], [x * 0.86, y + 22, z * 0.96], w * 0.9, 28, 14).split(2, 14).flip(4));
    });
    s.top(16, v, (az, el) => ease(30, 52, el + 0.18 * -Math.max(-90, Math.min(90, az))));
  },
  'Bun and pencil'(s) {
    const K = [0, 34, -116];
    s.grow(12, -22, 0, [
      ...both([...drawn([[18, 78], [44, 73], [70, 64], [92, 50], [104, 34]], K, 16, 13), ...drawn([[58, 42], [64, 26], [70, 10], [78, -6]], K, 13, 12), ...drawn([[114, 8], [122, -14], [138, -32], [156, -42], [174, -46]], K, 13, 8)]),
      l([56, 44], [78, -80, 28], 7.5, 14, -7).split(2, 8), l([-56, 44], [-79, -58, 30], 8, 15, 8).split(2, 9), l([-64, 30], [-80, -86, 14], 5, 11, 5), l([128, -22], [56, -98, -46], 6, 8, 6), l([-136, -26], [-48, -92, -56], 6, 8, -6), l([-28, 62], [-62, 4, 70], 13, 16, 8).split(2, 11), l([-40, 60], [-74, -18, 46], 13, 16, 8).split(2, 11), l([34, 62], [72, -8, 54], 13, 16, -8).split(2, 11),
      ...swept([[-52, 6, 11], [-38, 13, 12], [-22, 21, 12], [-6, 27, 11], [9, 25, 11], [25, 18, 12], [41, 10, 12], [56, -2, 11], [68, -24, 9]], -22, 16, 0.22, 0.2),
    ]);
    // On a drawing it sits a little higher than on a head, or nobody would know it is there.
    s.extras.push({ kind: 'knot', at: [0, 92, -96], r: 38, ends: 5 }, { kind: 'pencil', at: [0, 100, -96] });
  },
  Shaved(s) {
    const k = 0.5 + 0.5 * s.long;
    s.shell(0, () => mix(0.2, 2.6, k), (el) => mix(mix(0.26, 0.6, k), mix(0.5, 0.86, k), ease(-26, 30, el)));
  },
  Headscarf(s) { s.scarf = true; },
  Afro(s) {
    const big = 40 * (1 + 0.42 * s.full + 0.25 * s.long);
    s.shell(0, () => 6, () => 0.9);
    s.cloud((az, el) => { const e = el - hairline(az); return e > -4 ? big * ease(-3, 34, e) ** 0.62 * (1 - 0.3 * ease(-14, -48, el)) + 1 : 0; }, 230, 17);
  },
  'Short coils'(s) {
    const deep = 9 * (1 + 0.45 * s.full + 0.55 * s.long);
    s.shell(-1, () => 1.4, (el) => mix(0.3, 0.92, ease(-34, 10, el)));
    s.cloud((az, el) => { const a = Math.abs(az); const line = a < 50 ? hairline(az, -1) - 2 : mix(34, 12, ease(60, 150, a)); return el < hairline(az, -1) + 2.5 ? 0 : deep * ease(line - 2, line + 26, el) ** 0.7 - 1.4; }, 400, 8.6, 3);
  },
  Twists(s) {
    const mm = 34 * s.long;
    const more = 1 + 0.3 * s.full;
    s.shell(0, () => 2.2, () => 0.8);
    tiers().forEach(({ az, el, off, to }, id) => {
      const j = (q) => chance(id, q) * 2 - 1;
      const turn = Math.abs(az) < 52 ? -26 - 0.45 * az + 8 * j(1) : 5 * j(1);
      const a = Math.abs(az + turn);
      const end = mix(4, -64, ease(26, 66, a)) - mm * mix(0.4, 1, ease(20, 60, a)) + 11 * j(2);
      s.ropes.push({ line: hang(az, el, a < 58 ? 34 : to, turn, off * more + 2 * j(3), end, 12), r: (t) => 6.4 * more * mix(1, 0.62, ease(0.75, 1, t)), pitch: 13, kind: 'twist' });
    });
  },
  Locs(s) {
    const mm = 70 * s.long;
    const more = 1 + 0.24 * s.full;
    const K = [0, 48, -112];
    s.shell(0, () => 2.2, () => 0.8);
    tiers().forEach(({ az, el, t, off, to }, id) => {
      const j = (q) => chance(id, q + 4) * 2 - 1;
      const r = (u) => 6.6 * more * (1 + 0.1 * Math.sin(u * 31 + id * 1.7)) * mix(1, 0.8, ease(0.85, 1, u));
      if (t >= 3) {
        const line = along([az, Math.min(el, Math.abs(az) < 60 ? 47 : el)], K, 9 * more + 3 * j(3), 8);
        const [end, x] = [-150 - mm + 26 * j(4), 52 * j(1)];
        const out = [K, [x * 0.25, 52, -134], [x * 0.6, 18, -146], [x, -60, -128], [x * 1.15, end * 0.5 - 30, -136], [x * 1.2, end, -140]];
        s.ropes.push({ line: [...line, ...Array.from({ length: 10 }, (_, i) => curve(out, (i + 1) / 10))], r, pitch: 22, kind: 'loc' });
      } else s.ropes.push({ line: hang(az, el, to, 4 * j(1), off * 0.8 * more + 2 * j(3), -168 - mm + 30 * j(2) + (Math.abs(az) < 84 ? 30 : 0), 12), r, pitch: 22, kind: 'loc', cuff: id % 6 === 1 ? 0.72 : 0 });
    });
    s.tie(K, 20);
  },
  'Cornrows and a puff'(s) {
    const K = [0, 88, -84];
    s.shell(-1, () => 0.8, () => 0.52);
    for (const r of [[6, 43], [20, 42], [34, 37.5], [47, 28], [57, 12], [70, -8], [104, -4], [122, -20], [140, -34], [162, -43]]) for (const x of [1, -1]) s.ropes.push({ line: along([r[0] * x, r[1]], K, 4.2, 12), r: (t) => 6.2 * mix(0.5, 1, ease(0, 0.18, t)) * mix(1, 0.72, ease(0.75, 1, t)), pitch: 9, kind: 'braid', flat: true });
    s.tie([0, 96, -88], 24);
    s.puff([0, 124, -110], 50);
  },
  'Two puffs'(s) {
    s.shell(-1, () => 5, () => 0.85);
    for (const x of [-1, 1]) {
      for (const r of [[5, 43], [18, 42], [32, 38], [46, 28], [57, 12], [70, -8], [104, -5], [122, -22], [142, -35], [160, -42], [174, -30], [175, 0], [175, 34]]) s.ropes.push({ line: along([r[0] * x, r[1]], [x * 66, 82, -40], 7, 8), r: (t) => 6.4 * mix(0.4, 1, ease(0, 0.3, t)), kind: 'flat', flat: true });
      s.tie([x * 72, 90, -44], 21);
      s.puff([x * 98, 112, -54], 43, 70);
    }
  },
  'Long braids'(s) {
    const mm = 80 * s.long;
    const more = 1 + 0.22 * s.full;
    s.shell(0, () => 2, () => 0.72);
    tiers().forEach(({ az, el, t, off, to }, id) => {
      const j = (q) => chance(id, q + 6) * 2 - 1;
      const turn = Math.abs(az) < 70 && t >= 3 ? (az > -20 ? 1 : -1) * (76 + 10 * j(1)) - az : 4 * j(1);
      s.ropes.push({ line: hang(az, el, Math.abs(turn) > 12 ? 10 : to, turn, off * 0.92 * more + 2 * j(3), -262 - mm + 34 * j(2), 14), r: (u) => 5.2 * more * mix(1, 0.66, ease(0.86, 1, u)), pitch: 12, kind: 'braid', cuff: id % 5 === 2 ? 0.52 + 0.1 * j(4) : 0 });
    });
  },
  Ringlets(s) {
    const mm = 46 * s.long;
    const more = 1 + 0.34 * s.full;
    s.shell(0, (az, el) => 13 * more * ease(0, 30, el - hairline(az)), () => 1);
    tiers().forEach(({ az, el, t, off, to }, id) => {
      const j = (q) => chance(id, q + 8) * 2 - 1;
      const turn = Math.abs(az) < 50 && t >= 3 ? (az > 14 ? 44 : -44) - az * 0.36 + 6 * j(1) : 5 * j(1);
      const a = Math.abs(az + turn);
      const end = mix(-2, -118, ease(28, 72, a)) - mm * mix(0.4, 1, ease(20, 60, a)) + 15 * j(2);
      s.ropes.push({ line: hang(az, el, a < 58 ? 30 : to + 4, turn, (off + 7) * more + 3 * j(3), end, 16), r: (u) => 11 * more * mix(0.55, 1, ease(0.02, 0.4, u)) * mix(1, 0.6, ease(0.88, 1, u)), pitch: 19, kind: 'ringlet' });
    });
  },
};
export const CUT_NAMES = Object.keys(CUTS);

/** Cuts a head of hair, and dyes it: `way` is how the second colour is put into it. */
export function cut(name, long = 0, full = 0, way = 'None') {
  const s = new Head(long, full);
  (CUTS[name] ?? CUTS.Crop)(s);
  const real = s.locks.filter((k) => k.root);
  const least = (list, of) => list.reduce((a, b) => (!a || of(b) < of(a) ? b : a), null);
  if (way === 'One strand') {
    const k = least(real.filter((q) => q.tip[2] > 60 && Math.abs(q.tip[0]) > 8 && !q.spiky), (q) => q.tip[1] + 0.25 * Math.abs(q.tip[0] - 30));
    if (k) s.locks.push(k.with({ puff: k.puff + 5, w: k.w * 0.92, tip: [k.tip[0], k.tip[1] - 7, k.tip[2] + 5], dyed: true, last: true }));
  } else if (way === 'Both sides of the face') {
    for (const side of [-1, 1]) {
      const k = least(real.filter((q) => q.tip[0] * side > 48 && q.tip[2] > 6), (q) => q.tip[1] - 0.8 * q.tip[2]);
      if (k) s.locks.push(k.with({ puff: k.puff + 4, w: k.w * 1.04, tip: [k.tip[0] + 1.5 * side, k.tip[1] - 4, k.tip[2] + 5], dyed: true, last: true }));
    }
  } else if (way === 'Underneath') s.locks = s.locks.map((k) => (k.mane ? { ...k, dyed: k.under } : Math.abs(k.root[0]) > 58 && k.root[1] < 46 ? k.with({ dyed: true }) : k));
  else if (way === 'Streaks') s.locks = s.locks.map((k, i) => (k.mane ? { ...k, dyed: k.id % 3 === 1 } : k.root[1] > 44 && i % 3 === 0 ? k.with({ dyed: true }) : k));
  if (way !== 'None' && way !== 'Tips' && way !== 'One half') s.ropes.forEach((r, i) => (r.dyed = way === 'Streaks' ? i % 4 === 1 : way === 'Underneath' ? i < 21 : i % 23 === 7));
  if (way === 'Streaks' || way === 'Underneath') s.lumps.forEach((r) => (r.dyed = way === 'Streaks' ? r.id % 5 === 1 : r.out[1] < 0));
  s.dip = way === 'Tips';
  s.half = way === 'One half';
  return s;
}

// ------------------------------------------------------------ From a list of locks to a drawing

/** The light comes from the upper left and a little from the front, as in every room of the game. */
const LIGHT = norm([0.5, 0.72, 0.48]);
const breadth = (t, start, hold, fine) => {
  const x = Math.max(0, (t - hold) / (1 - hold));
  return mix(start, 1, ease(0, 0.36, t)) * Math.max(0, fine ? (1 - x) ** 1.1 * (1 + 0.62 * x) : 1 - x ** 1.55);
};
/** One blade of hair on the paper: both of its edges, how near it is, and how much light falls on it. */
function blade(way, w, { start, hold, fine, spiky }, to, n, out) {
  const [a, b] = [[], []];
  const ts = Array.from({ length: n + 1 }, (_, i) => 1 - (1 - i / n) ** 1.25);
  const p = ts.map(way);
  let z = 0;
  p.forEach((q, i) => {
    const d = norm(p[Math.min(n, i + 1)].map((v, k) => v - p[Math.max(0, i - 1)][k]));
    const o = out ?? norm(q.map((v, k) => (v - M[k]) / (R[k] * (k === 1 ? 1.25 : 1)) ** 2));
    const side = norm(cross(d, o));
    const k = w * breadth(ts[i], start, hold, fine);
    const [u, v] = [1, -1].map((s) => to(...q.map((c, j) => c + side[j] * s * k)));
    // Seen on edge a lock is thin, but never as thin as paper, and a spike is as thick as it is wide.
    const [x, y] = [(u[0] - v[0]) / 2, (u[1] - v[1]) / 2];
    const least = k * (spiky ? 1 : 0.34);
    const is = Math.hypot(x, y);
    if (is < least) {
      const [e, f] = [to(...p[Math.max(0, i - 1)]), to(...p[Math.min(n, i + 1)])];
      const len = Math.hypot(f[0] - e[0], f[1] - e[1]) || 1;
      let [nx, ny] = [(-(f[1] - e[1]) / len) * least, ((f[0] - e[0]) / len) * least];
      if (nx * x + ny * y < 0) [nx, ny] = [-nx, -ny];
      const c = [(u[0] + v[0]) / 2, (u[1] + v[1]) / 2];
      const t = spiky ? 1 : 1 - is / least;
      const m = [mix(x, nx, t), mix(y, ny, t)];
      [u[0], u[1], v[0], v[1]] = [c[0] + m[0], c[1] + m[1], c[0] - m[0], c[1] - m[1]];
    }
    a.push(u);
    b.push(v);
    z += ((u[2] + v[2]) / 2) * (i / n) ** 0.7;
  });
  // What begins on our side of the head lies on it, wherever it goes from there.
  const from = (a[Math.round(n * 0.3)][2] + b[Math.round(n * 0.3)][2]) / 2;
  const mid = p[Math.floor(n * 0.55)];
  const lit = dot(norm(mid.map((v, k) => (v - M[k]) / R[k])), turned(LIGHT, to));
  return { a, b, z: z / (n * 0.59), over: from > 14, lit, tip: p[n], x: mid[0] };
}
/** Light stays where it is while the head turns. */
const turned = ([x, y, z], to) => { const [c, s] = [Math.cos(to.turn), Math.sin(to.turn)]; return [x * c - z * s, y, z * c + x * s]; };

function strands(s, to, n) {
  const out = [];
  s.locks.forEach((k, which) => {
    if (k.mane) return void out.push({ ...blade(k.way, k.w, k, to, n + 6, k.out), dyed: k.dyed, mane: true });
    const rr = norm(toward(...k.root).map((v, i) => v / R[i]));
    const t0 = k.tip.map((v, i) => (v - M[i]) / R[i]);
    const far = Math.hypot(...t0);
    const at = norm(t0);
    const hug = ease(0.35, 0.95, Math.acos(Math.min(1, Math.max(-1, dot(rr, at)))));
    const across = norm(cross(at, rr));
    const free = Math.max(0, far - 1.1);
    const mid = (t, up) => { const d = norm(lerp(rr, at, t)); const r = mix(mix(1, far, t), 1 + up / 88, hug); return d.map((v, i) => M[i] + v * r * R[i]); };
    const add = (p, v, m) => p.map((q, i) => q + v[i] * m);
    const ctrl = [rr.map((v, i) => M[i] + v * 1.04 * R[i]), add(mid(0.36, k.puff), across, k.bends * 0.7), add(mid(0.72, k.puff * 1.05 + free * 22), across, k.bends), k.tip];
    const end = norm(k.tip.map((v, i) => v - ctrl[2][i]));
    const away = norm(k.tip.map((v, i) => v - M[i]));
    const start = k.spiky ? 1 : k.dyed || k.hold || (k.tip[2] < -40 && Math.abs(k.root[0]) < 75 && k.root[1] < 60) ? 0.1 : 0.55;
    for (let j = 0; j < k.n; j++) {
      const r = (q) => chance(which * 7 + j, q) * 2 - 1;
      let c = ctrl;
      let [w, hold, puff] = [k.w, k.hold || 0.4, 0];
      if (k.n > 1) {
        const u = ((j + 0.5) / k.n) * 2 - 1 + 0.1 * r(0);
        w = k.w * (1.42 / k.n) * (1 + 0.34 * r(1));
        hold = (k.hold || 0.56) + 0.05 * r(2);
        puff = 0.8 * r(3) + (j % 2 ? -0.9 : 0.9);
        const long = (0.5 + 0.5 * r(4)) * Math.max(k.fan, k.w) * 0.55;
        c = [add(c[0], across, u * k.w * 0.45), add(c[1], across, u * k.w * 0.8), add(c[2], across, u * mix(k.w, k.fan * 0.5, 0.35)), add(add(c[3], across, u * k.fan * 0.5), end, -long)];
      }
      c = [c[0], c[1], c[2], add(c[3], away, k.flips)];
      const way = (t) => {
        const p = curve(c, t);
        if (!k.waves && !puff) return p;
        const o = norm(p.map((v, i) => v - M[i]));
        const sway = k.waves ? k.waves[0] * Math.sin((p[1] * Math.PI * 2) / k.waves[1] + which * 0.55) * ease(0.14, 0.52, t) : 0;
        return p.map((v, i) => v + o[i] * puff + across[i] * sway);
      };
      out.push({ ...blade(way, w, { start, hold, fine: k.fine, spiky: k.spiky }, to, k.waves ? n + 6 : n), dyed: k.dyed, last: k.last, spiky: k.spiky });
    }
  });
  return out;
}

/** The same outline without corners, but with its point. */
function flowing({ a, b }, p) {
  const side = (v) => { for (let i = 1; i < v.length - 1; i++) p.quadraticCurveTo(v[i][0], v[i][1], (v[i][0] + v[i + 1][0]) / 2, (v[i][1] + v[i + 1][1]) / 2); };
  p.moveTo(a[0][0], a[0][1]);
  side(a);
  p.lineTo(a.at(-1)[0], a.at(-1)[1]);
  const c = b.toReversed();
  p.lineTo(c[0][0], c[0][1]);
  side(c);
  p.lineTo(b[0][0], b[0][1]);
  p.closePath();
  return p;
}

/** A net of points on the paper: only the side of it that looks at us. */
export function quads(rows, to, p = new Path2D(), keep = null) {
  const seen = rows.map((r) => r.map((q) => to(...q)));
  for (let j = 1; j < seen.length; j++)
    for (let i = 1; i < seen[j].length; i++) {
      const q = [seen[j - 1][i - 1], seen[j - 1][i], seen[j][i], seen[j][i - 1]];
      if (keep && !keep(rows[j][i], rows[j - 1][i - 1])) continue;
      const area = (q[2][0] - q[0][0]) * (q[3][1] - q[1][1]) - (q[3][0] - q[1][0]) * (q[2][1] - q[0][1]);
      if (area < 0) poly(q, p);
    }
  return p;
}
const wrap = (a) => ((((a + 180) % 360) + 360) % 360) - 180;
/** The hair as one body, from the crown down to where it begins. */
function mass(c, more = 0) {
  const rows = [];
  for (let j = 0; j <= 9; j++) {
    const v = j / 9;
    rows.push(Array.from({ length: 41 }, (_, i) => {
      const az = i * 9 - 180;
      const el = mix(90, hairline(az, c.recede), v);
      let off = 1.2;
      if (c.shell) off = c.shell(az, el) * (1 - v ** 6) + 0.9;
      else {
        const thin = 7 * (1 - v ** 5) + 1.2;
        const rim = mix(8, 30, ease(70, 20, Math.abs(az)));
        const part = c.part ? -5.5 * Math.exp(-((wrap(az - c.part) / 9) ** 2)) * ease(20, 45, el) * ease(92, 74, el) : 0;
        off = Math.max(thin, (c.full + part) * ease(rim - 6, rim + 26, el));
      }
      return over(az, el, off + more);
    }));
  }
  return rows;
}
function crown(c) {
  const least = Array.from({ length: 41 }, (_, i) => { let el = 88; while (el > 8 && c.where(i * 9 - 180, el - 2) > 0.04) el -= 2; return el; });
  return Array.from({ length: 10 }, (_, j) => least.map((low, i) => { const el = mix(90, low, j / 9); return over(i * 9 - 180, el, c.full * c.where(i * 9 - 180, el) + 1.2); }));
}

/**
 * Everything of a head of hair as it is seen from `to`, in layers: `behind` the neck, what lies `on` the head, and what hangs
 * `before` it. `tint` is the hair, `other` the second colour, `skin` what shows through where it is short: each `[name, light, dark]`.
 * `fine` draws more points and more light, for whoever comes close.
 */
export function dress(s, to, { tint, other, skin, ribbon, fine = false }) {
  const [light, dark] = [tint[1], tint[2]];
  const at = (t, lit, dyed, x) => {
    const [a, b] = dyed || (s.half && x < 0) ? [other[1], other[2]] : [light, dark];
    return blend(b, a, Math.max(0, Math.min(1, t * 0.66 + 0.2 + lit * 0.34)));
  };
  const n = fine ? 16 : 9;
  const all = strands(s, to, n);
  const shape = (q, p = new Path2D()) => (fine ? flowing(q, p) : poly([...q.a, ...q.b.toReversed()], p));
  const byDepth = (p, q) => (p.last ?? 0) - (q.last ?? 0) || p.z - q.z;
  const mine = (q) => q.z >= -8 || (q.over && !q.mane);
  const [far, near] = [all.filter((q) => !mine(q)), all.filter(mine)].map((v) => v.sort(byDepth));
  const ropes = s.ropes.map((r) => ({ ...r, seen: r.line.map((p) => to(...p)), x: r.line.at(-1)[0] })).map((r) => ({ ...r, z: r.flat ? r.seen[Math.floor(r.seen.length / 2)][2] : r.seen.reduce((a, p, i) => a + p[2] * i, 0) / ((r.seen.length * (r.seen.length - 1)) / 2) }));
  const lumps = s.lumps.map((k) => { const [x, y, z] = to(...k.at); return { ...k, x, y, z, lit: dot(k.out, turned(LIGHT, to)) }; });

  const union = (list) => { const p = new Path2D(); list.forEach((q) => shape(q, p)); return p; };
  const inked = (g, p, w) => { g.strokeStyle = INK; g.lineWidth = w * 2; g.lineJoin = 'round'; g.lineCap = 'round'; g.stroke(p); };

  const paintStrands = (g, list, w) => {
    const thin = blend(dark, '#000000', 0.35);
    for (const q of list) {
      const p = shape(q);
      const lit = ease(-0.25, 0.75, q.lit);
      if (fine) {
        const [a, b] = [q.a[0], q.a[n]];
        const paint = g.createLinearGradient(a[0], a[1], b[0], b[1] + 0.01);
        paint.addColorStop(0, at(0.12, lit, false, q.x));
        paint.addColorStop(0.45, at(0.42, lit, q.dyed, q.x));
        paint.addColorStop(1, at(0.95, lit, q.dyed, q.x));
        g.fillStyle = paint;
      } else g.fillStyle = at(0.5, lit, q.dyed, q.x);
      g.fill(p);
      g.strokeStyle = thin;
      g.globalAlpha = q.dyed ? 0.35 : 0.5;
      g.lineWidth = w * 0.42;
      g.stroke(p);
      g.globalAlpha = 1;
      const len = q.a.length - 1;
      if (s.dip) {
        const i = Math.round(len * 0.6);
        g.fillStyle = blend(other[2], other[1], 0.35 + 0.5 * lit);
        g.fill(poly([...q.a.slice(i), ...q.b.slice(i).toReversed()]));
      }
      // The ring of light that goes round every head in a drawing.
      if (lit > 0.4 && !q.spiky && Math.hypot(q.a[0][0] - q.a[len][0], q.a[0][1] - q.a[len][1]) > 34) {
        const up = (q.a[0][0] * 7 + q.b[len][0] * 3) % 1;
        const span = [0.17, 0.25, 0.33 + 0.1 * Math.abs(up), 0.46 + 0.06 * up].map((t) => len * t * (q.mane ? 0.6 : 1));
        const spot = (t, k) => { const [i, f] = [Math.floor(t), t % 1]; const e = (v) => [mix(v[i][0], v[Math.min(len, i + 1)][0], f), mix(v[i][1], v[Math.min(len, i + 1)][1], f)]; const [u, v] = [e(q.a), e(q.b)]; return [mix(u[0], v[0], k), mix(u[1], v[1], k)]; };
        g.fillStyle = blend(q.dyed || (s.half && q.x < 0) ? other[1] : light, '#ffffff', 0.2);
        g.globalAlpha = 0.9 * ease(0.4, 0.75, lit);
        g.fill(poly([spot(span[0], 0.45), spot(span[1], 0.2), spot(span[2], 0.3), spot(span[3], 0.42), spot(span[2], 0.62), spot(span[1], 0.74)]));
        g.globalAlpha = 1;
      }
    }
  };
  const lineOf = (r) => { const p = new Path2D(); r.seen.forEach((q, i) => (i ? p.lineTo(q[0], q[1]) : p.moveTo(q[0], q[1]))); return p; };
  const ropeInk = (g, list, w) => { g.strokeStyle = INK; g.lineCap = g.lineJoin = 'round'; for (const r of list) { if (r.kind === 'plait') continue; g.lineWidth = r.r(0.5) * 2 + w * 2; g.stroke(lineOf(r)); } };
  /** Three strands, laid over each other one after the other, a band, and what is left. */
  const plait = (g, r, w) => {
    const n = 11;
    const at2 = (t) => { const f = t * (r.seen.length - 1); const i = Math.min(r.seen.length - 2, Math.floor(f)); return [0, 1].map((k) => mix(r.seen[i][k], r.seen[i + 1][k], f - i)); };
    const bits = Array.from({ length: n }, (_, i) => {
      const t = (i / n) * 0.86;
      const [p, q] = [at2(t), at2(t + 0.06)];
      const a = Math.atan2(q[1] - p[1], q[0] - p[0]);
      const k = r.r(t);
      const s2 = i % 2 ? 1 : -1;
      const e = new Path2D();
      e.ellipse(p[0] - Math.sin(a) * s2 * k * 0.5, p[1] + Math.cos(a) * s2 * k * 0.5, k * 1.32, k * 0.78, a + s2 * 0.62, 0, 7);
      return [e, i];
    });
    const [p, q] = [at2(0.87), at2(1)];
    const k = r.r(0.9);
    const tail = new Path2D();
    const [dx, dy] = [q[0] - p[0], q[1] - p[1]];
    tail.moveTo(p[0] - k * 0.6, p[1]);
    tail.quadraticCurveTo(p[0] - k * 1.5, p[1] + dy * 0.8, p[0] + dx * 1.4 - k * 0.4, p[1] + dy * 1.9);
    tail.quadraticCurveTo(p[0] + k * 1.7, p[1] + dy * 0.9, p[0] + k * 0.6, p[1]);
    const all2 = new Path2D(tail);
    bits.forEach(([e]) => all2.addPath(e));
    inked(g, all2, w);
    g.lineWidth = w * 0.6;
    g.strokeStyle = blend(dark, '#000000', 0.35);
    for (const [e, i] of [[tail, 4], ...bits]) { g.fillStyle = at(0.3 + 0.1 * (i % 3), i % 2 ? 0.45 : 0.75, r.dyed, r.x); if (s.dip && i > 7) g.fillStyle = other[1]; g.fill(e); g.stroke(e); }
    g.fillStyle = ribbon ?? '#8a5a3a';
    g.beginPath();
    g.ellipse(p[0], p[1], k * 0.95, k * 0.55, Math.atan2(dy, dx) + 1.57, 0, 7);
    g.strokeStyle = INK;
    g.stroke();
    g.fill();
  };
  const paintRopes = (g, list, w) => {
    g.lineCap = g.lineJoin = 'round';
    for (const r of list) {
      if (r.kind === 'plait') { plait(g, r, w); continue; }
      const p = lineOf(r);
      const width = r.r(0.5) * 2;
      const mid = r.line[Math.floor(r.line.length / 2)];
      const lit = ease(-0.3, 0.8, dot(norm(mid.map((v, k) => (v - M[k]) / R[k])), turned(LIGHT, to)));
      g.strokeStyle = blend(dark, '#000000', 0.45);
      g.lineWidth = width + w * 0.9;
      g.stroke(p);
      g.strokeStyle = at(0.4, lit, r.dyed, r.x);
      g.lineWidth = width;
      g.stroke(p);
      if (s.dip) { const from = Math.round(r.seen.length * 0.62); g.strokeStyle = blend(other[2], other[1], 0.4 + 0.5 * lit); g.stroke(poly3(r.seen.slice(from))); }
      if (r.kind === 'flat') continue;
      // What it is made of: strands that lie over each other.
      let gone = 0;
      const [over1, under1] = [blend(r.dyed ? other[1] : light, '#ffffff', 0.22), blend(dark, '#000000', 0.3)];
      const h = width / 2;
      const [ticks, shine] = [new Path2D(), new Path2D()];
      for (let i = 1; i < r.seen.length; i++) {
        const [a, b] = [r.seen[i - 1], r.seen[i]];
        const d = Math.hypot(b[0] - a[0], b[1] - a[1]);
        const [ux, uy] = [(b[0] - a[0]) / (d || 1), (b[1] - a[1]) / (d || 1)];
        for (let u = r.pitch - gone; u <= d; u += r.pitch) {
          const [x, y] = [a[0] + ux * u, a[1] + uy * u];
          const q = (along2, side) => [x + ux * along2 - uy * side, y + uy * along2 + ux * side];
          const go = (p2, ...pts) => pts.forEach((v, k) => (k ? p2.lineTo(...v) : p2.moveTo(...v)));
          if (r.kind === 'braid') go(ticks, q(-h * 0.7, -h), q(h * 0.55, 0), q(-h * 0.7, h));
          else if (r.kind === 'ringlet') { go(ticks, q(-h * 0.55, -h), q(h * 0.1, -h * 0.2), q(h * 0.75, h)); go(shine, q(-h * 0.2, -h * 0.35), q(h * 0.35, h * 0.35)); }
          else go(ticks, q(-h * 0.7, -h), q(h * 0.7, h));
        }
        gone = (gone + d) % r.pitch;
      }
      g.strokeStyle = under1;
      g.lineWidth = Math.max(w * 0.5, r.kind === 'ringlet' ? 2.4 : 1.3);
      g.stroke(ticks);
      if (r.kind === 'ringlet' && lit > 0.3) { g.strokeStyle = over1; g.globalAlpha = 0.8 * lit; g.lineWidth = 2.6; g.stroke(shine); g.globalAlpha = 1; }
      if (r.cuff) { const [x, y] = r.seen[Math.floor(r.seen.length * r.cuff)]; g.fillStyle = INK; g.fillRect(x - h - 1.6, y - 4.6, width + 3.2, 9.2); g.fillStyle = '#e8c25a'; g.fillRect(x - h - 0.6, y - 3.4, width + 1.2, 6.8); }
    }
  };
  const poly3 = (pts) => { const p = new Path2D(); pts.forEach((q, i) => (i ? p.lineTo(q[0], q[1]) : p.moveTo(q[0], q[1]))); return p; };
  const discs = (list, more = 0) => { const p = new Path2D(); list.forEach((k) => { p.moveTo(k.x + k.r + more, k.y); p.arc(k.x, k.y, k.r + more, 0, 7); }); return p; };
  const paintLumps = (g, list) => {
    list.sort((a, b) => a.z - b.z);
    g.fillStyle = at(0.2, 0.2, false, 1);
    g.fill(discs(list));
    // Curls: light on the upper side of every one that looks at it.
    for (const [from, up, t] of [[-0.1, 0.12, 0.5], [0.42, 0.2, 0.86]]) {
      const some = list.filter((k) => k.lit > from);
      for (const dyed of [false, true]) for (const sideways of s.half ? [-1, 1] : [1]) {
        const mine = some.filter((k) => !!k.dyed === dyed && (!s.half || Math.sign(k.at[0] || 1) === sideways));
        if (!mine.length) continue;
        const p = new Path2D();
        mine.forEach((k) => { const r = k.r * (from > 0 ? 0.62 : 0.86); p.moveTo(k.x - k.r * up + r, k.y - k.r * up); p.arc(k.x - k.r * up, k.y - k.r * up, r, 0, 7); });
        g.fillStyle = at(t, t, dyed || (s.dip && false), sideways);
        g.fill(p);
      }
    }
    if (s.dip) { g.fillStyle = blend(other[2], other[1], 0.7); g.globalAlpha = 0.85; g.fill(discs(list.filter((k) => k.id % 3 === 0 && k.lit > -0.2), -list[0].r * 0.4)); g.globalAlpha = 1; }
    g.strokeStyle = blend(dark, '#000000', 0.4);
    g.lineWidth = 0.9;
    const p = new Path2D();
    list.filter((k) => k.lit > -0.4).forEach((k) => { const a = chance(k.id, 5) * 6.28; p.moveTo(k.x + Math.cos(a) * k.r * 0.62, k.y + Math.sin(a) * k.r * 0.62); p.arc(k.x, k.y, k.r * 0.62, a, a + 3.6); });
    g.globalAlpha = 0.55;
    g.stroke(p);
    g.globalAlpha = 1;
  };
  const capPath = s.cap && quads(mass(s.cap), to);
  const topPath = s.crown && quads(crown(s.crown), to);
  const close = (r) => r.z >= -6 || r.seen[Math.floor(r.seen.length * 0.2)][2] > 14;
  const nearRopes = ropes.filter(close).sort((a, b) => (a.flat ?? 0) - (b.flat ?? 0) || a.z - b.z);
  const farRopes = ropes.filter((r) => !close(r)).sort((a, b) => a.z - b.z);
  const nearLumps = lumps.filter((k) => k.z > 6);
  const farLumps = lumps.filter((k) => k.z <= 6);
  if (s.scarf) return scarf(to, ribbon);

  return {
    behind(g, w) {
      if (farLumps.length) { inked(g, discs(farLumps), w); paintLumps(g, farLumps); }
      inked(g, union(far), w);
      paintStrands(g, far, w);
      ropeInk(g, farRopes, w);
      paintRopes(g, farRopes, w);
      s.extras.filter((e) => to(...e.at)[2] < 0).forEach((e) => extra(g, e, to, w, at, ribbon));
    },
    /** The line round what lies close to the head comes before the head, or there would be one across the brow. */
    line(g, w) {
      if (capPath) inked(g, capPath, w);
      if (topPath) inked(g, topPath, w);
    },
    shadow: () => { const p = union(near.filter((q) => q.tip[2] > 20)); if (s.lumps.length) p.addPath(discs(nearLumps)); nearRopes.forEach((r) => r.seen.forEach(([x, y]) => { p.moveTo(x + 6, y); p.arc(x, y, r.r(0.5), 0, 7); })); return p; },
    on(g, w) {
      if (capPath) {
        if (s.cap.shell) {
          // What a razor leaves: skin with a shadow on it, stronger towards the crown.
          const [, y0] = to(0, 100, -16);
          const [, y1] = to(0, -60, -16);
          const paint = g.createLinearGradient(0, y0, 0, y1);
          for (const v of [0, 0.35, 0.65, 1]) paint.addColorStop(v, blend(skin[1], blend(dark, light, 0.35), s.cap.tone(mix(84, -46, v))));
          g.fillStyle = paint;
        } else g.fillStyle = at(0.35, 0.5, false, 1);
        g.fill(capPath);
        if (s.half && !s.cap.shell) { g.save(); g.clip(capPath); g.fillStyle = at(0.35, 0.5, true, 1); const [x] = to(0, 60, 40); g.fillRect(x, -200, 200, 300); g.restore(); }
      }
      if (topPath) { g.fillStyle = at(0.35, 0.5, false, 1); g.fill(topPath); }
    },
    before(g, w) {
      if (nearLumps.length) inked(g, discs(nearLumps), w);
      inked(g, union(near), w);
      this.on(g, w);
      if (nearLumps.length) paintLumps(g, nearLumps);
      paintStrands(g, near, w);
      ropeInk(g, nearRopes.filter((r) => !r.flat), w);
      paintRopes(g, nearRopes, w);
      s.extras.filter((e) => to(...e.at)[2] >= 0).forEach((e) => extra(g, e, to, w, at, ribbon));
    },
  };
}

/** Cloth instead of hair, pinned under the chin and thrown over a shoulder. */
function scarf(to, color) {
  // From the edge round the face, over the top and past the cheeks, to the back of the head.
  const ring = (v) =>
    Array.from({ length: 49 }, (_, i) => {
      const a = (i / 48) * Math.PI * -2;
      const [s, c] = [Math.sin(a), Math.cos(a)];
      const back = Math.sqrt(Math.max(0, 1 - ease(0.55, 1, v) ** 2));
      const wide = mix(64, 92, ease(0, 0.4, v)) * back;
      const high = (c > 0 ? mix(66, 120, ease(0, 0.42, v)) : mix(100, 124, ease(0, 0.4, v))) * back;
      return [wide * s, mix(-4, 8, v) + high * c, mix(c > 0 ? 77 - 43 * s * s : 62 - 28 * s * s, -116, v ** 1.15)];
    });
  const hood = Array.from({ length: 13 }, (_, i) => ring(i / 12));
  const deep = blend(color, '#1c1838', 0.42);
  const path = (list) => {
    const v = list.map((q) => to(...q));
    const p = new Path2D();
    v.forEach((q, i) => {
      const r = v[(i + 1) % v.length];
      const m = [(q[0] + r[0]) / 2, (q[1] + r[1]) / 2];
      if (i) p.quadraticCurveTo(q[0], q[1], ...m);
      else p.moveTo(...m);
    });
    p.quadraticCurveTo(v[0][0], v[0][1], (v[0][0] + v[1][0]) / 2, (v[0][1] + v[1][1]) / 2);
    p.closePath();
    return p;
  };
  const lay = (g, p, w, c = color) => { g.strokeStyle = INK; g.lineJoin = 'round'; g.lineWidth = w * 2; g.stroke(p); g.fillStyle = c; g.fill(p); };
  /** A fold runs along the cloth: `[angle, from, to]`, as far as it lies on our side. */
  const fold = (g, w, ...all) => {
    g.strokeStyle = blend(color, INK, 0.5);
    g.lineWidth = w * 0.8;
    g.lineCap = 'round';
    for (const [deg, u, v, bent = 0] of all) {
      g.beginPath();
      let pen = false;
      for (let i = 0; i <= 10; i++) {
        const row = ring(mix(u, v, i / 10));
        const at = (((deg + bent * (i / 10) ** 2) / 360) * 48 + 96) % 48;
        const [a, b] = [row[Math.floor(at)], row[Math.ceil(at)]];
        const q = to(...a.map((x, j) => mix(x, b[j], at % 1)));
        if (q[2] < -12) { pen = false; continue; }
        if (pen) g.lineTo(q[0], q[1]);
        else g.moveTo(q[0], q[1]);
        pen = true;
      }
      g.stroke();
    }
  };
  const facing = to(0, 0, 50)[2] > 0;
  const throat = [[-66, -74, 16], [-88, -112, 8], [-124, -170, -4], [-64, -200, 40], [0, -208, 60], [64, -200, 40], [124, -170, -4], [88, -112, 8], [66, -74, 16], [28, -94, 50], [0, -96, 54], [-28, -94, 50]];
  const nape = [[-80, 10, -60], [-100, -110, -50], [-142, -186, -20], [-70, -240, -70], [0, -254, -80], [70, -240, -70], [142, -186, -20], [100, -110, -50], [80, 10, -60], [0, 40, -110]];
  const tail = [[26, -122, 62], [62, -150, 58], [84, -262, 52], [66, -290, 54], [34, -276, 58], [12, -196, 64]];
  return {
    behind(g, w) {
      if (!facing) return;
      lay(g, path(nape), w, deep);
      // The far side of it, from within.
      lay(g, quads(hood.map((r) => r.toReversed()), to), w, deep);
    },
    line() {},
    on() {},
    shadow: () => quads(hood.slice(0, 4), to),
    before(g, w) {
      if (facing) {
        const t = path(throat);
        lay(g, t, w);
        g.save();
        g.clip(t);
        g.fillStyle = deep;
        g.globalAlpha = 0.6;
        const [x, y] = to(0, -96, 50);
        g.beginPath();
        g.ellipse(x, y, 76, 26, 0, 0, 7);
        g.fill();
        g.restore();
        lay(g, path(tail), w);
        g.strokeStyle = blend(color, INK, 0.5);
        g.lineWidth = w * 0.8;
        g.beginPath();
        for (const f of [[[-92, -150, 6], [-30, -182, 56], [18, -180, 62]], [[40, -152, 60], [58, -230, 56]], [[92, -152, 6], [60, -168, 40]]]) f.forEach((q, i) => { const [a, b] = to(...q); if (i) g.lineTo(a, b); else g.moveTo(a, b); });
        g.stroke();
      }
      const p = quads(hood, to);
      lay(g, p, w);
      g.save();
      g.clip(p);
      g.fillStyle = deep;
      g.globalAlpha = 0.6;
      const [x] = to(0, 0, 0);
      g.beginPath();
      g.moveTo(x + 46, -140);
      g.quadraticCurveTo(x + 94, -30, x + 58, 130);
      g.lineTo(x + 200, 130);
      g.lineTo(x + 200, -140);
      g.fill();
      g.globalAlpha = 1;
      fold(g, w, [24, 0.04, 0.5, 14], [-34, 0.06, 0.62, -10], [66, 0.02, 0.36, 8], [-78, 0.05, 0.4, -6], [128, 0.03, 0.3, 10], [-140, 0.04, 0.34, -8], [160, 0.4, 0.9], [200, 0.45, 0.8]);
      g.restore();
      if (!facing) {
        lay(g, path(nape), w);
        g.strokeStyle = blend(color, INK, 0.5);
        g.lineWidth = w * 0.8;
        g.beginPath();
        for (const f of [[[0, 6, -110], [-14, -110, -80], [-40, -206, -76]], [[24, 0, -110], [34, -90, -80], [70, -190, -60]]]) f.forEach((q, i) => { const [a, b] = to(...q); if (i) g.lineTo(a, b); else g.moveTo(a, b); });
        g.stroke();
      }
    },
  };
}

/** What holds it: a band, a knot, a pencil that has been looked for since Tuesday. */
function extra(g, e, to, w, at, ribbon) {
  const [x, y] = to(...e.at);
  g.save();
  g.translate(x, y);
  g.strokeStyle = INK;
  g.lineJoin = g.lineCap = 'round';
  if (e.kind === 'tie') {
    g.lineWidth = w * 1.4;
    g.fillStyle = ribbon ?? '#8a5a3a';
    g.beginPath();
    g.ellipse(0, 0, e.r + 5, e.r * 0.62 + 3, 0, 0, 7);
    g.stroke();
    g.fill();
  } else if (e.kind === 'knot') {
    g.lineWidth = w * 2;
    const p = new Path2D();
    for (let i = 0; i < 9; i++) { const a = (i / 9) * 6.283; p.moveTo(Math.cos(a) * e.r * 0.42 + e.r * 0.66, Math.sin(a) * e.r * 0.36); p.arc(Math.cos(a) * e.r * 0.42, Math.sin(a) * e.r * 0.36, e.r * 0.66, 0, 7); }
    g.stroke(p);
    g.fillStyle = at(0.4, 0.5, false, 1);
    g.fill(p);
    g.strokeStyle = at(0, 0, false, 1);
    g.lineWidth = 1.7;
    g.beginPath();
    for (let i = 0; i < 6; i++) { const a = i * 1.05; g.moveTo(Math.cos(a) * e.r * 0.95, Math.sin(a) * e.r * 0.85); g.quadraticCurveTo(Math.cos(a + 0.9) * e.r * 0.9, Math.sin(a + 0.9) * e.r * 0.8, Math.cos(a + 2) * e.r * 0.2, Math.sin(a + 2) * e.r * 0.2); }
    g.stroke();
    g.fillStyle = at(0.95, 0.9, false, 1);
    g.beginPath();
    g.ellipse(-e.r * 0.3, -e.r * 0.42, e.r * 0.3, e.r * 0.13, -0.5, 0, 7);
    g.fill();
  } else if (e.kind === 'pencil') {
    g.rotate(-0.5);
    g.lineWidth = w * 1.6;
    for (const [col, u, v] of [['#e8b23a', -62, 44], ['#ecd2ae', -74, -62], ['#b9bcc4', 44, 52], ['#e4808a', 52, 62]]) { g.fillStyle = col; g.beginPath(); if (u === -74) { g.moveTo(-74, 0); g.lineTo(-62, -4.4); g.lineTo(-62, 4.4); g.closePath(); } else g.rect(u, -4.4, v - u, 8.8); g.stroke(); }
    for (const [col, u, v] of [['#e8b23a', -62, 44], ['#ecd2ae', -74, -62], ['#b9bcc4', 44, 52], ['#e4808a', 52, 62]]) { g.fillStyle = col; g.beginPath(); if (u === -74) { g.moveTo(-74, 0); g.lineTo(-62, -4.4); g.lineTo(-62, 4.4); g.closePath(); } else g.rect(u, -4.4, v - u, 8.8); g.fill(); }
  }
  g.restore();
}
