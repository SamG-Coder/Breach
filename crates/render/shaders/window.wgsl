// Rooms by day. A window is a rectangle of sky: it shines from all of itself at once, so what it
// does to a wall is a long soft slope and not a patch. The patches are the sun's, which comes in
// through the holes that the walls leave in its shadow map.

struct Pane {
  mid: vec3f,
  right: vec3f,   // to the edge of the glass, as long as half of it is wide
  up: vec3f,
  into: vec3f,    // the way the light goes
  col: vec3f,
  count: f32,     // how many stand side by side
};
fn pane(i: i32) -> Pane {
  let a = frame.windows[i * 3];
  let b = frame.windows[i * 3 + 1];
  let c = frame.windows[i * 3 + 2];
  // A skylight looks straight down and has no right and left: then it lies along x.
  let side = cross(vec3f(0.0, 1.0, 0.0), b.xyz);
  let right = select(vec3f(1.0, 0.0, 0.0), side / max(length(side), 1e-4), dot(side, side) > 1e-3);
  return Pane(a.xyz, right * a.w, cross(b.xyz, right) * b.w, b.xyz, c.rgb, c.w);
}

// One edge of a shining polygon, both ends on the unit sphere: Lambert's sum with the fit of
// Heitz and Hill in place of the arc cosine.
fn edge_light(a: vec3f, b: vec3f) -> vec3f {
  let x = dot(a, b);
  let y = abs(x);
  let v = (0.8543985 + (0.4965155 + 0.0145206 * y) * y) / (3.4175940 + (4.1616724 + y) * y);
  return cross(a, b) * select(0.5 * inverseSqrt(max(1.0 - x * x, 1e-7)) - v, v, x > 0.0);
}
/// An arrow towards the window. It is as long as the share of the half sphere that the window fills
/// for a surface that looks straight at it.
fn daylight(w: Pane, p: vec3f) -> vec3f {
  let d = w.mid - p;
  if (dot(d, w.into) > -0.01) { return vec3f(0.0); }
  let a = normalize(d - w.right - w.up);
  let b = normalize(d + w.right - w.up);
  let c = normalize(d + w.right + w.up);
  let e = normalize(d - w.right + w.up);
  return edge_light(a, b) + edge_light(b, c) + edge_light(c, e) + edge_light(e, a);
}
/// What of it falls on a surface that looks `n`, once the part below its horizon is gone.
fn facing(arrow: vec3f, n: vec3f) -> f32 {
  let l = length(arrow);
  return max((l * l + dot(arrow, n)) / (l + 1.0), 0.0);
}
/// How much of the window a smooth surface shows, looking along `r`: the rougher it is and the
/// further away the glass, the softer the picture.
fn window_glint(w: Pane, p: vec3f, r: vec3f, rough: f32) -> f32 {
  let down = -dot(r, w.into);
  if (down < 0.02) { return 0.0; }
  let t = dot(p - w.mid, w.into) / down;
  if (t < 0.0) { return 0.0; }
  let q = p + r * t - w.mid;
  let hw = length(w.right);
  let hh = length(w.up);
  let soft = 0.015 + rough * t * 0.42;
  let x = dot(q, w.right) / hw;
  let y = abs(dot(q, w.up)) / hh;
  // Between two panes there is a bar. From far away it is lost.
  let one = 2.0 * hw / w.count;
  let bar = abs(fract((x + hw) / one + 0.5) - 0.5) * one;
  let bars = mix(1.0, smoothstep(0.05 - soft, 0.05 + soft, bar), step(1.5, w.count) * sat(1.4 - soft * 2.5 / one));
  return smoothstep(soft, -soft, abs(x) - hw) * smoothstep(soft, -soft, y - hh) * bars;
}
/// The sky over whatever stands on the far side of a window, or nothing for the room itself.
fn beyond(p: vec3f) -> vec3f {
  var c = vec3f(0.0);
  if (frame.street.x <= 0.0) { return c; }
  for (var i = 0; i < i32(frame.room.y); i++) {
    let w = pane(i);
    if (dot(p - w.mid, w.into) < -0.02) { c = max(c, w.col * frame.street.x); }
  }
  return c;
}
