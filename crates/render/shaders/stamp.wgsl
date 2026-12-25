// The stamp: BREACH in heavy narrow capitals inside a double frame. The letters are cut from boxes
// and never seen as pixels, however close one stands. A capital is 1 high and `CAP` wide.

const CAP: f32 = 0.60;
const STEM: f32 = 0.190;
const STAMP_HIGH: f32 = 0.350;   // half its height, where half its width is 1

/// Distance to a box between two corners, whose corners on the right are round, and with `all` the others too.
fn plate(p: vec2f, lo: vec2f, hi: vec2f, round_: f32, all: bool) -> f32 {
  let q = p - (lo + hi) * 0.5;
  let r = select(0.0, round_, all || q.x > 0.0);
  let d = abs(q) - (hi - lo) * 0.5 + r;
  return length(max(d, vec2f(0.0))) + min(max(d.x, d.y), 0.0) - r;
}
fn bar(p: vec2f, lo: vec2f, hi: vec2f) -> f32 { return plate(p, lo, hi, 0.0, false); }

fn capital(which: i32, p: vec2f) -> f32 {
  let stem = bar(p, vec2f(0.0), vec2f(STEM, 1.0));
  switch (which) {
    case 0: { // B
      let out = min(plate(p, vec2f(0.0), vec2f(CAP, 0.55), 0.20, false), plate(p, vec2f(0.0, 0.45), vec2f(CAP * 0.95, 1.0), 0.20, false));
      let holes = min(plate(p, vec2f(STEM, 0.155), vec2f(CAP - STEM, 0.425), 0.07, false), plate(p, vec2f(STEM, 0.580), vec2f(CAP * 0.95 - STEM, 0.845), 0.07, false));
      return max(out, -holes);
    }
    case 1: { // R
      let bowl = max(plate(p, vec2f(0.0, 0.43), vec2f(CAP, 1.0), 0.22, false), -plate(p, vec2f(STEM, 0.590), vec2f(CAP - STEM, 0.845), 0.08, false));
      let n = normalize(vec2f(0.50, 0.245));
      let leg = max(abs(dot(p - vec2f(0.385, 0.25), n)) - STEM * 0.50, abs(p.y - 0.25) - 0.25);
      return min(stem, min(bowl, leg));
    }
    case 2: { // E
      let bars = min(bar(p, vec2f(0.0, 0.835), vec2f(CAP * 0.93, 1.0)), bar(p, vec2f(0.0), vec2f(CAP * 0.93, 0.165)));
      return min(stem, min(bars, bar(p, vec2f(0.0, 0.425), vec2f(CAP * 0.82, 0.580))));
    }
    case 3: { // A
      let q = vec2f(abs(p.x - CAP * 0.5), p.y);
      let side = (q.x - mix(0.312, 0.132, p.y)) * 0.984;
      let legs = max(side, -(side + STEM * 0.98));
      return max(min(legs, max(side, abs(p.y - 0.27) - 0.080)), abs(p.y - 0.5) - 0.5);
    }
    case 4: { // C
      let ring = max(plate(p, vec2f(0.0), vec2f(CAP, 1.0), 0.23, true), -plate(p, vec2f(STEM, 0.165), vec2f(CAP - STEM, 0.835), 0.08, true));
      return max(ring, -bar(p, vec2f(CAP * 0.5, 0.375), vec2f(CAP + 0.2, 0.625)));
    }
    default: { // H
      return min(stem, min(bar(p, vec2f(CAP - STEM, 0.0), vec2f(CAP, 1.0)), bar(p, vec2f(0.0, 0.420), vec2f(CAP, 0.585))));
    }
  }
}

/// Distance to the ink. `p` runs from -1 to 1 across the stamp and to STAMP_HIGH up and down.
fn stamp_edge(p: vec2f) -> f32 {
  let h = STAMP_HIGH;
  let out = plate(p, vec2f(-1.0, -h), vec2f(1.0, h), 0.035, true);
  // A thick frame and a thin one inside of it.
  let frames = min(max(out, -(out + 0.034)), max(out + 0.052, -(out + 0.064)));
  let size = 0.392;
  let step_ = CAP + 0.115;
  let q = p / size + vec2f((step_ * 6.0 - 0.115) * 0.5, 0.5);
  let i = clamp(i32(floor((q.x + 0.0575) / step_)), 0, 5);
  return min(frames, capital(i, q - vec2f(f32(i) * step_, 0.0)) * size);
}
/// How much ink there is. It never lies quite evenly: thin in the middle of large areas, with specks
/// left out, and fatter along one side, where whoever stamped leaned on it.
fn stamp_ink(p: vec2f, px: f32, seed: f32) -> f32 {
  let n = textureSampleLevel(noise_tex, samp, p * 0.31 + seed, 0.0);
  let m = textureSampleLevel(noise_tex, samp, p * 1.70 + seed * 3.1, 0.0);
  let d = stamp_edge(p) + (m.g - 0.5) * 0.007 - 0.0022 * p.x;
  let full = sat(0.5 - d / max(px, 1e-5));
  let worn = smoothstep(0.635, 0.70, n.r * 0.50 + m.b * 0.50 + 0.05 * p.x) * smoothstep(0.0, -0.014, d);
  return full * (1.0 - 0.72 * worn);
}
