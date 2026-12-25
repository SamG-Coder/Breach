// Small solid things for a page that is flat: a stamp one can lift, a mug, a pencil. They are made of corners
// and sides like everything else in this game, shaded in three tones with a line of ink around them, and seen
// the way somebody sees them who sits at a desk: from above, and a little from the front. Whatever lies flat
// keeps its true shape, so paper stays square and circles stay round; whatever stands goes up the page by
// `RISE` times its height.
//
// x runs to the right, y towards whoever is looking, z up. A thing is a list of parts, and a part is convex, or
// nearly: parts are drawn from far to near, but nobody sorts the sides within one.

export const RISE = 0.5;

const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const mix = (a, b, k) => a.map((v, i) => v + (b[i] - v) * k);
const unit = (a) => {
  const l = Math.hypot(...a) || 1;
  return a.map((v) => v / l);
};
/** Towards the eye. */
const EYE = unit([0, RISE, 1]);
/** Towards the window, on an ordinary morning. */
export const LIGHT = unit([-0.55, -0.5, 1.1]);

// ------------------------------------------------------------ Colours

const rgb = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
const css = (c) => `rgb(${c.map(Math.round).join(' ')})`;
const paints = new Map();
/**
 * What a colour looks like in shade, in passing light, in full light, and where it shines. Shade is never
 * only darker: it leans towards violet, and light towards the lamp. Wood and cake stay `warm` in it.
 */
export function paint(hex, warm = false) {
  const key = hex + warm;
  if (!paints.has(key)) {
    const c = rgb(hex);
    paints.set(key, { shade: css(warm ? mix(c, [96, 34, 30], 0.38) : mix(c, [44, 28, 78], 0.4)), mid: css(mix(c, warm ? [120, 50, 30] : [70, 40, 90], 0.1)), light: css(mix(c, [255, 246, 222], 0.2)), gloss: css(mix(c, [255, 252, 244], 0.86)) });
  }
  return paints.get(key);
}

// ------------------------------------------------------------ Making parts

/** Corners, and a normal for all of them or one for each. */
const side = (p, n) => {
  const all = Array.isArray(n[0]) ? n : p.map(() => n);
  return { p, n: all, f: unit(all.reduce((s, m) => s.map((v, i) => v + m[i]), [0, 0, 0])) };
};
const part = (sides, edges, color, more) => {
  const pts = sides.flatMap((s) => s.p);
  const mid = [0, 1, 2].map((i) => (Math.min(...pts.map((p) => p[i])) + Math.max(...pts.map((p) => p[i]))) / 2);
  return { sides, edges, color, mid, gloss: 0.985, ...more };
};
/** Within this angle two sides are one round side. */
const SMOOTH = Math.cos((38 * Math.PI) / 180);

/** Off the lathe: `profile` is a row of `[radius, height]` from the foot to the top. `inside` turns it inside out. */
export function turned(profile, color, { n = 36, inside = false, ...more } = {}) {
  const flat = profile.slice(1).map(([r, z], i) => unit([z - profile[i][1], 0, profile[i][0] - r]));
  const at = (i, k) => (flat[k] && flat[i] && dot(flat[i], flat[k]) > SMOOTH ? unit(mix(flat[i], flat[k], 0.5)) : flat[i]);
  const turn = (v, a) => [v[0] * Math.cos(a), v[0] * Math.sin(a), v[2]];
  const point = ([r, z], a) => [r * Math.cos(a), r * Math.sin(a), z];
  const sign = inside ? -1 : 1;
  const sides = [];
  const edges = [];
  for (let i = 0; i < flat.length; i++) {
    const [low, high] = [at(i, i - 1), at(i, i + 1)];
    for (let k = 0; k < n; k++) {
      const [a, b] = [(k / n) * 2 * Math.PI, ((k + 1) / n) * 2 * Math.PI];
      const p = [point(profile[i], a), point(profile[i], b), point(profile[i + 1], b), point(profile[i + 1], a)];
      sides.push(side(p, [turn(low, a), turn(low, b), turn(high, b), turn(high, a)].map((v) => v.map((x) => x * sign))));
      if (high === flat[i] && i + 1 < flat.length) edges.push([p[3], p[2], sides.at(-1), null, i + 1, k]);
    }
  }
  // A ring where two sides meet at an angle belongs to both of them.
  for (const e of edges) e[3] = sides[e[4] * n + e[5]];
  const [r, z] = profile.at(-1);
  if (r > 0.01 && !inside && !more.open) sides.push(side(Array.from({ length: n }, (_, k) => point([r, z], (k / n) * 2 * Math.PI)), [0, 0, 1]));
  const [r0, z0] = profile[0];
  if (r0 > 0.01 && !inside && !more.open) sides.push(side(Array.from({ length: n }, (_, k) => point([r0, z0], (k / n) * 2 * Math.PI)), [0, 0, -1]));
  return part(sides, edges, color, more);
}

/** Cut out along an outline of `[x, y]` and as thick as from `z0` to `z1`, with the upper edge taken off by `bevel`. */
export function prism(outline, z0, z1, color, { bevel = 0, round = false, ...more } = {}) {
  const n = outline.length;
  const area = outline.reduce((s, [x, y], i) => s + x * outline[(i + 1) % n][1] - y * outline[(i + 1) % n][0], 0);
  const out = outline.map(([x, y], i) => {
    const [u, v] = outline[(i + 1) % n];
    return unit([(v - y) * Math.sign(area), (x - u) * Math.sign(area), 0]);
  });
  // Every corner steps inwards along the middle between its two sides.
  const inner = outline.map(([x, y], i) => {
    const m = unit(mix(out[i], out[(i + n - 1) % n], 0.5));
    const k = bevel / Math.max(0.35, dot(m, out[i]));
    return [x - m[0] * k, y - m[1] * k];
  });
  const sides = [];
  const edges = [];
  const norm = (i, up) => {
    const f = unit([out[i][0], out[i][1], up]);
    if (!round) return [f, f];
    const g = (k) => unit([...mix(out[i], out[(k + n) % n], 0.5).slice(0, 2), up]);
    return [g(i - 1), g(i + 1)];
  };
  const step = (from, a, to, b, up) =>
    from.map((p, i) => {
      const j = (i + 1) % n;
      const [l, r] = norm(i, up);
      const s = side([[...p, a], [...from[j], a], [...to[j], b], [...to[i], b]], [l, r, r, l]);
      sides.push(s);
      return s;
    });
  const wall = step(outline, z0, outline, z1 - bevel, 0);
  const top = side(inner.map((p) => [...p, z1]), [0, 0, 1]);
  const rim = bevel ? step(outline, z1 - bevel, inner, z1, 1) : null;
  sides.push(top, side(outline.map((p) => [...p, z0]), [0, 0, -1]));
  for (let i = 0; i < n; i++) {
    const j = (i + 1) % n;
    edges.push(rim ? [[...inner[i], z1], [...inner[j], z1], rim[i], top] : [[...outline[i], z1], [...outline[j], z1], wall[i], top]);
    if (!round) edges.push([[...outline[j], z0], [...outline[j], z1 - bevel], wall[i], wall[j]]);
  }
  return part(sides, edges, color, more);
}
/** A rectangle with its corners taken off, for `prism`. */
export const plate = (w, d, cut = 0, x = 0, y = 0) => {
  const [a, b] = [w / 2, d / 2];
  return (cut ? [[-a + cut, -b], [a - cut, -b], [a, -b + cut], [a, b - cut], [a - cut, b], [-a + cut, b], [-a, b - cut], [-a, -b + cut]] : [[-a, -b], [a, -b], [a, b], [-a, b]]).map(([u, v]) => [u + x, v + y]);
};
/** A part somewhere else: moved by `by`, and before that laid over to the side or turned. */
export function moved(p, by, turn = [0, 0, 0]) {
  const t = pose({ at: by, turn });
  const all = new Map();
  const sides = p.sides.map((s) => {
    const m = { ...s, p: s.p.map(t.point), n: s.n.map(t.way), f: t.way(s.f) };
    all.set(s, m);
    return m;
  });
  const marks = p.marks?.map((m) => ({ ...m, at: t.point(m.at), u: t.way(m.u), v: t.way(m.v) }));
  return { ...p, sides, edges: p.edges.map(([a, b, s, r]) => [t.point(a), t.point(b), all.get(s), all.get(r)]), mid: t.point(p.mid), marks };
}
/** A round bar along a `row` of points, for the handles of mugs; `r` is its radius. */
export function bent(row, r, color, { k = 10, ...more } = {}) {
  let u = null;
  const rings = row.map((c, i) => {
    const way = unit(row[Math.min(i + 1, row.length - 1)].map((v, j) => v - row[Math.max(i - 1, 0)][j]));
    // What was up in the last ring stays up in this one, or the bar would be wrung like a towel.
    u ??= Math.abs(way[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0];
    u = unit(u.map((v, j) => v - way[j] * dot(u, way)));
    const w = cross(way, u);
    return Array.from({ length: k }, (_, j) => {
      const t = (j / k) * 2 * Math.PI;
      const n = u.map((v, m) => v * Math.cos(t) + w[m] * Math.sin(t));
      return [c.map((v, m) => v + n[m] * r), n];
    });
  });
  const sides = [];
  for (let i = 0; i + 1 < rings.length; i++)
    for (let j = 0; j < k; j++) {
      const all = [rings[i][j], rings[i][(j + 1) % k], rings[i + 1][(j + 1) % k], rings[i + 1][j]];
      sides.push(side(all.map((x) => x[0]), all.map((x) => x[1])));
    }
  return part(sides, [], color, more);
}

// ------------------------------------------------------------ Holding them

/** Where a thing is and how it is held: `at` its foot, `turn` about x, y and z, in radians. */
export function pose({ at = [0, 0, 0], turn = [0, 0, 0] } = {}) {
  const [a, b, c] = turn;
  const [sa, ca, sb, cb, sc, cc] = [Math.sin(a), Math.cos(a), Math.sin(b), Math.cos(b), Math.sin(c), Math.cos(c)];
  const way = ([x, y, z]) => {
    // Turned on the spot first, then tipped to the side, then to the front.
    const [x1, y1] = [x * cc - y * sc, x * sc + y * cc];
    const [x2, z2] = [x1 * cb + z * sb, z * cb - x1 * sb];
    return [x2, y1 * ca - z2 * sa, y1 * sa + z2 * ca];
  };
  return { way, point: (p) => way(p).map((v, i) => v + at[i]) };
}
/** Where a point of the desk lies on the page. */
export const seen = ([x, y, z]) => [x, y - z * RISE];

/** The part of a side where something that is known at its corners is larger than `t`. */
function above(p, v, t) {
  const out = [];
  for (let i = 0; i < p.length; i++) {
    const j = (i + 1) % p.length;
    if (v[i] > t) out.push(p[i]);
    if (v[i] > t !== v[j] > t) out.push(mix(p[i], p[j], (t - v[i]) / (v[j] - v[i])));
  }
  return out;
}
/** All in the same direction, or two sides that touch would take each other away. */
function trace(path, p) {
  if (p.length < 3) return;
  let area = 0;
  for (let i = 0; i < p.length; i++) area += p[i][0] * p[(i + 1) % p.length][1] - p[i][1] * p[(i + 1) % p.length][0];
  const q = area < 0 ? [...p].reverse() : p;
  q.forEach(([x, y], i) => (i ? path.lineTo(x, y) : path.moveTo(x, y)));
  path.closePath();
}

/**
 * Draws a thing. `line` is how thick the ink is, in the units of the thing; `light` points towards the light, and
 * `tint` says what a colour looks like, for lamps that are not white.
 */
export function draw(g, thing, { at, turn, light = LIGHT, line = 0.13, ink = 'rgb(20 21 31)', tint = paint } = {}) {
  const t = pose({ at, turn });
  const half = unit(light.map((v, i) => v + EYE[i]));
  const near = (p) => dot(t.point(p.mid), EYE) + (p.over ?? 0);
  g.lineJoin = g.lineCap = 'round';
  for (const p of [...thing].sort((a, b) => near(a) - near(b))) {
    const c = tint(p.color, p.warm);
    const [all, mid, bright, shine, fine] = Array.from({ length: 5 }, () => new Path2D());
    const facing = new Map();
    for (const s of p.sides) {
      const on = dot(t.way(s.f), EYE) > 0.001;
      facing.set(s, on);
      if (!on) continue;
      const flat = s.p.map((q) => seen(t.point(q)));
      trace(all, flat);
      const ways = s.n.map(t.way);
      const lit = ways.map((n) => dot(n, light));
      trace(mid, above(flat, lit, p.dark ?? 0.1));
      trace(bright, above(flat, lit, p.bright ?? 0.6));
      if (p.gloss) trace(shine, above(flat, ways.map((n) => dot(n, half)), p.gloss));
    }
    for (const [a, b, s, r] of p.edges)
      if (facing.get(s) && facing.get(r)) {
        fine.moveTo(...seen(t.point(a)));
        fine.lineTo(...seen(t.point(b)));
      }
    if (!p.bare) {
      g.strokeStyle = ink;
      g.lineWidth = line * 2;
      g.stroke(all);
    }
    for (const [path, color] of [[all, c.shade], [mid, c.mid], [bright, c.light], [shine, c.gloss]]) {
      g.fillStyle = color;
      g.fill(path);
    }
    g.strokeStyle = ink;
    g.lineWidth = line * (p.fine ?? 0.62);
    g.stroke(fine);
    for (const m of p.marks ?? []) mark(g, m, t, light);
  }
}
/** Something printed on a side: `u` and `v` are where right and down lie on it, and `draw` gets a canvas in those units. */
function mark(g, m, t, light) {
  const [u, v] = [t.way(m.u), t.way(m.v)];
  const n = cross(u, v);
  if (dot(n, EYE) <= 0.02) return;
  const [o, a, b] = [seen(t.point(m.at)), seen(u), seen(v)];
  g.save();
  g.transform(a[0], a[1], b[0], b[1], o[0], o[1]);
  m.draw(g, dot(n, light));
  g.restore();
}

/** The shadow it throws on the desk, as a path, so that the caller can make it as soft as it likes. */
export function shadow(thing, { at, turn, light = LIGHT, floor = 0 } = {}) {
  const t = pose({ at, turn });
  const path = new Path2D();
  for (const p of thing)
    for (const s of p.sides) {
      if (dot(t.way(s.f), light) <= 0) continue;
      trace(
        path,
        s.p.map((q) => {
          const [x, y, z] = t.point(q);
          const k = Math.max(0, z - floor) / light[2];
          return [x - light[0] * k, y - light[1] * k - floor * RISE];
        })
      );
    }
  return path;
}
/** Fills it, soft at the edges. Not every browser can blur what it draws, but all of them know shadows. */
export function dim(g, path, { color = '30 18 8', a = 0.34, soft = 0.3 } = {}) {
  const k = g.getTransform();
  const far = 6000;
  g.save();
  g.shadowColor = `rgb(${color} / ${a})`;
  g.shadowBlur = soft * Math.hypot(k.a, k.b) * 2;
  g.shadowOffsetX = far;
  g.translate(-far / (Math.hypot(k.a, k.b) || 1), 0);
  g.fillStyle = '#000';
  g.fill(path);
  g.restore();
}
