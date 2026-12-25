// Whoever stands there from head to foot: a frame (looks/frames.rs), a way of standing, and clothes. The same pen as for the
// heads. Millimetres from the floor between the feet; x to the right of whoever it is, y up, z forward.
import { ease } from '../../parts.js';
import { INK, blend, mix, poly, round } from './head.js';

/** Legs, torso, arms, shoulders, hips, bulk, head, how low it sits, scale; the belly; feet apart, arms away, stoop. */
const SHAPES = {
  Even: [1.09, 0.93, 0.97, 0.82, 0.89, 0.79, 1.26, 0.002, 0.945, 0, 0, 0, 0], Slight: [1.1, 0.9, 0.95, 0.7, 0.84, 0.68, 1.29, 0.006, 0.915, 0, -0.02, -0.02, 0.02], Wiry: [1.13, 0.92, 0.99, 0.8, 0.8, 0.7, 1.24, 0, 0.965, 0, 0.005, 0.01, 0.05],
  Athletic: [1.11, 0.94, 0.98, 0.95, 0.88, 0.88, 1.21, 0, 0.98, 0, 0.02, 0.05, -0.05], Broad: [1.05, 0.98, 1, 1.1, 0.96, 1.04, 1.17, 0, 0.99, 0.1, 0.045, 0.1, -0.03], Heavy: [0.97, 0.98, 0.98, 0.98, 1.15, 1.14, 1.27, 0.004, 0.955, 0.85, 0.06, 0.13, -0.07],
  Stout: [0.8, 0.9, 0.92, 0.96, 1.06, 1.04, 1.4, 0.014, 0.86, 0.45, 0.055, 0.12, -0.04], Small: [0.98, 0.86, 0.92, 0.7, 0.86, 0.7, 1.42, 0.014, 0.835, 0, -0.01, 0, -0.02], Tall: [1.19, 0.97, 1.02, 0.9, 0.88, 0.82, 1.14, 0, 1.03, 0, 0, 0, 0.01],
  Lanky: [1.27, 0.95, 1.1, 0.8, 0.8, 0.68, 1.1, 0, 1.06, 0, -0.01, 0, 0.13], Giant: [1.1, 1.06, 1.06, 1.2, 1.04, 1.2, 1.02, 0, 1.15, 0.25, 0.06, 0.14, 0.05], Round: [1, 0.9, 0.94, 0.8, 1.1, 0.92, 1.33, 0.01, 0.89, 0.4, 0.02, 0.07, -0.05],
};
/** What the badge calls them. */
const PLAIN = { Lean: 'Wiry', Average: 'Even', Sturdy: 'Athletic', Short: 'Small' };

export function frameOf(l) {
  const [leg, torso, arm, shoulders, hips, bulk, head, low, scale, belly, feet, arms, stoop] = SHAPES[PLAIN[l.frame] ?? l.frame] ?? SHAPES.Even;
  const s = (k) => l[`build.${k}`] ?? 0;
  const curve = l.figure ? { Straight: 0, Soft: 0.5, Curved: 1 }[l.figure] : (s('curve') + 1) / 2;
  const [height, legs, wide, seat, solid] = ['height', 'legs', 'shoulders', 'hips', 'bulk'].map(s);
  return {
    leg: leg * (1 + 0.09 * legs + 0.02 * height), torso, arm: arm * (1 + 0.03 * legs), shoulders: shoulders * (1 + 0.15 * wide), hips: hips * (1 + 0.14 * seat + 0.05 * curve), head: head * (1 - 0.05 * height), low, bulk: bulk * (1 + 0.15 * solid),
    scale: scale * (1 + 0.085 * height), curve, belly: Math.min(1.2, Math.max(0, belly + 0.4 * Math.max(0, solid) * Math.max(belly, 0.25) - 0.3 * Math.max(0, -solid))), feet: feet + 0.012 * solid, arms: arms + 0.03 * solid, stoop: stoop + 0.03 * Math.max(0, height),
  };
}

// ------------------------------------------------------------ Standing, and whatever else one does

/**
 * Ways of standing: upper and lower arm and leg of the right and of the left side as directions, how the trunk leans (forward, to
 * the right, turned), how the head is held, how deep the knees are, and what the face does.
 */
const P = (o) => ({ drop: 0, lean: [0, 0, 0], shift: 0, head: [0, 0], mood: {}, ...o });
const DOWN = [[0.05, -1, 0.03], [0.02, -1, -0.05]];
export const POSES = {
  stand: P({ arms: [[[0.2, -0.97, -0.04], [0.04, -0.95, 0.26]], [[0.24, -0.96, -0.02], [0.02, -0.96, 0.22]]], legs: [[[0.03, -1, 0.05], [0.0, -1, -0.05]], [[0.13, -0.99, 0], [0.08, -1, -0.03]]], lean: [0, 0.02, 0], shift: 12 }),
  turn: P({ arms: [[[0.22, -0.96, -0.1], [0.06, -0.95, 0.2]], [[0.62, -0.7, 0.2], [-0.72, 0.5, 0.45]]], legs: [DOWN, [[0.16, -0.98, 0.06], [0.1, -0.99, -0.08]]], lean: [0, 0.05, 0.2], shift: 20, head: [-0.2, 0], mood: { smile: 0.4 } }),
  shout: P({ arms: [[[0.7, -0.66, 0.1], [0.18, 0.95, 0.3]], [[0.52, -0.84, -0.1], [0.1, -0.86, 0.46]]], legs: [[[0.2, -0.97, 0.08], [0.1, -0.99, -0.08]], [[0.24, -0.96, 0], [0.12, -0.99, -0.1]]], lean: [-0.08, 0, 0], drop: 10, head: [0, 0.1], mood: { open: 1, brow: -0.7 } }),
  walk: P({ arms: [[[0.14, -0.94, -0.32], [0.04, -0.98, 0.12]], [[0.14, -0.94, 0.3], [0, -0.8, 0.6]]], legs: [[[0.02, -0.92, 0.42], [0, -0.99, -0.06]], [[0.03, -0.95, -0.24], [0, -0.82, -0.58]]], lean: [0.05, 0, 0], drop: 14 }),
  fight: P({ arms: [[[0.36, -0.76, 0.52], [-0.34, -0.1, 0.93]], [[0.24, -0.8, 0.54], [-0.62, 0.02, 0.78]]], legs: [[[0.2, -0.88, 0.44], [0.08, -0.97, -0.2]], [[0.34, -0.9, -0.24], [0.2, -0.9, -0.4]]], lean: [0.1, 0, -0.35], drop: 60, head: [0.1, -0.04], mood: { brow: -0.6 } }),
  back: P({ arms: [[[0.2, -0.97, -0.04], [0.04, -0.98, 0.12]], [[0.24, -0.96, -0.02], [0.02, -0.98, 0.1]]], legs: [[[0.03, -1, 0.05], [0, -1, -0.05]], [[0.13, -0.99, 0], [0.08, -1, -0.03]]], shift: 12 }),
};
/** Between two of them. */
export function between(a, b, t) {
  const go = (x, y) => (Array.isArray(x) ? x.map((v, i) => go(v, y[i])) : typeof x === 'number' ? mix(x, y, t) : x);
  return { ...a, arms: go(a.arms, b.arms), legs: go(a.legs, b.legs), lean: go(a.lean, b.lean), head: go(a.head, b.head), drop: mix(a.drop, b.drop, t), shift: mix(a.shift, b.shift, t), rise: mix(a.rise ?? 0, b.rise ?? 0, t), mood: t < 0.5 ? a.mood : b.mood };
}
const unit = (v) => { const l = Math.hypot(...v) || 1; return v.map((x) => x / l); };
const add = (a, b, k = 1) => a.map((v, i) => v + b[i] * k);

/** Where every joint is. */
export function joints(b, pose) {
  const k = 1000 * b.scale;
  const ankle = 88;
  const m = (v) => v * k;
  const hip = (0.088 + 0.837 * b.leg) * k - pose.drop;
  const H = [pose.shift ?? 0, hip + m(0.03 * b.torso), 0];
  const [pitch, roll, twist] = pose.lean;
  const [sp, cp, sr, cr, st, ct] = [Math.sin(pitch + b.stoop * 0.8), Math.cos(pitch + b.stoop * 0.8), Math.sin(roll), Math.cos(roll), Math.sin(twist), Math.cos(twist)];
  /** From the trunk's own frame, measured from the hips, into the room. */
  const up = (x, y, z) => { const [x1, z1] = [x * ct + z * st, -x * st + z * ct]; const [y2, z2] = [y * cp - z1 * sp, y * sp + z1 * cp]; return [H[0] + x1 * cr + y2 * sr, H[1] + y2 * cr - x1 * sr, H[2] + z2]; };
  const t = b.torso;
  const J = { H, up, k, b, pose };
  J.spine = up(0, m(0.1 * t), 4);
  J.chest = up(0, m(0.27 * t), 2);
  J.neck = up(0, m(0.523 * t), -10);
  J.head = up(0, m(0.505 * t + 0.035 * Math.sqrt(b.head) * Math.min(1, t) - b.low * b.head + 0.128 * b.head), m(0.012 + 0.03 * b.stoop));
  J.side = [1, -1].map((s, i) => {
    const S = up(s * m(0.172 * b.shoulders), m(0.47 * t - 0.014), -4);
    const [a, f] = pose.arms[i].map((d) => unit([(d[0] + (d === pose.arms[i][0] ? b.arms : 0)) * s, d[1], d[2]]));
    const spin = ([x, y, z]) => [x * ct + z * st, y, -x * st + z * ct];
    const E = add(S, spin(a), m(0.275 * b.arm));
    const W = add(E, spin(f), m(0.255 * b.arm));
    const T = [H[0] + s * m(0.088 * b.hips), hip, 0];
    const [q, r] = pose.legs[i].map((d, j) => unit([(d[0] + (j ? 0 : b.feet)) * s, d[1], d[2]]));
    const K = add(T, q, (hip + pose.drop - m(0.088 + 0.412 * b.leg)) * 1);
    const A = add(K, r, m(0.412 * b.leg));
    return { s, S, E, W, grip: spin(f), T, K, A, toe: [A[0] + s * 14, A[1] - ankle * b.scale + 28, A[2] + m(0.15)] };
  });
  // Feet stay on the floor: whatever hangs lowest decides how high the rest is.
  const low = Math.min(...J.side.map((q) => q.A[1])) - ankle * b.scale - (pose.rise ?? 0);
  for (const v of [H, J.spine, J.chest, J.neck, J.head, ...J.side.flatMap((q) => [q.S, q.E, q.W, q.T, q.K, q.A, q.toe])]) v[1] -= low;
  const { up: lift } = J;
  J.up = (x, y, z) => { const p = lift(x, y, z); return p; };
  J.low = low;
  return J;
}

// ------------------------------------------------------------ Pieces

/** A limb, or a sleeve round one: `line` in the room, `r` how thick at every point of it. `open`: it ends in a hem, with 2 at both ends. */
function tube(line, r, to, open = false) {
  const p = line.map((q) => to(...q));
  const n = p.length;
  const [a, b] = [[], []];
  p.forEach((q, i) => {
    const [u, v] = [p[Math.max(0, i - 1)], p[Math.min(n - 1, i + 1)]];
    const l = Math.hypot(v[0] - u[0], v[1] - u[1]) || 1;
    const [nx, ny] = [-(v[1] - u[1]) / l, (v[0] - u[0]) / l];
    a.push([q[0] + nx * r[i], q[1] + ny * r[i]]);
    b.push([q[0] - nx * r[i], q[1] - ny * r[i]]);
  });
  const path = new Path2D();
  const side = (v) => { for (let i = 1; i < v.length - 1; i++) path.quadraticCurveTo(v[i][0], v[i][1], (v[i][0] + v[i + 1][0]) / 2, (v[i][1] + v[i + 1][1]) / 2); path.lineTo(...v.at(-1)); };
  const cap = (c, from, to2, k, flat) => { if (flat) return void path.lineTo(...to2); const w = Math.atan2(from[1] - c[1], from[0] - c[0]); path.arc(c[0], c[1], k, w, w + Math.PI, true); };
  path.moveTo(...a[0]);
  side(a);
  cap(p[n - 1], a[n - 1], b[n - 1], r[n - 1], open);
  side(b.toReversed());
  cap(p[0], b[0], a[0], r[0], open === 2);
  path.closePath();
  // The shade lies on whichever side is further to the right.
  const right = a.reduce((s, q, i) => s + q[0] - b[i][0], 0) > 0 ? a : b;
  const mid = p.map((q, i) => [mix(q[0], right[i][0], 0.3), mix(q[1], right[i][1], 0.3)]);
  const shade = poly([...mid, ...right.map((q, i) => [q[0] + (q[0] - p[i][0]) * 0.6 + 2, q[1] + (q[1] - p[i][1]) * 0.6]).reverse()]);
  return { path, shade, p, a, b, z: p[Math.floor(n / 2)][2] };
}
/** More points on the way, so that an elbow is a bend and not a corner. */
function way(...pts) {
  const out = [];
  for (let i = 0; i < pts.length - 1; i++) for (let j = 0; j < 6; j++) {
    const t = j / 6;
    const [a, b, c, d] = [pts[i - 1] ?? pts[i], pts[i], pts[i + 1], pts[i + 2] ?? pts[i + 1]];
    // Straight for the most part, and round where it turns.
    out.push(b.map((v, k) => { const l = mix(v, c[k], t); const q = v + 0.5 * t * (c[k] - a[k] + t * (2 * a[k] - 5 * v + 4 * c[k] - d[k] + t * (3 * (v - c[k]) + d[k] - a[k]))); return mix(l, q, 0.45); }));
  }
  out.push(pts.at(-1));
  return out;
}
const along = (r, n) => Array.from({ length: n }, (_, i) => { const f = (i / (n - 1)) * (r.length - 1); const k = Math.min(r.length - 2, Math.floor(f)); return mix(r[k], r[k + 1], f - k); });

/** The pen that draws one piece after the other, each with its line, its colour and its shade. */
function tailor(g, w) {
  const piece = (path, color, shade, { dark, line = 1 } = {}) => {
    g.lineJoin = 'round';
    g.strokeStyle = INK;
    g.lineWidth = w * 2 * line;
    if (line) g.stroke(path);
    g.fillStyle = color;
    g.fill(path);
    if (shade) {
      g.save();
      g.clip(path);
      g.fillStyle = dark ?? blend(color, '#1c1838', 0.3);
      g.fill(shade);
      g.restore();
    }
  };
  /** A seam or a fold. */
  const seam = (color, k, ...pts) => { g.strokeStyle = color; g.lineWidth = w * k; g.lineCap = g.lineJoin = 'round'; g.beginPath(); pts.forEach((q, i) => (i ? g.lineTo(q[0], q[1]) : g.moveTo(q[0], q[1]))); g.stroke(); };
  return { g, w, piece, seam };
}

// ------------------------------------------------------------ Clothes

/**
 * What can be worn, as numbers for the tailor. Colours are `a`, `b`, `c`: the three dyes; by day `a` is the one there is.
 * top: [colour, how loose, sleeve 0 none to 1, colour of the sleeve]; coat: [colour, length, flare, open]; legs: [colour, loose, how far down]; feet: [colour, height, sole]
 */
const NIGHT = {
  "Courier's cape": { top: ['b', 12, 1], legs: ['ink', 12, 1], feet: ['#5a3f2c', 0.62], belt: '#5a3f2c', cape: ['a', 0.62], strap: 'c', scarf: 'c' },
  "Debtor's coat": { top: ['b', 10, 1], legs: ['#4a4038', 13, 1], feet: ['#3c2c22', 0.4], belt: '#3c2c22', coat: ['a', 0.86, 1.1, 0.5], patches: 'c', collar: 'coat', neck: 'c' },
  "Gambler's waistcoat": { top: ['b', 15, 1], legs: ['ink', 10, 1], feet: ['#2a2430', 0.1], vest: ['a', 1], sash: 'c', collar: 'shirt', neck: 'c' },
  "Clerk's sleeves": { top: ['b', 12, 1], legs: ['a', 11, 1], feet: ['#2c2a33', 0.1], guards: 'ink', vest: ['a', 0.9], collar: 'shirt', neck: 'c' },
  "Warden's collar": { top: ['b', 10, 1], legs: ['ink', 11, 1], feet: ['#22202a', 0.8], coat: ['a', 1.05, 0.9, 0.12], collar: 'high', lining: 'c', belt: '#22202a', lamp: true },
  "Nobody's shirt": { top: ['a', 16, 0.9], legs: ['b', 13, 0.82], feet: null, tail: true, belt: 'c', collar: 'open' },
  'Layered robes': { top: ['b', 14, 1], legs: ['ink', 8, 1], feet: ['#5a3f2c', 0.1], robe: ['a', 1.52, 1.25], wide: 'a', under: 'b', sash: 'c', collar: 'cross' },
  'Half plate': { top: ['a', 13, 1], legs: ['b', 11, 1], feet: ['steel', 0.78], plate: true, skirt: ['a', 0.42], belt: '#4a3626', scarf: 'c', gloves: '#4a3626' },
  'Light leathers': { top: ['b', 9, 1], legs: ['ink', 9, 1], feet: ['a', 0.82], vest: ['a', 1.12], strap: '#3a2a20', belt: '#3a2a20', gloves: 'a', scarf: 'c', laces: true },
  'Desert wraps': { top: ['b', 14, 1], legs: ['b', 22, 0.86], feet: ['#6b4f38', 0.36], sash: 'c', shawl: 'a', bands: 'a' },
};
const DAY = {
  'Shirt and loose tie': { top: ['white', 14, 1], collar: 'shirt', neck: 'a' },
  Cardigan: { top: ['#eceae4', 10, 1], coat: ['a', 0.24, 1, 0.42], collar: 'shirt', wool: true },
  Blazer: { top: ['white', 10, 1], coat: ['a', 0.27, 1, 0.34], collar: 'lapel', neck: 'a2' },
  'Polo shirt': { top: ['a', 14, 0.34], collar: 'polo' },
  Turtleneck: { top: ['a', 13, 1], collar: 'roll' },
  'Hoodie and jacket': { top: ['#c9ccd2', 15, 1], coat: ['a', 0.2, 1.05, 0.46], collar: 'hood' },
};

/** What somebody has on, with its colours filled in. */
export function clothesOf(l) {
  const day = DAY[l.outfit];
  const c = day ?? NIGHT[l.outfit] ?? NIGHT["Nobody's shirt"];
  const dye = (k) => l[k]?.[1] ?? '#5a6272';
  const colors = day
    ? { a: dye('dye'), a2: blend(dye('dye'), '#e8c25a', 0.4), white: '#f3f1ec', ink: '#2c3140' }
    : { a: dye('dye.a'), b: dye('dye.b'), c: dye('dye.c'), ink: blend(dye('dye.a'), '#1a1c28', 0.72), white: '#f3f1ec', steel: '#aeb8c6' };
  const of = (k) => (k ? (colors[k] ?? k) : k);
  const bottoms = day && { legs: ['#3b4150', 12, 1], skirt: l.bottoms === 'Skirt' ? ['#3b4150', 0.52] : null, feet: l.shoes === 'Trainers' ? ['#eef0f2', 0.1, 'trainer'] : ['#3a2a22', 0.06], bare: l.bottoms === 'Skirt', lanyard: true };
  return { ...c, ...bottoms, day: !!day, of };
}

/**
 * All of it but the head. `head(g)` draws that where it belongs, `behind(g)` what hangs behind the neck. `hold` is what is in the
 * hands: a function that gets the joints and draws, before or after the arms.
 */
export function body(g, l, { to, pose = POSES.stand, w = 2, head, behind, hold }) {
  const b = frameOf(l);
  const J = joints(b, pose);
  // Whoever holds something knows better where the hands go.
  pose.fix?.(J);
  const c = clothesOf(l);
  const { of } = c;
  const [, skin, dim] = l.skin;
  const { piece, seam } = tailor(g, w);
  const k = J.k;
  const m = (v) => v * k;
  const bulk = b.bulk;
  const root = Math.sqrt(bulk);
  const rear = Math.cos(to.turn) < 0;
  const up = (x, y, z) => { const p = J.up(m(x), m(y * b.torso), m(z)); p[1] -= J.low; return p; };
  const at = (...p) => to(...p);
  const flesh = { dark: blend(skin, dim, 0.62) };
  const fold = (color) => blend(color, INK, 0.55);

  // ---- The trunk as rings: height over the hips, half width, half depth
  const [hw, waist, chest] = [0.136 * Math.max(b.hips, bulk * 0.92), mix(0.116, 0.104, b.curve) * bulk, mix(0.15, 0.158, b.curve) * b.shoulders * root];
  const belly = b.belly;
  const RING = [[-0.12, hw * 0.98, 0.1 * bulk], [-0.045, hw, 0.104 * bulk], [0.04, mix(hw, waist, 0.45), 0.096 * bulk + 0.03 * belly], [0.12, waist * (1 + 0.16 * belly), 0.088 * bulk + 0.06 * belly], [0.21, mix(waist, chest, 0.55) * (1 + 0.06 * belly), 0.098 * bulk + 0.03 * belly], [0.31, chest, 0.106 * bulk + 0.016 * b.curve], [0.4, chest * 1.02, 0.1 * bulk + 0.01 * b.curve], [0.45, 0.172 * b.shoulders * 1.02, 0.08 * bulk], [0.482, 0.172 * b.shoulders * 0.84, 0.066 * bulk], [0.508, 0.172 * b.shoulders * 0.56, 0.058 * bulk], [0.53, 0.054 * root, 0.05]];
  /** The outline of the trunk between two heights, `loose` mm away from the skin. `flare(y)` widens it. */
  const trunk = (from, upto, loose, flare = () => 1) => {
    const [a, z, mid] = [[], [], []];
    const [ct, st] = [Math.abs(Math.cos(to.turn - pose.lean[2])), Math.abs(Math.sin(to.turn - pose.lean[2]))];
    const n = 18;
    for (let i = 0; i <= n; i++) {
      const y = mix(from, upto, i / n);
      const j = Math.min(RING.length - 2, Math.max(0, RING.findIndex((r) => r[0] > y) - 1));
      const t = Math.min(1, Math.max(0, (y - RING[j][0]) / (RING[j + 1][0] - RING[j][0])));
      const wide = (mix(RING[j][1], RING[j + 1][1], t) + loose / k) * flare(y);
      const deep = (mix(RING[j][2], RING[j + 1][2], t) + loose / k) * flare(y);
      const half = Math.hypot(wide * ct, deep * st) * k;
      const p = at(...up(0, y, 0));
      const q = at(...up(0.1, y, 0));
      const lean = (q[1] - p[1]) / (Math.abs(q[0] - p[0]) + 1);
      a.push([p[0] - half, p[1] - (q[0] < p[0] ? -1 : 1) * lean * half * ct * 0.8]);
      z.push([p[0] + half, p[1] + (q[0] < p[0] ? -1 : 1) * lean * half * ct * 0.8]);
      mid.push(p);
    }
    const path = round([...a, ...z.toReversed()]);
    const shade = poly([...z.map((q, i) => [mix(mid[i][0], q[0], 0.42), q[1]]), ...z.map((q) => [q[0] + 40, q[1]]).reverse()]);
    return { path, shade, a, z, mid };
  };

  const sleeve = (i, loose, upto = 1, cuff = 0) => {
    const { S, E, W } = J.side[i];
    const line = way(add(S, [-J.side[i].s * m(0.012), m(0.002), 0]), E, W);
    const n = Math.max(3, Math.round(line.length * upto));
    const r = along([0.054 * bulk, 0.05 * bulk, 0.045 * bulk, 0.043 * bulk, 0.034 * bulk], line.length).map((v, j) => v * k + loose + cuff * ease(0.5, 1, j / line.length));
    return tube(line.slice(0, n), r.slice(0, n), to, true);
  };
  const leg = (i, loose, upto = 1) => {
    const { T, K, A } = J.side[i];
    const line = way(add(T, [-J.side[i].s * m(0.012), m(0.004), 0]), K, A);
    const n = Math.round(line.length * upto);
    const r = along([0.082 * bulk, 0.074 * bulk, 0.058 * bulk, 0.056 * bulk, 0.038 * bulk], line.length).map((v, j) => v * k + loose * mix(1, 0.6, j / line.length));
    return tube(line.slice(0, n), r.slice(0, n), to, true);
  };
  const foot = (i) => {
    const { A, toe } = J.side[i];
    const [color, high, kind] = c.feet ?? [skin, 0];
    const col = of(color);
    const dark = c.feet ? undefined : flesh.dark;
    if (high > 0.2) {
      const { K } = J.side[i];
      const line = way(A, add(A, add(K, A, -1), high)).reverse();
      const t = tube(line, along([0.062 * bulk, 0.058 * bulk, 0.046 * bulk], line.length).map((v) => v * k + 9), to, 2);
      piece(t.path, col, t.shade);
      const [p, q] = [t.a[0], t.b[0]];
      seam(blend(col, '#ffffff', 0.3), 2.2, [mix(p[0], q[0], 0.06), p[1] + 7], [mix(p[0], q[0], 0.94), q[1] + 7]);
    }
    const heel = [A[0], A[1] - m(0.05), A[2] - m(0.03)];
    const t = tube(way(add(A, [0, -m(0.028), 0]), [mix(A[0], toe[0], 0.45), A[1] - m(0.046), mix(A[2], toe[2], 0.5)], toe), along([0.04, 0.041, 0.04, 0.034], 13).map((v) => v * root * k + (c.feet ? 5 : 0)), to);
    piece(t.path, col, t.shade, { dark });
    if (c.feet) {
      const [x0, x1] = [Math.min(...t.a.map((q) => q[0]), ...t.b.map((q) => q[0])), Math.max(...t.a.map((q) => q[0]), ...t.b.map((q) => q[0]))];
      const y = Math.max(at(...heel)[1], at(...toe)[1]) + m(0.03);
      const sole = new Path2D();
      sole.roundRect(x0 + 1, y - m(0.016), x1 - x0 - 2, m(0.02), m(0.008));
      piece(sole, kind === 'trainer' ? '#fbfbfb' : blend(col, '#0c0a10', 0.55), null, { line: 0.7 });
    }
  };
  const hand = (i, fist) => {
    const { W, grip, s } = J.side[i];
    const glove = c.gloves ? of(c.gloves) : null;
    const col = glove ?? skin;
    const d = unit(grip);
    const reach = m(fist ? 0.062 : 0.115) * root;
    const t = tube(way(add(W, d, -m(0.01)), add(W, d, reach * 0.5), add(W, d, reach)), along(fist ? [0.03, 0.042, 0.036] : [0.028, 0.041, 0.034, 0.018], 13).map((v) => v * root * k), to);
    const p = at(...add(W, d, m(0.03)));
    const thumb = tube([add(W, d, m(0.012)), add(add(W, d, m(0.052)), [-s * m(0.012), 0, m(0.034)])], [m(0.014), m(0.0115)], to);
    piece(t.path, col, t.shade, glove ? {} : flesh);
    if (!fist) piece(thumb.path, col, null, { line: 0.7 });
    else for (const u of [0.35, 0.55, 0.75]) { const q = at(...add(W, d, reach * u)); seam(blend(col, INK, 0.45), 0.7, [q[0] - m(0.012), q[1] + 2], [q[0] + m(0.012), q[1] - 2]); }
    if (glove) { const q = tube([add(W, d, -m(0.035)), add(W, d, m(0.005))], [m(0.045) * root, m(0.04) * root], to, 2); piece(q.path, col, q.shade); }
    return p;
  };

  // ------------------------------------------------ What hangs behind
  const hipLine = (y, f) => { const t = trunk(y, y + 0.01, f); return [t.a[0], t.z[0]]; };
  /** Cloth that falls from the hips to `far` (in leg lengths), as wide as `flare` says. */
  const skirtOf = (far, flare, loose, top = -0.02) => {
    const [a, z] = hipLine(top, loose);
    const knee = J.side.map((q) => at(...[0, 1, 2].map((i) => mix(q.T[i], far > 0.55 ? q.A[i] : q.K[i], far > 0.55 ? far : Math.min(1, far * 1.9)))));
    const y = Math.max(...knee.map((q) => q[1])) + (far > 0.55 ? 0 : 0);
    const [x0, x1] = [Math.min(...knee.map((q) => q[0])), Math.max(...knee.map((q) => q[0]))];
    const out = m(0.09) * flare * (0.6 + far * 0.55) + loose;
    return { a, z, l: [Math.min(a[0] - 4, x0 - out), y], r: [Math.max(z[0] + 4, x1 + out), y] };
  };
  const drape = (q, wave = 5) => {
    const p = new Path2D();
    p.moveTo(q.a[0], q.a[1]);
    p.bezierCurveTo(q.a[0] - 4, mix(q.a[1], q.l[1], 0.35), q.l[0], mix(q.a[1], q.l[1], 0.6), q.l[0], q.l[1]);
    for (let i = 1; i <= wave; i++) p.quadraticCurveTo(mix(q.l[0], q.r[0], (i - 0.5) / wave), q.l[1] + (i % 2 ? 9 : -2), mix(q.l[0], q.r[0], i / wave), q.l[1] + (i === wave ? 0 : 3));
    p.bezierCurveTo(q.r[0], mix(q.z[1], q.r[1], 0.6), q.z[0] + 4, mix(q.z[1], q.r[1], 0.35), q.z[0], q.z[1]);
    p.closePath();
    const x = (t) => mix(q.a[0], q.z[0], t);
    const X = (t) => mix(q.l[0], q.r[0], t);
    const shade = poly([[x(0.7), q.a[1]], [X(0.68), q.l[1] + 20], [X(1.2), q.l[1] + 20], [x(1.4), q.a[1]]]);
    return { path: p, shade, folds: (t) => [[x(t), mix(q.a[1], q.l[1], 0.3)], [X(t), q.l[1] - 3]] };
  };

  if (c.coat && c.coat[1] > 0.5 && !rear) {
    const [col, far, flare] = c.coat;
    const d = drape(skirtOf(far * 0.96, flare, 18));
    piece(d.path, blend(of(col), '#0c0a18', 0.5), null);
  }
  const caped = c.cape && [of(c.cape[0]), c.cape[1]];
  if (caped && !rear) {
    const [p, q, y] = [at(...J.side[0].S), at(...J.side[1].S), at(...up(0, mix(0.4, -0.35, caped[1]), 0))[1]];
    const [x0, x1] = [Math.min(p[0], q[0]) - m(0.09), Math.max(p[0], q[0]) + m(0.09)];
    const s = new Path2D();
    s.moveTo(x0 + m(0.06), p[1] - m(0.03));
    s.quadraticCurveTo(x0 - m(0.03), mix(p[1], y, 0.5), x0 - m(0.05), y);
    s.lineTo(x1 + m(0.05), y);
    s.quadraticCurveTo(x1 + m(0.03), mix(q[1], y, 0.5), x1 - m(0.06), q[1] - m(0.03));
    s.closePath();
    piece(s, blend(caped[0], '#0c0a18', 0.5), null);
  }
  hold?.('behind', J, { ...tailor(g, w), to });
  if (!rear) behind?.(g, J);

  // ------------------------------------------------ Legs, further one first
  const order = [0, 1].sort((i, j) => at(...J.side[i].K)[2] - at(...J.side[j].K)[2]);
  const far = [0, 1].sort((i, j) => at(...J.side[i].E)[2] - at(...J.side[j].E)[2]);
  const armBehind = (i) => at(...J.side[i].E)[2] < -m(0.05) && at(...J.side[i].W)[2] < -m(0.02);
  const [legCol, legLoose, legTo] = c.legs;
  const arm = (i) => {
    const naked = tubeOf(i);
    const [col, loose, upto] = c.top;
    if (upto < 0.97 || c.top[3]) piece(naked.path, skin, naked.shade, flesh);
    const fist = !!pose.grips || pose === POSES.fight || pose === POSES.shout;
    hand(i, fist);
    if (upto > 0) { const s = sleeve(i, loose * 0.7, upto, c.wide ? 0 : loose * 0.3); piece(s.path, of(col), s.shade); cuffLine(s, of(col)); if (!c.coat && !c.vest && !c.plate) sewn(i, of(col)); }
    if (c.guards) { const { E, W } = J.side[i]; const s = tube(way(add(E, add(W, E, -1), 0.12), add(E, add(W, E, -1), 0.96)), along([0.05 * bulk, 0.046 * bulk], 7).map((v) => v * k + 7), to, 2); piece(s.path, of(c.guards), s.shade); }
    if (c.bands) { const { E, W } = J.side[i]; const s = tube(way(add(E, add(W, E, -1), 0.3), add(E, add(W, E, -1), 1)), along([0.046 * bulk, 0.038 * bulk], 7).map((v) => v * k + 6), to, 2); piece(s.path, of(c.bands), s.shade); for (const t of [1, 3, 5]) seam(fold(of(c.bands)), 0.9, s.a[t], s.b[Math.min(6, t + 1)]); }
    if (c.coat) { const s = sleeve(i, c.top[1] * 0.7 + 7, 0.985, 8); piece(s.path, of(c.coat[0]), s.shade); cuffLine(s, of(c.coat[0])); sewn(i, of(c.coat[0])); if (c.patches && i === 0) { const q = s.p[6]; const e = new Path2D(); e.ellipse(q[0], q[1], m(0.032), m(0.042), 0, 0, 7); piece(e, of(c.patches), null, { line: 0.6 }); } }
    if (c.wide) {
      // Sleeves one could keep a cat in.
      const { S, E, W } = J.side[i];
      const line = way(add(S, [0, m(0.012), 0]), E, add(E, add(W, E, -1), 0.92));
      const s = tube(line, along([0.054, 0.06, 0.072, 0.105, 0.135], line.length).map((v) => v * k), to, true);
      piece(s.path, of(c.wide), s.shade);
      sewn(i, of(c.wide));
      seam(of(c.under), 5, s.a.at(-1), s.b.at(-1));
    }
    if (c.plate && i === 0) { const [x, y] = at(...add(J.side[i].S, [m(0.01), m(0.02), 0])); for (const [r, dy] of [[0.082, 0.045], [0.088, 0.02], [0.092, -0.006]]) { const e = new Path2D(); e.ellipse(x, y + m(dy), m(r), m(r * 0.62), 0, Math.PI, 0); e.closePath(); piece(e, '#aeb8c6', poly([[x + m(0.02), y - 200], [x + 200, y - 200], [x + 200, y + 200], [x + m(0.02), y + 200]])); } }
  };
  const tubeOf = (i) => { const { S, E, W } = J.side[i]; const line = way(S, E, W); return tube(line, along([0.048 * bulk, 0.044 * bulk, 0.04 * bulk, 0.038 * bulk, 0.028 * bulk], line.length).map((v) => v * k), to); };
  /** Hides the line where a sleeve begins. */
  const sewn = (i, col) => { const { S, s } = J.side[i]; const [x, y] = at(...add(S, [-s * m(0.05), m(0.012), 0])); g.fillStyle = col; g.beginPath(); g.ellipse(x, y, m(0.04), m(0.044), 0, 0, 7); g.fill(); };
  const cuffLine = (s, col) => { const [p, q] = [s.a.at(-2), s.b.at(-2)]; seam(fold(col), 1, p, q); };

  far.filter(armBehind).forEach(arm);
  const bared = c.bare || !c.feet || legTo < 0.97;
  if (bared) for (const i of order) { const t = leg(i, c.bare ? 2 : 0); piece(t.path, skin, t.shade, flesh); if (c.bare) { g.globalAlpha = 0.86; piece(t.path, '#4a4654', t.shade, { line: 0 }); g.globalAlpha = 1; } }
  if (!c.bare) {
    // Trousers are one thing: a line round all of them, and then only the one between the legs.
    const col = of(legCol);
    const both = order.map((i) => leg(i, legLoose, legTo));
    const seat = trunk(-0.14, 0.05, legLoose * 0.8);
    for (const t of [...both, seat]) { g.strokeStyle = INK; g.lineJoin = 'round'; g.lineWidth = w * 2; g.stroke(t.path); }
    for (const t of [...both, seat]) piece(t.path, col, t.shade, { line: t === seat ? 0 : 0.45 });
    for (const t of both) seam(fold(col), 0.9, [t.a[6][0], t.p[6][1] + 4], [mix(t.a[6][0], t.b[6][0], 0.42), t.p[6][1] + 11]);
  }
  for (const i of order) {
    foot(i);
    if (c.plate) { const { K } = J.side[i]; const [x, y] = at(...add(K, [0, m(0.01), m(0.05)])); const e = new Path2D(); e.moveTo(x - m(0.055), y - m(0.03)); e.lineTo(x, y - m(0.06)); e.lineTo(x + m(0.055), y - m(0.03)); e.lineTo(x + m(0.04), y + m(0.05)); e.lineTo(x, y + m(0.075)); e.lineTo(x - m(0.04), y + m(0.05)); e.closePath(); piece(e, '#aeb8c6', poly([[x + m(0.01), y - 200], [x + 200, y - 200], [x + 200, y + 200], [x + m(0.01), y + 200]])); }
  }

  // ------------------------------------------------ The trunk
  if (c.skirt) { const d = drape(skirtOf(c.skirt[1], c.day ? 0.5 : 1, 10, 0.03), c.day ? 3 : 7); const col = of(c.skirt[0]); piece(d.path, col, d.shade); for (const t of c.day ? [0.3] : [0.22, 0.45, 0.7]) seam(fold(col), 1, ...d.folds(t)); }
  const neckLine = () => at(...up(0, 0.508, -0.006));
  // The neck, in the shade of the chin.
  const hs = b.head;
  const neckTube = tube([up(0, 0.44, -0.004), J.neck, [J.head[0], J.head[1] - m(0.05 * hs), J.head[2] - m(0.02)]], [0.062 * root * k, 0.053 * root * k, 0.048 * root * k], to, 2);
  const drawNeck = () => {
    piece(neckTube.path, skin, null);
    g.save();
    g.clip(neckTube.path);
    g.fillStyle = blend(skin, dim, 0.7);
    const [x, y] = at(...J.head);
    const r = m(0.09 * hs);
    const p = new Path2D();
    p.ellipse(x - m(0.012), y + m(0.092 * hs), r, m(0.062 * hs), 0, 0, 7);
    g.fill(p);
    g.restore();
  };
  if (!rear) drawNeck();
  const [topCol, topLoose] = c.top;
  const shirt = trunk(c.tail ? -0.13 : -0.03, 0.524, topLoose, c.tail ? (y) => 1 + 0.12 * ease(0, -0.13, y) : undefined);
  piece(shirt.path, of(topCol), shirt.shade);
  if (!c.day || c.top[2] === 1) for (const [t, u, y0, y1] of [[0.2, 0.3, 5, 3], [0.84, 0.7, 6, 3]]) seam(fold(of(topCol)), 0.8, [mix(shirt.a[y0][0], shirt.z[y0][0], t), shirt.mid[y0][1]], [mix(shirt.a[y1][0], shirt.z[y1][0], u), shirt.mid[y1][1]]);
  const X = (i, t, s = shirt) => [mix(s.a[i][0], s.z[i][0], t), mix(s.a[i][1], s.z[i][1], t)];
  // Which way the front looks: 0 is the middle, seen from here.
  const face = 0.5 - Math.sin(to.turn - pose.lean[2]) * 0.42;
  if (c.vest && !rear) {
    const [col, far2] = c.vest;
    const v = trunk(-0.03 - 0.06 * (far2 - 0.8), 0.49, topLoose + 6);
    const cut2 = new Path2D(v.path);
    piece(cut2, of(col), v.shade);
    // It is open at the throat.
    const n = v.mid.length - 1;
    const open = poly([X(n, face - 0.2, v), X(Math.round(n * 0.52), face, v), X(n, face + 0.2, v), [X(n, face + 0.2, v)[0], X(n, face, v)[1] - 60], [X(n, face - 0.2, v)[0], X(n, face, v)[1] - 60]]);
    g.save(); g.clip(v.path); piece(open, of(topCol), null); g.restore();
    seam(INK, 1, X(Math.round(n * 0.52), face, v), X(0, face, v));
    for (const t of [0.1, 0.24, 0.38]) { const q = X(Math.round(n * t), face, v); g.fillStyle = c.laces ? of('c') : '#e8c25a'; g.beginPath(); g.arc(q[0] + 7, q[1], m(0.008), 0, 7); g.fill(); }
  }
  if (c.plate) { const v = trunk(0.1, 0.49, topLoose + 10); piece(v.path, '#b6c0ce', v.shade, { dark: '#7d8aa0' }); const n = v.mid.length - 1; seam('#5f6b80', 1.2, X(n - 2, face, v), X(0, face, v)); seam('#eef3fa', 2.4, X(n - 5, face - 0.26, v), X(Math.round(n * 0.4), face - 0.3, v)); }
  if (c.strap && !rear) { const n = shirt.mid.length - 1; const p = [X(n, face + 0.34), X(Math.round(n * 0.5), face), X(1, face - 0.34)]; seam(INK, 12, ...p); seam(of(c.strap), 8.5, ...p); }
  if (c.belt && !c.robe) { const v = trunk(-0.012, 0.03, topLoose + 7); piece(v.path, of(c.belt), v.shade); const q = X(9, face, v); const e = new Path2D(); e.rect(q[0] - m(0.022), q[1] - m(0.017), m(0.044), m(0.036)); if (!rear) piece(e, '#d9b04a', null, { line: 0.7 }); }
  if (c.robe) {
    const [col, far2, flare] = c.robe;
    const d = drape(skirtOf(far2 * 0.6, flare, 14, 0.05), 6);
    piece(d.path, of(col), d.shade);
    if (!rear) { const [p, q] = d.folds(0.5); const u = d.folds(0.62); piece(poly([p, q, u[1]]), of(c.under), null, { line: 0.8 }); }
    for (const t of [0.2, 0.36, 0.78]) seam(fold(of(col)), 1, ...d.folds(t));
    const v = trunk(0.02, 0.518, topLoose + 6);
    piece(v.path, of(col), v.shade);
    if (!rear) { const n = v.mid.length - 1; piece(poly([X(n, face - 0.16, v), X(3, face + 0.24, v), X(n, face + 0.16, v)]), of(c.under), null, { line: 0.8 }); piece(poly([X(n, face - 0.09, v), X(9, face + 0.1, v), X(n, face + 0.13, v)]), skin, null, { line: 0.6 }); }
  }
  if (c.sash) { const v = trunk(-0.02, 0.075, topLoose + 9); piece(v.path, of(c.sash), v.shade); seam(fold(of(c.sash)), 0.9, X(6, 0.02, v), X(9, 0.96, v)); if (!rear) { const q = X(6, face + 0.3, v); piece(poly([[q[0] - 9, q[1]], [q[0] - 20, q[1] + m(0.2)], [q[0] + 4, q[1] + m(0.225)], [q[0] + 12, q[1]]]), of(c.sash), null); } }
  if (c.coat) {
    const [col, far2, flare, open] = c.coat;
    const color = of(col);
    const loose = topLoose + 11;
    const long = far2 > 0.5;
    const v = trunk(long ? -0.04 : 0.05 - far2 * 0.75, 0.512, loose);
    if (rear) {
      piece(v.path, color, v.shade);
      if (long) { const d = drape(skirtOf(far2, flare, 18), 5); piece(d.path, color, d.shade); seam(INK, 1, ...d.folds(0.5)); }
    } else {
      // Two halves that hang on either side of what is under them.
      const n = v.mid.length - 1;
      const inner = (s, i) => X(i, face + s * (open * 0.5) * mix(1, 0.62, i / n) * (i > n - 3 ? 0.8 : 1), v);
      const d = long ? skirtOf(far2, flare, 18) : null;
      for (const s of [-1, 1]) {
        const edge = s < 0 ? v.a : v.z;
        const pts = [...edge];
        const back2 = Array.from({ length: n + 1 }, (_, i) => inner(s, n - i));
        const p = new Path2D();
        p.moveTo(...pts[0]);
        pts.forEach((q) => p.lineTo(...q));
        back2.forEach((q) => p.lineTo(...q));
        if (d) { const [foot2, hem] = [s < 0 ? d.l : d.r, [mix(d.l[0], d.r[0], 0.5 + s * open * 0.42), d.l[1] + 5]]; p.quadraticCurveTo(mix(inner(s, 0)[0], hem[0], 0.5), mix(inner(s, 0)[1], hem[1], 0.5), ...hem); p.quadraticCurveTo(mix(hem[0], foot2[0], 0.5), hem[1] + 8, ...foot2); p.quadraticCurveTo(foot2[0], mix(pts[0][1], foot2[1], 0.5), ...pts[0]); }
        p.closePath();
        const shade = s > 0 ? poly([[mix(inner(s, 0)[0], v.z[0][0], 0.4), v.z[n][1] - 20], [mix(inner(s, 0)[0], d ? d.r[0] : v.z[0][0], 0.4), 40], [900, 40], [900, v.z[n][1] - 20]]) : poly([inner(s, n), inner(s, 0), d ? [mix(d.l[0], d.r[0], 0.5 + s * open * 0.42), d.l[1] + 5] : inner(s, 0), [inner(s, 0)[0] - 9, inner(s, 0)[1]], [inner(s, n)[0] - 9, inner(s, n)[1]]]);
        piece(p, color, shade);
        if (d) seam(fold(color), 1, [mix(edge[0][0], inner(s, 0)[0], 0.4), edge[1][1] + 30], [mix(s < 0 ? d.l[0] : d.r[0], mix(d.l[0], d.r[0], 0.5), 0.4), d.l[1] - 6]);
      }
      if (c.wool) for (const t of [0.12, 0.3, 0.48]) { const q = inner(-1, Math.round(n * t)); g.fillStyle = '#e9dcc0'; g.beginPath(); g.arc(q[0] - 7, q[1], m(0.009), 0, 7); g.fill(); }
      if (c.lamp) { const v2 = trunk(-0.012, 0.03, loose + 5); piece(v2.path, of(c.belt), v2.shade); const q = X(9, face + 0.42, v2); const e = new Path2D(); e.rect(q[0] - m(0.028), q[1] + m(0.03), m(0.056), m(0.082)); piece(e, '#ffcf6a', null); seam(INK, 1, [q[0], q[1] + m(0.03)], [q[0], q[1] + m(0.112)]); }
    }
  }
  if (rear) drawNeck();
  far.filter((i) => !armBehind(i)).forEach(arm);
  hold?.('front', J, { ...tailor(g, w), to });

  // ------------------------------------------------ Round the neck
  const [nx, ny] = neckLine();
  const N = (x, y) => [nx + m(x), ny + m(y)];
  const mid = (face - 0.5) * m(0.22);
  const M = (x, y) => [nx + m(x) + mid * ease(-0.02, 0.1, y), ny + m(y)];
  if (caped) {
    const col = caped[0];
    const [p, q, y] = [at(...J.side[0].S), at(...J.side[1].S), at(...up(0, mix(0.42, 0.02, caped[1]), 0))[1]];
    const [x0, x1] = [Math.min(p[0], q[0]) - m(0.085), Math.max(p[0], q[0]) + m(0.085)];
    const s = new Path2D();
    s.moveTo(...N(-0.07, 0.0));
    s.bezierCurveTo(x0 + m(0.04), ny + m(0.02), x0, mix(ny, y, 0.45), x0 - m(0.03), y);
    for (let i = 1; i <= 6; i++) s.quadraticCurveTo(mix(x0 - m(0.03), x1 + m(0.03), (i - 0.5) / 6), y + (i % 2 ? 12 : -2), mix(x0 - m(0.03), x1 + m(0.03), i / 6), y + 2);
    s.bezierCurveTo(x1, mix(ny, y, 0.45), x1 - m(0.04), ny + m(0.02), ...N(0.07, 0.0));
    s.closePath();
    piece(s, col, poly([[nx + m(0.05), ny], [nx + m(0.12), y + 30], [x1 + 90, y + 30], [x1 + 90, ny]]));
    for (const t of [0.24, 0.5, 0.8]) seam(fold(col), 1, [mix(x0, x1, mix(0.5, t, 0.5)), mix(ny, y, 0.45)], [mix(x0 - m(0.03), x1 + m(0.03), t), y - 2]);
    if (!rear) { const e = new Path2D(); e.arc(...M(0, 0.055), m(0.017), 0, 7); piece(e, '#e8c25a', null, { line: 0.8 }); }
  }
  const lap = (col, ...pts) => piece(poly(pts.map((q) => M(...q))), col, null, { line: 0.9 });
  const tie = (col) => { if (rear) return; const p = [M(-0.016, 0.03), M(0.016, 0.03), M(0.011, 0.058), M(0.028, 0.26), M(0.004, 0.3), M(-0.022, 0.262), M(-0.011, 0.058)]; piece(poly(p), col, poly([M(0.004, 0.02), M(0.008, 0.32), M(0.1, 0.32), M(0.1, 0.02)]), { line: 0.8 }); };
  const kind = c.collar;
  if (kind === 'shirt' || kind === 'lapel') {
    const col = of(topCol);
    if (!rear) piece(poly([M(-0.05, -0.022), M(0, 0.05), M(0.05, -0.022)]), skin, null, { line: 0 });
    if (c.neck) tie(of(c.neck));
    if (kind === 'lapel') for (const s of [-1, 1]) lap(blend(of(c.coat[0]), '#ffffff', 0.07), [s * 0.058, -0.03], [s * 0.098, 0.06], [s * 0.062, 0.085], [s * 0.075, 0.105], [s * 0.016, 0.19], [s * 0.03, 0.05]);
    if (!rear) for (const s of [-1, 1]) lap(blend(col, '#ffffff', 0.35), [s * 0.062, -0.034], [s * 0.074, 0.03], [s * 0.042, 0.066], [s * 0.004, 0.026], [s * 0.03, -0.006]);
    else piece(poly([N(-0.066, -0.03), N(0.066, -0.03), N(0.078, 0.022), N(-0.078, 0.022)]), blend(col, '#ffffff', 0.35), null);
  } else if (kind === 'polo') {
    if (!rear) { piece(poly([M(-0.05, -0.02), M(0, 0.1), M(0.05, -0.02)]), skin, null, { line: 0.6 }); for (const s of [-1, 1]) lap(blend(of(topCol), '#ffffff', 0.12), [s * 0.064, -0.03], [s * 0.08, 0.03], [s * 0.05, 0.06], [s * 0.012, 0.04], [s * 0.03, -0.004]); }
  } else if (kind === 'open') {
    if (!rear) { piece(poly([M(-0.066, -0.018), M(-0.01, 0.13), M(0.012, 0.125), M(0.066, -0.018)]), skin, poly([M(-0.07, -0.05), M(-0.05, 0.02), M(0.05, 0.03), M(0.08, -0.05)]), { line: 0.9, dark: flesh.dark }); }
  } else if (kind === 'roll') {
    const v = tube([N(0, 0.03), N(0, -0.05)].map((q) => q), [m(0.074) * root, m(0.066) * root], (x, y) => [x, y, 0], 2);
    piece(v.path, of(topCol), v.shade);
    seam(fold(of(topCol)), 0.9, N(-0.06, -0.012), N(0.056, -0.008));
  } else if (kind === 'hood') {
    const p = new Path2D();
    p.moveTo(...N(-0.075, -0.05)); p.quadraticCurveTo(...N(-0.13, 0.0), ...N(-0.1, 0.05)); p.quadraticCurveTo(...N(-0.04, 0.05), ...M(0, 0.1)); p.quadraticCurveTo(...N(0.04, 0.05), ...N(0.1, 0.05)); p.quadraticCurveTo(...N(0.13, 0.0), ...N(0.075, -0.05)); p.quadraticCurveTo(...N(0.04, 0.03), ...M(0, 0.035)); p.quadraticCurveTo(...N(-0.04, 0.03), ...N(-0.075, -0.05)); p.closePath();
    piece(p, of(topCol), null);
    if (!rear) for (const s of [-1, 1]) seam('#f4f4f4', 2.6, M(s * 0.026, 0.08), M(s * 0.03, 0.19));
  } else if (kind === 'coat') {
    if (!rear) piece(poly([M(-0.05, -0.02), M(0, 0.07), M(0.05, -0.02)]), skin, null, { line: 0 });
    if (c.neck && !rear) lap(of(c.neck), [-0.056, -0.034], [-0.02, 0.05], [-0.04, 0.13], [0.03, 0.15], [0.022, 0.05], [0.058, -0.034], [0, 0.0]);
    for (const s of [-1, 1]) lap(blend(of(c.coat[0]), '#ffffff', 0.08), [s * 0.052, -0.05], [s * 0.112, 0.035], [s * 0.08, 0.11], [s * 0.034, 0.16], [s * 0.044, 0.05]);
  } else if (kind === 'high') {
    // It hides whoever does not want to be asked.
    const col = of(c.coat[0]);
    for (const s of [-1, 1]) lap(of(c.lining), [s * 0.028, 0.06], [s * 0.05, -0.05], [s * 0.118, -0.1], [s * 0.104, 0.03]);
    for (const s of [-1, 1]) lap(col, [s * 0.02, 0.1], [s * 0.082, -0.012], [s * 0.128, -0.104], [s * 0.14, 0.02], [s * 0.1, 0.07], [s * 0.05, 0.13]);
  }
  if (c.scarf) {
    const col = of(c.scarf);
    const p = round([N(-0.092, -0.022), N(-0.04, -0.046), N(0.04, -0.046), N(0.094, -0.022), N(0.1, 0.03), N(0.04, 0.066), N(-0.04, 0.066), N(-0.1, 0.03)]);
    if (!rear) piece(poly([M(0.03, 0.03), M(0.085, 0.24), M(0.036, 0.262), M(-0.004, 0.05)]), col, null);
    piece(p, col, poly([N(0.02, -0.06), N(0.05, 0.08), N(0.2, 0.08), N(0.2, -0.06)]));
    seam(fold(col), 1, N(-0.08, 0.004), N(-0.02, 0.024), N(0.06, 0.012));
  }
  if (c.shawl) {
    const col = of(c.shawl);
    const p = round([N(-0.13, 0.02), N(-0.07, -0.05), N(0.07, -0.05), N(0.13, 0.02), N(0.175, 0.1), N(0.05, 0.19), N(-0.05, 0.21), N(-0.17, 0.12)]);
    piece(p, col, poly([N(0.03, -0.06), N(0.07, 0.24), N(0.3, 0.24), N(0.3, -0.06)]));
    for (const y of [0.0, 0.045, 0.09]) seam(fold(col), 0.9, N(-0.1 - y * 0.4, y + 0.01), N(-0.01, y + 0.045), N(0.1 + y * 0.4, y));
  }
  if (c.lanyard && !rear) {
    // The card itself is still in the machine.
    for (const s of [-1, 1]) seam('#c5402a', 3.2, M(s * 0.05, -0.012), M(s * 0.012, 0.2));
  }
  head?.(g, J);
  if (rear) behind?.(g, J);
  hold?.('over', J, { ...tailor(g, w), to });
  return J;
}
