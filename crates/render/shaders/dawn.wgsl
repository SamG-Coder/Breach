// The hour before and after sunrise (and the other way round in the evening). The slope of colours
// itself is painted in atmo.wgsl; here are the long flat banks of cloud over the horizon. The sun
// is still below them, so what burns is their underside.

// Body and underside in the grey light, in the rose and in the gold.
const BANK: array<vec3f, 5> = array<vec3f, 5>(
  vec3f(0.030, 0.040, 0.085), vec3f(0.155, 0.190, 0.270), vec3f(0.250, 0.170, 0.320), vec3f(0.640, 0.400, 0.420), vec3f(0.820, 0.840, 0.880));
const UNDER: array<vec3f, 5> = array<vec3f, 5>(
  vec3f(0.050, 0.075, 0.140), vec3f(0.320, 0.360, 0.420), vec3f(1.120, 0.400, 0.260), vec3f(1.420, 0.930, 0.440), vec3f(1.000, 0.980, 0.940));

fn bank_at(q: vec2f) -> f32 {
  let t = frame.cam.w * 0.0009;
  let a = textureSampleLevel(noise_tex, samp, vec2f(q.x * 0.021 + t, q.y * 0.155), 0.0).g;
  let b = textureSampleLevel(noise_tex, samp, vec2f(q.x * 0.067 - t, q.y * 0.430 + 0.37), 0.0).b;
  return a * 0.66 + b * 0.34;
}
/// Lays the banks over whatever is behind them.
fn banks(back: vec3f, dir: vec3f) -> vec3f {
  let k = frame.dawn.x;
  if (k <= 0.0 || dir.y < 0.006 || dir.y > 0.60) { return back; }
  let way = normalize(frame.sun_dir.xz + vec2f(1e-5, 0.0));
  let flat_ = normalize(dir.xz);
  let sunward = 0.5 + 0.5 * dot(flat_, way);
  // They lie in one sheet high above, so that they run together towards the horizon.
  let far = 1.0 / (dir.y + 0.050);
  let q = vec2f(dot(dir.xz, vec2f(-way.y, way.x)), dot(dir.xz, way)) * far;
  let n = bank_at(q);
  // The same a little lower: where there is nothing yet, this is an underside.
  let low = 1.0 / (max(dir.y - 0.012 - 0.045 * dir.y, 0.0) + 0.050);
  let below = bank_at(vec2f(q.x, dot(dir.xz, way) * low));
  let e = clamp(frame.cam_up.w * frame.size.w * far * far * 0.10, 0.002, 0.05);
  // Many low over the sea, fewer above, none overhead.
  let edge = 0.505 + 0.17 * smoothstep(0.05, 0.50, dir.y) + 0.05 * smoothstep(0.05, 0.0, dir.y) + 0.05 * (1.0 - sunward);
  let on = smoothstep(edge - e, edge + e, n);
  if (on <= 0.0) { return back; }
  let s = clamp(frame.dawn.y, 0.0, 3.999);
  let i = i32(s);
  let body = mix(BANK[i], BANK[i + 1], fract(s));
  var fire = mix(UNDER[i], UNDER[i + 1], fract(s));
  // Close to the sun they are gold when the others are still rose, and further round only grey.
  fire = mix(mix(body, fire, 0.35), fire, smoothstep(0.35, 0.95, sunward));
  let lit = edge + 0.040 - below;
  var c = mix(body, mix(body, fire, 0.55), smoothstep(-0.020 - e, -0.020 + e, lit));
  c = mix(c, fire, smoothstep(0.022 - e, 0.022 + e, lit));
  // The lowest drown in the haze.
  let there = k * smoothstep(0.006, 0.040, dir.y) * smoothstep(0.60, 0.42, dir.y);
  return mix(back, c * frame.dawn.z, on * there * 0.96);
}
