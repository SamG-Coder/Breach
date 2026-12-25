// The Breach: a crack in the sky over the east, and the other sky behind it. It is drawn, not
// simulated: the sky is a shell that has been struck, with a jagged gap, splinters that have fallen
// out beside it and finer cracks running on from there; and behind it lie flat tones of nebula and
// stars with points. All lengths on the sky are tangents of angles, measured from the middle of the
// crack; all colours are what they are on the screen.

const RIFT_RIGHT: vec3f = vec3f(-0.09951, 0.0, 0.99504);
const RIFT_UP: vec3f = vec3f(-0.52245, 0.85108, -0.05225);

// Twenty-five rows from high above down to the sea. For each: where the middle runs, how far the left
// and the right edge can gape, and how much higher or lower than its row each of the two corners sits.
const ROWS: i32 = 25;
const ROW: f32 = 0.0535;
const TOP: f32 = 0.655;
const MIDDLE: array<f32, 25> = array<f32, 25>(
  -0.192, -0.163, -0.111, -0.109, -0.133, -0.095, -0.052, -0.070, -0.080, -0.048, -0.021, -0.015, -0.032,
  0.005, 0.031, 0.009, 0.008, 0.044, 0.075, 0.062, 0.050, 0.093, 0.123, 0.122, 0.122);
const LEFT: array<vec2f, 25> = array<vec2f, 25>(
  vec2f(0.000, 0.000), vec2f(0.010, 0.006), vec2f(0.042, 0.000), vec2f(0.028, 0.004), vec2f(0.032, 0.019), vec2f(0.020, 0.019), vec2f(0.070, -0.017),
  vec2f(0.081, 0.015), vec2f(0.161, -0.007), vec2f(0.032, -0.017), vec2f(0.134, -0.005), vec2f(0.039, 0.000), vec2f(0.191, 0.020), vec2f(0.142, -0.005),
  vec2f(0.371, -0.021), vec2f(0.098, 0.015), vec2f(0.278, -0.017), vec2f(0.128, -0.001), vec2f(0.176, 0.015), vec2f(0.022, 0.001), vec2f(0.055, -0.002),
  vec2f(0.034, 0.013), vec2f(0.027, -0.021), vec2f(0.019, 0.003), vec2f(0.024, -0.004));
const RIGHT: array<vec2f, 25> = array<vec2f, 25>(
  vec2f(0.000, 0.000), vec2f(0.028, 0.013), vec2f(0.008, -0.019), vec2f(0.011, -0.013), vec2f(0.029, -0.002), vec2f(0.030, 0.009), vec2f(0.086, -0.007),
  vec2f(0.144, -0.006), vec2f(0.094, 0.018), vec2f(0.072, 0.019), vec2f(0.148, -0.004), vec2f(0.113, 0.017), vec2f(0.155, -0.007), vec2f(0.337, -0.018),
  vec2f(0.186, 0.001), vec2f(0.077, 0.007), vec2f(0.187, 0.017), vec2f(0.048, 0.020), vec2f(0.072, 0.012), vec2f(0.114, 0.011), vec2f(0.017, 0.009),
  vec2f(0.015, 0.009), vec2f(0.027, 0.011), vec2f(0.010, 0.020), vec2f(0.017, -0.005));

fn rift_gape() -> f32 { return 0.10 + 0.90 * frame.breach.y; }
fn rift_middle(y: f32) -> f32 {
  let r = clamp((TOP - y) / ROW, 0.0, f32(ROWS) - 1.001);
  return mix(MIDDLE[i32(r)], MIDDLE[i32(r) + 1], fract(r));
}
fn corner(i: i32, side: f32, gape: f32) -> vec2f {
  let e = select(RIGHT[i], LEFT[i], side < 0.0);
  return vec2f(MIDDLE[i] + side * e.x * gape, TOP - ROW * f32(i) + e.y);
}
/// From `p` to the nearest point of a line.
fn onto(p: vec2f, a: vec2f, b: vec2f) -> vec2f {
  let d = b - a;
  return a + d * sat(dot(p - a, d) / max(dot(d, d), 1e-8)) - p;
}

struct Gape {
  d: f32,        // distance to the edge, below zero inside
  to: vec2f,     // the way to the nearest point of it
};
fn gape_at(p: vec2f, open: f32) -> Gape {
  let row = i32(floor((TOP - p.y) / ROW));
  if (row < -4 || row > ROWS + 2) { return Gape(9.0, vec2f(1.0, 0.0)); }
  var l = 9.0;
  var r = -9.0;
  var near = vec2f(9.0);
  // The edges only go down, so three pieces on each side are enough to know everything.
  for (var i = clamp(row - 1, 0, ROWS - 3); i <= clamp(row + 1, 0, ROWS - 2); i++) {
    let a = corner(i, -1.0, open);
    let b = corner(i + 1, -1.0, open);
    let c = corner(i, 1.0, open);
    let e = corner(i + 1, 1.0, open);
    let q0 = onto(p, a, b);
    let q1 = onto(p, c, e);
    if (dot(q0, q0) < dot(near, near)) { near = q0; }
    if (dot(q1, q1) < dot(near, near)) { near = q1; }
    if (p.y <= a.y && p.y > b.y) { l = mix(a.x, b.x, (a.y - p.y) / (a.y - b.y)); }
    if (p.y <= c.y && p.y > e.y) { r = mix(c.x, e.x, (c.y - p.y) / (c.y - e.y)); }
  }
  let far = length(near);
  return Gape(select(far, -far, p.x > l && p.x < r), near / max(far, 1e-5));
}

// How the rest of the shell has cracked: long pieces that point away from the gap, a little upwards.
struct Piece {
  line: f32,     // how far to the nearest crack
  own: f32,      // a number for the piece one is on
  crack: f32,    // and one for the crack
};
fn piece_at(p: vec2f, size: vec2f, lean: f32) -> Piece {
  let q = vec2f(p.x, p.y - lean * abs(p.x - rift_middle(p.y))) * size;
  let base = floor(q);
  var a = vec3f(0.0, 0.0, 99.0);
  var b = a;
  var ia = base;
  var ib = base;
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let c = base + vec2f(f32(i), f32(j));
      let o = c + 0.08 + 0.84 * hash22(c + vec2f(3.3, 17.1)) - q;
      let d = dot(o, o);
      if (d < a.z) { b = a; ib = ia; a = vec3f(o, d); ia = c; }
      else if (d < b.z) { b = vec3f(o, d); ib = c; }
    }
  }
  let to = normalize(b.xy - a.xy + vec2f(1e-5, 0.0));
  return Piece(dot((a.xy + b.xy) * 0.5, to) / length(to * size), hash12(ia + vec2f(1.7, 9.2)), hash12(ia + ib + vec2f(5.1, 2.9)));
}

/// Splinters that hang in the air further out and never fell: one to a cell. Gives the distance to
/// its edge (below zero inside) and a number of its own.
fn splinter(p: vec2f, reach: f32) -> vec2f {
  let cell = vec2f(0.074, 0.088);
  let id = floor(p / cell);
  let h = hash22(id + 7.7);
  let g = hash22(id * 1.7 + 31.0);
  let c = (id + 0.5 + (h - 0.5) * 0.46) * cell;
  let r = clamp(i32((TOP - c.y) / ROW + 0.5), 0, ROWS - 1);
  let side = c.x - MIDDLE[r];
  let off = (abs(side) - select(RIGHT[r].x, LEFT[r].x, side < 0.0) * rift_gape()) / reach;
  if (off < 0.55 || off > 2.2 || g.x > 0.62 * smoothstep(2.3, 0.6, off) || r == 0) { return vec2f(9.0, 0.0); }
  let a = (h.x - 0.5) * 1.6 + 0.10 * sin(frame.cam.w * 0.23 + h.y * 40.0);
  let q0 = p - c - vec2f(0.0, 0.0035 * sin(frame.cam.w * 0.37 + g.y * 50.0));
  let q = vec2f(q0.x * cos(a) - q0.y * sin(a), q0.x * sin(a) + q0.y * cos(a));
  // Long, with one broken corner.
  let s = mix(0.008, 0.022, g.y * g.y);
  let d = max(max(dot(q, vec2f(0.97, 0.24)) - s * 0.30, dot(q, vec2f(-0.93, 0.37)) - s * 0.36), max(dot(q, vec2f(0.45, -0.89)) - s * 1.05, dot(q, vec2f(-0.60, -0.80)) - s * mix(0.5, 1.2, g.x)));
  return vec2f(d, h.y);
}

// ---- What is behind ---------------------------------------------------------

/// Stars of the other sky: small discs, and here and there one with four points.
fn sparks(d: vec3f, n: f32, px: f32) -> f32 {
  let a = abs(d);
  var uv = d.xy / a.z;
  var f = select(5.0, 6.0, d.z > 0.0);
  if (a.x > a.y && a.x > a.z) { uv = d.yz / a.x; f = select(1.0, 2.0, d.x > 0.0); }
  else if (a.y > a.z) { uv = d.xz / a.y; f = select(3.0, 4.0, d.y > 0.0); }
  let g = uv * n;
  let i = floor(g);
  let h = hash22(i + f * 37.0 + n);
  let k = hash12(i * 1.7 + f * 11.0 + n);
  let q = fract(g) - 0.24 - h * 0.52;
  let e = max(px * n, 0.004);
  let blink = 0.80 + 0.20 * sin(frame.cam.w * (1.0 + 2.0 * h.x) + h.y * 40.0);
  // One in nine is near enough to have points.
  let points = 1.0 - pow(abs(q.x) * 4.6 + 1e-4, 0.44) - pow(abs(q.y) * 4.6 + 1e-4, 0.44);
  let size = mix(0.018, 0.060, k * k);
  let disc = sat(0.5 + (size - length(q)) / e) * min(1.0, size / (0.6 * e)) * step(0.34, k);
  return max(disc, sat(points * 4.0) * step(0.89, k) * step(e, 0.09)) * blink;
}

/// The sky behind the sky, looking along `dir`, in four flat tones. `shift` moves what lies in it: the
/// nebula a little, the near stars most, and that is all the depth there is. By day a whole
/// atmosphere of light lies before it, and it is pale.
fn other_sky(dir: vec3f, shift: vec3f, px: f32) -> vec3f {
  let t = frame.cam.w;
  let night = frame.sun_dir.w;
  let d = normalize(dir + shift * 0.10);
  let bend = vec3f(vnoise3(d * 2.3 + 4.0), vnoise3(d * 2.3 + 19.0), vnoise3(d * 2.1 + 41.0)) - 0.5;
  let q = d + bend * 0.50;
  // Long veils, all drawn out the same way.
  let u = vec3f(dot(q, vec3f(0.80, 0.50, 0.33)), dot(q, vec3f(-0.50, 0.86, 0.0)), q.z);
  let n = vnoise3(u * vec3f(9.0, 3.2, 6.0) + vec3f(4.0, 0.0, t * 0.012)) * 0.62 + vnoise3(u * vec3f(24.0, 7.5, 13.0) - vec3f(0.0, 0.0, t * 0.020)) * 0.38;
  let hue = smoothstep(0.46, 0.54, vnoise3(d * 2.7 + 60.0));
  let e = clamp(px * 14.0, 0.005, 0.10);
  let s1 = smoothstep(0.44 - e, 0.44 + e, n);
  let s2 = smoothstep(0.55 - e, 0.55 + e, n);
  let s3 = smoothstep(0.65 - e, 0.65 + e, n);
  var dark = mix(vec3f(0.0085, 0.0115, 0.050), vec3f(0.013, 0.036, 0.135), s1);
  dark = mix(dark, mix(vec3f(0.046, 0.125, 0.360), vec3f(0.110, 0.066, 0.350), hue), s2);
  dark = mix(dark, mix(vec3f(0.130, 0.330, 0.640), vec3f(0.340, 0.235, 0.720), hue), s3);
  var pale = mix(vec3f(0.610, 0.830, 0.940), vec3f(0.440, 0.690, 0.910), s2);
  pale = mix(pale, mix(vec3f(0.330, 0.560, 0.880), vec3f(0.430, 0.470, 0.880), hue), s3);
  let star = sparks(normalize(dir + shift * 0.20), 34.0, px) * vec3f(0.86, 0.95, 1.10) + sparks(normalize(dir + shift * 0.34), 15.0, px) * vec3f(1.30, 1.27, 1.45);
  return mix(pale, dark, night) + star * mix(0.60, 1.0, night);
}

// ---- Over the sky -------------------------------------------------------------

/// Where on the crack one looks.
fn rift_plane(dir: vec3f) -> vec2f {
  return vec2f(dot(dir, RIFT_RIGHT), dot(dir, RIFT_UP)) / max(dot(dir, RIFT), 0.2);
}
/// The colour of its edge: cyan above, violet below, white where a beat runs along it.
fn rift_edge(p: vec2f) -> vec3f {
  let hue = mix(CYAN * vec3f(0.85, 0.92, 1.05), VIOLET, smoothstep(0.32, -0.40, p.y + 0.06 * sin(p.x * 21.0 + frame.cam.w * 0.4)));
  let beat = frame.breach.z * smoothstep(0.24, 0.0, abs(length(p) - (1.0 - frame.breach.z) * 0.9));
  return mix(hue, vec3f(1.0), 0.28 + 0.72 * beat) * (1.0 + 1.6 * beat);
}
fn rift_strength() -> f32 {
  // It gives way to the light: nobody sees a candle beside the sun.
  return frame.breach.x * (1.0 - 0.70 * frame.dawn.x * smoothstep(1.7, 3.2, frame.dawn.y));
}

/// Draws it over the bare sky. Clouds go before it.
fn breach(base: vec3f, dir: vec3f) -> vec3f {
  let k = rift_strength();
  if (k <= 0.0 || dot(dir, RIFT) < 0.62) { return base; }
  let p = rift_plane(dir);
  let open = rift_gape();
  let g = gape_at(p, open);
  let reach = 0.05 + 0.16 * open;
  if (g.d > 0.60) { return base; }
  let px = frame.cam_up.w * 2.0 * frame.size.w * (1.0 + dot(p, p));
  let night = frame.sun_dir.w;
  let e = on_screen();
  let edge = rift_edge(p);
  let shine = mix(1.02, 1.70, night) * (0.7 + 0.3 * k);
  // Around it the air is charged.
  let near = max(g.d, 0.0);
  var c = base + edge * e * k * (exp(-near * 13.0) * mix(0.05, 0.17, night) + exp(-near * 48.0) * mix(0.05, 0.26, night));

  // The shell round the gap: pieces each a shade lighter or darker, cracks between them that are
  // fewer the further out one looks, and pieces that are gone.
  var hole = 0.0;
  var line = 0.0;
  if (g.d > -px && g.d < reach * 1.15) {
    let far = g.d / reach;
    let a = piece_at(p, vec2f(6.0, 11.5), 0.55);
    c *= 1.0 + mix(0.15, 0.36, night) * (a.own - 0.5) * sat(1.15 - far) * smoothstep(0.0, 0.02, g.d);
    let there = 1.05 - far * 0.95 - a.crack * 0.80;
    line = sat(0.5 + (max(0.0036 * sat(there * 1.7) * (1.0 - 0.55 * sat(far)), px * 0.42) - a.line) / px) * sat(there * 6.0) * 0.85;
    if (a.own < 0.30 * smoothstep(0.75, 0.10, far) && g.d > 0.004) {
      hole = sat(0.5 + (a.line - 0.006) / px);
      line = max(line, sat(0.5 + (0.0036 - abs(a.line - 0.0045)) / px));
    }
    // Finer ones, where the picture is fine enough to show them.
    if (px < 0.0024) {
      let b = piece_at(p, vec2f(15.0, 25.0), 0.30);
      let some = 0.80 - far * 1.9 - b.crack * 0.85;
      line = max(line, sat(0.5 + (max(0.0016 * sat(some * 3.0), px * 0.35) - b.line) / px) * sat(some * 5.0) * 0.70);
      if (b.own < 0.34 * smoothstep(0.55, 0.05, far) && g.d > 0.004) {
        hole = max(hole, sat(0.5 + (b.line - 0.003) / px));
        line = max(line, sat(0.5 + (0.0022 - abs(b.line - 0.0025)) / px));
      }
    }
  }
  let s = splinter(p, reach);
  let inside = max(sat(0.5 - g.d / px), max(hole, sat(0.5 - s.x / px)));
  if (inside > 0.0) {
    // It moves on its own as one turns or walks.
    let shift = -frame.cam_fwd.xyz - frame.cam.xyz * 0.00035 + select(vec3f(0.0), vec3f(s.y, s.y * 2.0, -s.y), s.x < 0.0);
    var deep = other_sky(dir, shift, px);
    // The sky is as thick as a shell, and on one side one sees where it broke.
    let turn = vec2f(dot(frame.cam_fwd.xyz, RIFT_RIGHT), dot(frame.cam_fwd.xyz, RIFT_UP));
    let thick = (0.006 + 0.020 * open) * smoothstep(-0.05, 0.80, dot(g.to, normalize(vec2f(-0.80, 0.60) + turn * 0.8)));
    let broken = step(g.d, 0.0) * sat(0.5 + (g.d + thick) / px);
    deep = mix(deep, mix(vec3f(0.82, 0.92, 0.98), edge * 0.34 + vec3f(0.02, 0.03, 0.16), night), broken);
    c = mix(c, deep * e * mix(1.0, 0.75 + 0.35 * k, night), inside * sat(k));
  }
  // And the lines of light themselves, the strongest round the gap, as wide as a pen.
  let pen = max(0.0021 * (1.0 + frame.breach.z), px * 0.9);
  line = max(line, sat(0.5 + (pen - abs(g.d)) / px));
  line = max(line, sat(0.5 + (max(0.0012, px * 0.7) - abs(s.x)) / px));
  c = mix(c, edge * shine * e, line * sat(k));
  // Down at the sea it goes under in the haze.
  return mix(base, c, smoothstep(-0.030, 0.040, dir.y));
}

/// The same for water and other bad mirrors: only the light of it.
fn breach_glow(dir: vec3f) -> vec3f {
  let k = rift_strength();
  if (k <= 0.0 || dot(dir, RIFT) < 0.5) { return vec3f(0.0); }
  let p = rift_plane(dir);
  let r = clamp((TOP - p.y) / ROW, 0.0, f32(ROWS) - 1.001);
  let i = i32(r);
  let wide = mix(LEFT[i].x + RIGHT[i].x, LEFT[i + 1].x + RIGHT[i + 1].x, fract(r)) * 0.42 * rift_gape();
  let off = abs(p.x - rift_middle(p.y)) - wide;
  let night = frame.sun_dir.w;
  return rift_edge(p) * on_screen() * k * smoothstep(TOP + 0.04, TOP - 0.10, p.y) * (smoothstep(0.010, -0.010, off) * mix(0.30, 0.60, night) + exp(-max(off, 0.0) * 10.0) * mix(0.02, 0.13, night));
}
