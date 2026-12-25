// The hour before and after sunrise (and the other way round in the evening). The slope of colours
// itself is painted in atmo.wgsl; here are the long flat banks of cloud over the horizon. The sun
// is still below them, so what burns is their underside.

// Body and underside in the grey light, in the rose and in the gold.
const BANK: array<vec3f, 5> = array<vec3f, 5>(
  vec3f(0.030, 0.040, 0.085), vec3f(0.155, 0.190, 0.270), vec3f(0.250, 0.170, 0.320), vec3f(0.640, 0.400, 0.420), vec3f(0.820, 0.840, 0.880));
const UNDER: array<vec3f, 5> = array<vec3f, 5>(
  vec3f(0.050, 0.075, 0.140), vec3f(0.320, 0.360, 0.420), vec3f(1.120, 0.400, 0.260), vec3f(1.420, 0.930, 0.440), vec3f(1.000, 0.980, 0.940));

fn bank_body() -> vec3f {
  let s = clamp(frame.dawn.y, 0.0, 3.999);
  return mix(BANK[i32(s)], BANK[i32(s) + 1], fract(s));
}
/// What burns: close to the sun gold when the others are still rose, and further round only grey.
fn bank_fire(sunward: f32) -> vec3f {
  let s = clamp(frame.dawn.y + 0.35 * smoothstep(0.90, 1.0, sunward), 0.0, 3.999);
  return mix(bank_body(), mix(UNDER[i32(s)], UNDER[i32(s) + 1], fract(s)), mix(0.30, 1.0, smoothstep(0.35, 0.95, sunward)));
}
// `q.x` runs once round the whole horizon from 0 to 1, `q.y` grows towards it.
fn bank_at(q: vec2f) -> f32 {
  let t = frame.cam.w * 0.0004;
  let a = textureSampleLevel(noise_tex, samp, vec2f(q.x * 2.0 + t, q.y * 0.155), 0.0).g;
  let b = textureSampleLevel(noise_tex, samp, vec2f(q.x * 6.0 - t, q.y * 0.430 + 0.37), 0.0).b;
  // Frayed at the edges, or one would see how coarse the noise is that they are cut from.
  let c = textureSampleLevel(noise_tex, samp, vec2f(q.x * 37.0, q.y * 2.300), 0.0).r;
  return a * 0.64 + b * 0.33 + c * 0.03;
}
/// Lays the banks over whatever is behind them.
fn banks(back: vec3f, dir: vec3f) -> vec3f {
  let k = frame.dawn.x;
  if (k <= 0.0 || dir.y < 0.006 || dir.y > 0.60) { return back; }
  let way = normalize(frame.sun_dir.xz + vec2f(1e-5, 0.0));
  let flat_ = normalize(dir.xz);
  let sunward = 0.5 + 0.5 * dot(flat_, way);
  let round_ = atan2(flat_.x * way.y - flat_.y * way.x, dot(flat_, way)) / TAU;
  // They lie in sheets high above, so the nearer the horizon, the closer together.
  let far = 1.0 / (dir.y + 0.050);
  let n = bank_at(vec2f(round_, far));
  // The same a little lower: where there is nothing yet, this is an underside.
  let below = bank_at(vec2f(round_, 1.0 / (max(dir.y - 0.012 - 0.045 * dir.y, 0.0) + 0.050)));
  let e = clamp(frame.cam_up.w * frame.size.w * far * far * 0.12, 0.004, 0.05);
  // Many low over the sea, fewer above, none overhead, and hardly any where the sun is not.
  let edge = 0.505 + 0.17 * smoothstep(0.05, 0.50, dir.y) + 0.05 * smoothstep(0.05, 0.0, dir.y) + 0.10 * smoothstep(0.80, 0.10, sunward);
  let on = smoothstep(edge - e, edge + e, n);
  if (on <= 0.0) { return back; }
  let body = bank_body();
  let fire = bank_fire(sunward);
  let lit = edge + 0.040 - below;
  var c = mix(body, mix(body, fire, 0.55), smoothstep(-0.020 - e, -0.020 + e, lit));
  c = mix(c, fire, smoothstep(0.022 - e, 0.022 + e, lit));
  // The lowest drown in the haze.
  let there = smoothstep(0.10, 0.50, k) * smoothstep(0.006, 0.040, dir.y) * smoothstep(0.60, 0.42, dir.y);
  return mix(back, c * frame.dawn.z, on * there);
}
