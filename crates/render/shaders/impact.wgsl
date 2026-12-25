// What becomes of the finished picture when a blow lands, a word is broken, somebody remembers or an
// eraser goes over it. By now `t2` is the surface buffer and `td` the depth, so that it is known who is
// a body and how far away everything stands. The grammar is that of docs/PICTURE.md, part 4.

const PAPER: vec3f = vec3f(0.905, 0.847, 0.745);
const INK: vec3f = vec3f(0.0070, 0.0075, 0.0137);

fn texel(uv: vec2f) -> vec2i { return clamp(vec2i(uv * frame.size.xy), vec2i(0), vec2i(frame.size.xy) - 1); }
/// 1 where somebody stands, 0 where the world does.
fn body_at(uv: vec2f) -> f32 { return step(0.0181, textureLoad(t2, texel(uv), 0).a); }
fn away_at(uv: vec2f) -> f32 { return view_z(textureLoad(td, texel(uv), 0)); }
/// 1 for a body that belongs to the blow: not for the crowd far behind it.
fn stands(uv: vec2f) -> f32 { return body_at(uv) * step(away_at(uv), frame.blow.x + 1.5); }

/// Where a pen would go: along every border of light and dark, and along every edge of a thing.
fn lines(uv: vec2f) -> f32 {
  let o = 1.1 / frame.size.xy;
  let x = vec2f(o.x, 0.0);
  let y = vec2f(0.0, o.y);
  let g = vec2f(seen(uv + x) - seen(uv - x), seen(uv + y) - seen(uv - y));
  let tone = smoothstep(0.10, 0.22, length(g) / (0.30 + seen(uv)));
  let z = 1.0 / away_at(uv);
  // On a plane one over the distance runs in a straight line, however steeply one looks along it.
  let bend = max(abs(1.0 / away_at(uv + x) + 1.0 / away_at(uv - x) - 2.0 * z), abs(1.0 / away_at(uv + y) + 1.0 / away_at(uv - y) - 2.0 * z)) / max(z, 1e-5);
  return max(tone, smoothstep(0.020, 0.060, bend));
}

/// The same picture as somebody remembers it: lines only, grey, on paper.
fn remembered(uv: vec2f) -> vec3f {
  return mix(PAPER, mix(PAPER, INK, 0.60), lines(uv));
}

// ---- The eraser --------------------------------------------------------------

/// Broad strokes, streaky along the way they went and ragged at the sides. First the ink comes off,
/// then the colour, and what is left is paper with a trace of what was there.
fn rubbed(c: vec3f, uv: vec2f) -> vec3f {
  let at = vec2f(frame.size.x / frame.size.y, 1.0);
  var k = 0.0;
  for (var i = 0; i < i32(frame.folded.z); i++) {
    let s = frame.rubs[i * 2];
    let w = frame.rubs[i * 2 + 1];
    let a = s.xy * at;
    let d = s.zw * at - a;
    let len = max(length(d), 1e-4);
    let q = uv * at - a;
    let way = select(vec2f(1.0, 0.0), d / len, len > 1e-3);
    let along = dot(q, way);
    let side = dot(q, vec2f(-way.y, way.x));
    let off = length(vec2f(along - clamp(along, 0.0, len), side)) / max(w.x * 0.5, 1e-4);
    // The rubber jumps a little, and crumbs leave streaks.
    let n = textureSampleLevel(noise_tex, samp, vec2f(along * 0.35 + f32(i) * 0.37, side * 4.2 + f32(i) * 0.61), 0.0);
    let on = smoothstep(1.0, 0.82, off + (n.r - 0.5) * 0.55) * (1.0 - 0.75 * smoothstep(0.60, 0.68, n.g) * smoothstep(1.0, 0.6, w.y));
    k = max(k, on * w.y);
  }
  if (k <= 0.0) { return c; }
  // A line is dark and thin: whatever is lighter close by was there before somebody drew it.
  let o = 2.6 / frame.size.y * vec2f(1.0 / at.x, 1.0);
  var bare = c;
  for (var i = 0; i < 8; i++) {
    let t = f32(i) * TAU / 8.0 + 0.4;
    let q = tonemap(textureSampleLevel(t0, samp_clamp, uv + vec2f(cos(t), sin(t)) * o, 0.0).rgb * env.exposure.x * frame.fog_col.w);
    if (lum(q) > lum(bare)) { bare = q; }
  }
  var r = mix(c, bare, sat(k * 2.4));
  // Then paint: it goes pale, then it goes.
  let ghost = PAPER * mix(1.0, 0.86, smoothstep(0.25, 0.75, lines(uv))) * mix(0.93, 1.0, smoothstep(0.05, 0.40, lum(bare)));
  return mix(r, ghost, smoothstep(0.42, 0.95, k));
}

// ---- Blows ---------------------------------------------------------------------

// One black frame that fills with cuts: white in the middle, its colour on both lips, and what was
// bright a moment ago as a ghost behind them.
fn cuts(y: f32, around: f32, uv: vec2f) -> vec3f {
  let go = frame.impact.z - 3.0;
  let wide = frame.size.x / frame.size.y;
  let p = (uv - vec2f(mix(0.5, frame.impact.x, 0.35), 0.5)) * vec2f(wide, 1.0);
  let hue = frame.impact_col.rgb;
  var c = vec3f(0.0025, 0.0025, 0.0070) + hue * 0.010 * smoothstep(0.75, 0.95, y / max(around, 1e-3)) * smoothstep(0.02, 0.10, y);
  for (var i = 0; i < 7; i++) {
    let h = hash22(vec2f(f32(i) * 3.7 + 1.0, 8.0));
    let k = hash22(vec2f(f32(i) * 5.3 + 2.0, 21.0));
    // One after the other, the first straight through the middle.
    let born = f32(i) * 0.075;
    if (go < born) { continue; }
    let a = select(-0.10, (h.x - 0.5) * 2.3, i > 0) + select(0.0, PI * 0.5, i == 4);
    let d = vec2f(cos(a), sin(a));
    let o = select(vec2f(0.0), (k - 0.5) * vec2f(0.9 * wide, 0.55), i > 0);
    let q = p - o;
    let along = dot(q, d);
    let off = abs(dot(q, vec2f(-d.y, d.x)));
    let len = select(mix(0.35, 0.95, h.y), 1.6, i == 0);
    let t = sat((go - born) / 0.10);
    let w = pow(sat(1.0 - abs(along) / len), 0.7) * select(mix(0.004, 0.010, k.x), 0.016, i == 0) * (1.0 - 0.75 * sat((go - born) * 1.6)) * step(along, mix(-len, len, t));
    let e = 1.0 / frame.size.y;
    c = mix(c, hue * 0.85, sat((w * 1.9 - off) / e));
    c = mix(c, vec3f(0.94), sat((w - off) / e));
  }
  return c;
}

/// The air that is left round a body, as wide as a twenty-fifth of the picture is high.
fn air(uv: vec2f, at: vec2f) -> f32 {
  var near = stands(uv);
  for (var i = 0; i < 12; i++) {
    let t = f32(i) * TAU / 12.0 + 0.26;
    let o = vec2f(cos(t), sin(t)) / at;
    near = max(near, max(stands(uv + o * 0.040), stands(uv + o * 0.022)));
  }
  return near;
}
/// The silhouette of whoever stands there, as wide as a pen.
fn outline(uv: vec2f, there: f32) -> f32 {
  if (there < 0.5) { return 0.0; }
  let o = 2.0 / frame.size.xy;
  return 1.0 - min(min(stands(uv + vec2f(o.x, 0.0)), stands(uv - vec2f(o.x, 0.0))), min(stands(uv + vec2f(0.0, o.y)), stands(uv - vec2f(0.0, o.y))));
}

/// Two drawings on paper: the two bodies, a line for the floor, strokes that rush away from the spot,
/// and nothing at all where it lands. The first is ink only, the second has the colour of the blow.
fn struck(c: vec3f, around: f32, uv: vec2f, second: bool) -> vec3f {
  let at = vec2f(frame.size.x / frame.size.y, 1.0);
  let d = (uv - frame.impact.xy) * at;
  let r = length(d);
  let e = 1.0 / frame.size.y;
  let core = frame.blow.y;
  let hue = frame.impact_col.rgb;
  let there = stands(uv);
  let turn = atan2(d.y, d.x) / TAU + 0.5;
  // Strokes: thin where they begin, and none of them begins near the spot or a body.
  var stroke = 0.0;
  for (var i = 0; i < 2; i++) {
    let s = turn * select(37.0, 83.0, i == 1);
    let id = vec2f(floor(s), f32(i) * 5.0 + select(0.0, 3.0, second));
    let h = hash22(id + 3.1);
    let start = core * 1.4 + 0.46 * h.x * h.x;
    let w = min((r - start) * mix(0.05, 0.24, h.y * h.y), select(0.12, 0.17, i == 1)) * step(hash12(id + 9.3), 0.58);
    stroke = max(stroke, sat(0.5 + (w - abs(fract(s) - 0.5)) * r * TAU / select(37.0, 83.0, i == 1) / e));
  }
  stroke *= 1.0 - air(uv, at);
  // The floor ends a step behind whoever was hit, in one line.
  let limit = frame.blow.x + 1.5;
  let up = vec2f(0.0, 2.6 * e);
  let floor_ = step(away_at(uv), limit) * step(limit, away_at(uv - up)) * (1.0 - there) * (1.0 - stands(uv - up));
  var p = mix(PAPER, select(INK, hue * 0.92, second), stroke);
  p = mix(p, INK, floor_);
  if (there > 0.5) {
    // Bodies in two tones, and only what is really dark is black.
    let y = lum(c) / max(around, 1e-3);
    let shade = 1.0 - smoothstep(0.50, 0.58, y);
    p = mix(PAPER, select(PAPER * 0.62, mix(hue, PAPER, 0.25), second), shade);
    p = mix(p, INK, max(1.0 - smoothstep(0.15, 0.20, y), max(outline(uv, there), lines(uv) * 0.9)));
  }
  // Nothing where it lands. It has points, like anything that bursts.
  let f = turn * 31.0;
  let point = pow(1.0 - abs(fract(f) - 0.5) * 2.0, 1.6) * hash12(vec2f(floor(f), select(4.0, 9.0, second)));
  let rim = core * (0.86 + 0.62 * point) * select(1.12, 1.0, second);
  return mix(p, vec3f(0.985, 0.965, 0.925), sat(0.5 + (rim - r) / e));
}

// The picture as a pane of glass that has been struck: thirteen cracks run from the spot to all four
// sides, and shorter ones join them round it.
struct Pane {
  d: f32,        // distance to the nearest crack, below zero in it
  own: f32,      // a number for the piece one is on
  ring: f32,     // how many pieces lie between it and the spot
};
const RAYS: f32 = 13.0;
fn ray_turn(i: f32) -> f32 { return i + 0.66 * hash12(vec2f(i - RAYS * floor(i / RAYS), 13.0)); }
fn pane_at(q0: vec2f, open: f32, grow: f32) -> Pane {
  // Nothing breaks in a straight line. Bent from corner to corner of a grid, and not smoothly, it
  // has kinks where glass has them.
  let g = q0 / 0.105;
  let i0 = floor(g);
  let f = fract(g);
  let bend = mix(mix(hash22(i0), hash22(i0 + vec2f(1.0, 0.0)), f.x), mix(hash22(i0 + vec2f(0.0, 1.0)), hash22(i0 + 1.0), f.x), f.y) - 0.5;
  let q = q0 + bend * 0.060 * smoothstep(0.0, 0.22, length(q0));
  let r = length(q);
  let turn = (atan2(q.y, q.x) / TAU + 0.5) * RAYS;
  var i = floor(turn);
  if (turn < ray_turn(i)) { i -= 1.0; }
  let a = (ray_turn(i) / RAYS - 0.5) * TAU;
  let b = (ray_turn(i + 1.0) / RAYS - 0.5) * TAU;
  let u = vec2f(cos(a), sin(a));
  let w = vec2f(cos(b), sin(b));
  let k = i - RAYS * floor(i / RAYS);
  let k1 = i + 1.0 - RAYS * floor((i + 1.0) / RAYS);
  // As wide as a finger at the spot, and a hair at the edge of the picture.
  let wide = open * (0.28 + 1.9 * exp(-r * 6.0));
  var o = Pane(9.0, 0.0, 0.0);
  o.d = min(abs(u.x * q.y - u.y * q.x) - wide * mix(0.5, 1.5, hash12(vec2f(k, 5.0))), abs(w.x * q.y - w.y * q.x) - wide * mix(0.5, 1.5, hash12(vec2f(k1, 5.0))));
  o.d = max(o.d, r - grow);
  for (var j = 0; j < 4; j++) {
    let at = array<f32, 4>(0.115, 0.27, 0.52, 0.95)[j];
    if (hash12(vec2f(k + 3.0, f32(j) * 7.0 + 1.0)) < 0.24) { continue; }
    let p0 = u * at * (0.70 + 0.60 * hash12(vec2f(k, f32(j) + 20.0)));
    let p1 = w * at * (0.70 + 0.60 * hash12(vec2f(k1, f32(j) + 20.0)));
    let e = normalize(p1 - p0);
    let off = (q.x - p0.x) * e.y - (q.y - p0.y) * e.x;
    if (off > 0.0) { o.ring += 1.0; }
    if (at < grow) { o.d = min(o.d, abs(off) - wide * 0.42); }
  }
  o.own = hash12(vec2f(k, o.ring * 3.0 + 40.0));
  return o;
}
/// A word is broken: for a moment the blow, then ink with cracks in stamp red that run to all four
/// sides, and then the black falls out of its frame piece by piece. `t` runs from 0 to 1.
fn broken_word(c: vec3f, around: f32, uv: vec2f, t: f32) -> vec3f {
  let calm = frame.blow.z > 0.5;
  if (t < 0.15 && !calm) { return struck(c, around, uv, false); }
  let q = (uv - frame.impact.xy) * vec2f(frame.size.x / frame.size.y, 1.0);
  let e = 1.0 / frame.size.y;
  let hue = frame.impact_col.rgb;
  let white = vec3f(0.985, 0.965, 0.925);
  if (calm) {
    // No flash: the picture dims a little, and the cracks are simply there for a while.
    let g = pane_at(q, 0.0050, 9.0);
    let k = smoothstep(0.0, 0.25, t) * smoothstep(1.0, 0.70, t);
    let p = mix(c * (1.0 - 0.45 * k), hue * 0.9, sat(0.5 + (0.0030 - g.d) / e) * k);
    return mix(p, white, sat(0.5 - g.d / e) * k);
  }
  let g = pane_at(q, mix(0.0080, 0.0125, smoothstep(0.15, 0.80, t)), smoothstep(0.13, 0.27, t) * 2.4);
  let there = stands(uv);
  // Here and there a piece near the middle is red all over.
  var p = mix(INK, hue * 0.86, step(g.own, 0.17) * step(g.ring, 2.5) * step(0.5, g.ring));
  if (there > 0.5) {
    // Whoever is there stands in red light, with paper where it falls on them.
    let y = lum(c) / max(around, 1e-3);
    p = mix(hue * 0.26, hue * 0.95, smoothstep(0.20, 0.26, y));
    p = mix(p, PAPER, smoothstep(0.55, 0.62, y));
    p = mix(p, INK, max(outline(uv, there), lines(uv) * 0.85));
  }
  p = mix(p, hue, sat(0.5 + (0.0045 + 0.010 * exp(-length(q) * 5.0) - g.d) / e));
  p = mix(p, white, sat(0.5 - g.d / e));
  // Out it falls, and each piece has its moment: those in the middle first.
  let goes = 0.70 + 0.05 * g.ring + 0.15 * g.own;
  return mix(p, c, step(goes, t) * step(0.0, g.d));
}

fn blow(c: vec3f, around: f32, uv: vec2f) -> vec3f {
  let which = frame.impact.z;
  if (which >= 5.0) { return broken_word(c, around, uv, which - 5.0); }
  if (frame.blow.z > 0.5) { return c; }
  if (which > 2.5) { return cuts(lum(c), around, uv); }
  return struck(c, around, uv, which > 1.5);
}
