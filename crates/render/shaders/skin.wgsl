// What a body can be besides flesh and cloth: broken, with light in the cracks; folded out of
// paper; or a splinter of the other sky. Lives in the same module as scene.wgsl.

// ---- Cracks of light -----------------------------------------------------------

// A corner of the web: one to a cell, never far from the middle of it.
fn knot(c: vec3f) -> vec3f {
  let q = vec3f(dot(c, vec3f(127.1, 311.7, 74.7)), dot(c, vec3f(269.5, 183.3, 246.1)), dot(c, vec3f(113.5, 271.9, 124.6)));
  return fract(sin(q) * 43758.5453) * 0.62 + 0.19;
}
struct Web {
  line: f32,     // how far to the nearest crack, in cells
  cell: f32,     // a number for the piece one is on
  born: f32,     // and one for the crack itself: some come early, some late
};
// The borders between the pieces a body would fall into, as on broken china. The eight cells round
// the nearest corner of the grid are enough: nobody counts the cracks.
fn shatter(p: vec3f) -> Web {
  let base = floor(p - 0.5);
  var a = vec4f(0.0, 0.0, 0.0, 99.0);
  var b = a;
  var ia = base;
  var ib = base;
  for (var k = 0u; k < 8u; k++) {
    let c = base + vec3f(f32(k & 1u), f32((k >> 1u) & 1u), f32(k >> 2u));
    let q = c + knot(c) - p;
    let d = dot(q, q);
    if (d < a.w) { b = a; ib = ia; a = vec4f(q, d); ia = c; }
    else if (d < b.w) { b = vec4f(q, d); ib = c; }
  }
  let to = b.xyz - a.xyz;
  let line = dot((a.xyz + b.xyz) * 0.5, to) / max(length(to), 1e-4);
  return Web(line, hash12(ia.xy + ia.z * 17.3), hash12(ia.xy + ib.xy + (ia.z + ib.z) * 9.7));
}

struct Broken { col: vec3f, light: f32 };
/// The light in the cracks of a body at a place on it, given in the pose it was built in. They start
/// at the heart and run outwards: first a few long ones, then the many short ones between them. `k` is
/// their colour and how far they have got, `px` a pixel.
fn broken(p: vec3f, k: vec4f, size: f32, px: f32) -> Broken {
  // Finer on somebody small, coarser on a giant, but not as much coarser as he is bigger.
  let n = 5.0 / sqrt(max(size / 2.5, 0.4));
  let bend = vec3f(vnoise3(p * 9.0), vnoise3(p * 9.0 + 31.0), vnoise3(p * 9.0 + 67.0)) - 0.5;
  let long = shatter(p * vec3f(n, n * 0.62, n) + bend * 0.36);
  let short = shatter(p * vec3f(n, n * 0.85, n) * 2.3 + bend * 0.50 + 7.0);
  let far = distance(p * vec3f(1.0, 0.62, 1.0), vec3f(0.0, 0.78, 0.0)) / 0.86;
  let a = 0.10 + k.w * 1.18 - far * 0.92 - 0.30 * long.born;
  // One in three of the small ones never comes, or it would be a honeycomb.
  let b = select(-1.0, k.w * 1.25 - 0.28 - far * 0.85 - 0.30 * short.born, short.born > 0.34);
  let w1 = (0.0022 + 0.0052 * sat(a * 1.5) * mix(0.45, 1.30, long.born)) * smoothstep(0.0, 0.14, a) * n;
  let w2 = (0.0012 + 0.0022 * sat(b * 1.5)) * smoothstep(0.0, 0.14, b) * n * 2.3;
  if (a <= 0.0 && b <= 0.0) { return Broken(vec3f(0.0), 0.0); }
  let e = max(px * n, 1e-4);
  // White inside and their own colour along both lips. Thinner than a pixel they grow fainter, not fewer.
  let line1 = vec2f(sat(0.5 + (max(w1 * 0.55, e * 0.28) - long.line) / e) * sat(0.35 + w1 * 1.3 / e), sat(0.5 + (max(w1 * 1.45, e * 0.55) - long.line) / e) * sat(0.30 + w1 * 1.6 / e)) * step(0.0, a);
  let e2 = e * 2.3;
  let line2 = vec2f(sat(0.5 + (max(w2 * 0.50, e2 * 0.25) - short.line) / e2) * sat(0.20 + w2 * 1.2 / e2), sat(0.5 + (max(w2 * 1.40, e2 * 0.50) - short.line) / e2) * sat(0.25 + w2 * 1.4 / e2)) * step(0.0, b);
  let core = max(line1.x, line2.x);
  let lip = max(line1.y, line2.y);
  // What is left between them has the glow on it.
  let halo = exp(-long.line / (0.050 + 0.035 * k.w)) * sat(a * 2.5);
  let hue = k.rgb / max(max(k.r, max(k.g, k.b)), 1e-3);
  let beat = 0.90 + 0.10 * sin(frame.cam.w * 9.0 + far * 7.0);
  var c = hue * hue * 0.42 * halo;
  c = mix(c, hue * 1.15, lip);
  c = mix(c, mix(hue, vec3f(1.0), 0.80) * 1.9, core);
  // Towards the end whole pieces have gone, and one looks at the light itself.
  let hole = step(short.cell, (k.w - 0.70) * 0.50) * sat(0.5 + (short.line - w2 * 2.0) / e2) * step(0.0, b);
  c = mix(c, mix(hue, vec3f(1.0), 0.45) * 1.25, hole);
  return Broken(c * beat, max(max(0.40 * halo, lip), hole));
}

// ---- Paper ----------------------------------------------------------------------

/// Writing, too small to read: `q` in metres on the sheet, x along the lines.
fn writing(q: vec2f, px: f32) -> f32 {
  let row = q.y / 0.021;
  let id = floor(row);
  let h = hash12(vec2f(id, 3.0));
  // Paragraphs end somewhere, and there is a margin.
  let word = q.x / 0.034 + h * 9.0;
  let gap = step(hash12(vec2f(floor(word), id)), 0.84) * smoothstep(0.0, 0.07, fract(word)) * smoothstep(1.0, 0.90, fract(word));
  if (px > 0.0052) { return 0.0; }
  let x = q.x * 330.0 + h * 50.0;
  let pen = 0.5 + 0.17 * sin(x + 1.7 * sin(x * 0.37 + id)) * (0.55 + 0.85 * hash12(vec2f(floor(x / 6.2832), id)));
  let e = px / 0.021;
  let line = sat(0.5 + (0.052 - abs(fract(row) - pen)) / max(e, 0.02));
  // From further away a line of writing is a grey stroke.
  let stroke = 0.30 * smoothstep(0.24, 0.14, abs(fract(row) - 0.5));
  return mix(line, stroke, smoothstep(0.0011, 0.0024, px)) * gap * smoothstep(0.0052, 0.0034, px) * step(0.12, h);
}

struct Sheet { alb: vec3f, n: vec3f };
/// Turns a surface into folded paper: every facet flat, fibres in it, and ink on it.
fn sheet(alb: vec3f, w: vec3f, local: vec3f, px: f32) -> Sheet {
  // The crease between two facets is where the surface itself has one.
  let flat_ = normalize(cross(dpdy(w), dpdx(w)));
  let n = select(-flat_, flat_, dot(flat_, frame.cam.xyz - w) > 0.0);
  let own = cross(dpdy(local), dpdx(local));
  let o = own / max(length(own), 1e-9);
  // Lay the sheet out flat: the lines run across whatever way the facet leans.
  let up = select(vec3f(0.0, 1.0, 0.0), vec3f(0.0, 0.0, 1.0), abs(o.y) > 0.80);
  let x = normalize(cross(up, o) + vec3f(1e-5, 0.0, 0.0));
  let q = vec2f(dot(local, x), dot(local, cross(o, x)));
  let tone = floor(dot(abs(o), vec3f(5.0, 7.0, 3.0)) * 2.0 + 0.5);
  var c = mix(vec3f(0.905, 0.847, 0.745), alb, 0.35) * (0.965 + 0.05 * hash12(vec2f(tone, 5.0)));
  let fibre = vnoise3(vec3f(q.x * 900.0, q.y * 95.0, 3.0)) * 0.5 + vnoise3(vec3f(q.x * 120.0, q.y * 760.0, 8.0)) * 0.5;
  c *= 1.0 - 0.10 * smoothstep(0.60, 0.78, fibre) * smoothstep(0.0030, 0.0008, px);
  c = mix(c, vec3f(0.060, 0.055, 0.110), writing(q, px) * 0.72);
  return Sheet(c, n);
}

// ---- A splinter of the other sky ----------------------------------------------

/// Looks through a face of it. `rim` is how far it is to the edge of the face, in metres.
fn rift_face(w: vec3f, n: vec3f, rim: f32, face: f32) -> vec3f {
  let to = w - frame.cam.xyz;
  let z = length(to);
  let v = to / max(z, 1e-3);
  let night = frame.sun_dir.w;
  let px = max(fwidth(rim), 1e-5);
  // Every face bends the view its own way, so that each shows another piece of that sky. It is as deep
  // at noon as at midnight: that is what is wrong with these things.
  let into = normalize(v - n * 0.42);
  let deep = other_sky(into, n * 0.8 + w * 0.012, frame.cam_up.w * 2.0 * frame.size.w * 1.3, 1.0);
  var c = deep * mix(1.15, 1.30, night) + mix(vec3f(0.010, 0.022, 0.070), vec3f(0.004, 0.008, 0.030), night);
  // But they are glass, and the day lies on them: flat on the faces that are turned up, and thicker the
  // more one looks along them.
  let skim = 1.0 - abs(dot(v, n));
  c = mix(c, vec3f(0.42, 0.68, 0.88), (0.34 * smoothstep(0.28, 0.34, n.y) + 0.30 * smoothstep(0.62, 0.68, skim)) * (1.0 - 0.75 * night));
  let hue = mix(CYAN, VIOLET, smoothstep(-1.0, 5.0, sin(w.y * 0.7 + face * 1.9) * 2.0 + 1.2));
  let pen = max(0.016, px * 0.95);
  let line = sat(0.5 + (pen - rim) / px);
  let inner = sat(0.5 + (max(0.007, px * 0.5) - abs(rim - pen * 3.4)) / px) * smoothstep(40.0, 14.0, z);
  c = mix(c, hue * mix(0.55, 0.9, night), inner * 0.55);
  c += hue * mix(0.04, 0.16, night) * exp(-rim / 0.10);
  return mix(c, mix(hue, vec3f(1.0), 0.35) * mix(1.05, 1.9, night), line);
}
