// The heaps of cloud. What they look like is painted once at start-up (cumulus.wgsl); here they are
// hung up and lit.

// Clouds hang at the back like painted flats, a few pictures used again and again, but every
// one is lit by the real sun, in three tones with a clean edge.
const CLOUDS: i32 = 26;
fn clouds(back: vec3f, dir: vec3f) -> vec3f {
  let cover = frame.moon_dir.w;
  if (dir.y < -0.06 || (frame.ambient.w > 0.5 && frame.room.x <= 0.0)) { return back; }
  let night = frame.sun_dir.w;
  let t = frame.cam.w;
  let l = frame.light_dir.xyz;
  let lc = frame.light_col.rgb;
  let side = normalize(vec3f(dir.x, 0.0, dir.z) + vec3f(1e-5, 0.0, 0.0));
  let air = sky(normalize(vec3f(side.x, 0.24, side.z)));
  let unit = max(0.26 * lum(lc), lum(air) * mix(1.0, 2.0, night));
  let warm = lc / max(max(lc.r, lc.g), max(lc.b, 1e-4));
  let light = mix(mix(vec3f(0.96, 0.99, 1.00), warm, 0.55) * 0.96, vec3f(0.30, 0.66, 0.92), night);
  let shade = light * vec3f(0.34, 0.45, 0.56) + air / unit * 0.40;
  let mid = mix(shade, light, 0.58);
  let toward = pow(sat(dot(dir, l)), 7.0);
  var c = back;

  let q = dir.xz / (dir.y + 0.16);
  let el = asin(clamp(dir.y, -1.0, 1.0));
  let az = atan2(dir.x, dir.z);
  let px = frame.cam_up.w * 2.0 * frame.size.w;
  let along = dot(l, vec3f(side.z, 0.0, -side.x));
  let sun = normalize(vec3f(along, l.y + 0.30, -dot(l, side)));
  // At night the crack is their lamp, too: whatever hangs near it has a cold edge.
  let rift = normalize(vec3f(dot(RIFT, vec3f(side.z, 0.0, -side.x)), RIFT.y, 0.25 - dot(RIFT, side)));
  let rift_col = mix(CYAN, VIOLET, 0.35) * night * min(frame.breach.x, 1.5) * smoothstep(0.30, 0.95, dot(dir, RIFT)) * 0.85;
  // At sunrise they take the colours of the banks: dark against the light, burning from below.
  let dawn = frame.dawn.x;
  let sunward = 0.5 + 0.5 * dot(side.xz, normalize(frame.sun_dir.xz + vec2f(1e-5, 0.0)));
  let body = bank_body();
  let fire = bank_fire(sunward);
  let low = normalize(vec3f(dot(frame.sun_dir.xyz, vec3f(side.z, 0.0, -side.x)) * 1.1, -0.50, 0.15 - 0.60 * dot(frame.sun_dir.xyz, side)));
  for (var i = 0; i < CLOUDS; i++) {
    let f = f32(i);
    let k = f / f32(CLOUDS - 1);
    let h = hash22(vec2f(f * 1.37, 3.7));
    let g = hash22(vec2f(f * 2.11, 9.1));
    // The far ones come first: low over the horizon, wide and pale.
    let grow = smoothstep(g.x * 0.75, g.x * 0.75 + 0.22, cover);
    if (grow <= 0.0) { continue; }
    let foot = mix(0.055, 0.46, k * k) + 0.06 * h.y;
    let size = mix(0.24, 0.46, h.x) * mix(1.20, 0.70, k) * mix(0.4, 1.0, grow);
    if (el <= foot || el >= foot + size) { continue; }
    // They drift, and before the crack they part: it would not let anything lie in front of it.
    var at = f * 2.39996 + t * mix(0.0004, 0.0012, k) - RIFT_AZ;
    at -= TAU * round(at / TAU);
    let shy = sat(frame.breach.x);
    // Whoever has to change sides melts away and gathers again over there.
    let whole = mix(1.0, smoothstep(0.02, 0.14, abs(at)), shy);
    at += sign(at) * 0.60 * shy * exp(-sq(at / 0.42));
    let w = size * (0.25 + 0.75 * whole);
    let y = (el - foot) / w;
    if (y >= 1.0 || whole <= 0.0) { continue; }
    var x = az - RIFT_AZ - at;
    x = (x - TAU * round(x / TAU)) * cos(foot + 0.12) / w;
    if (abs(x) >= 1.0) { continue; }
    let turn = select(-1.0, 1.0, g.y > 0.5);
    let s = textureSampleLevel(cloud_pics, samp_clamp, vec2f(x * turn * 0.5 + 0.5, 1.0 - y), i % 6, max(log2(px * 512.0 / w), 0.0));
    let a = smoothstep(0.42, 0.58, s.a);
    if (a <= 0.0) { continue; }
    let nxy = (s.xy * 2.0 - 1.0) * vec2f(turn, 1.0);
    let n = vec3f(nxy, sqrt(max(1.0 - dot(nxy, nxy), 0.0)));
    let d = dot(n, sun) + (s.z - 0.5) * 0.34 + y * 0.18;
    var p = mix(shade, mid, smoothstep(0.16, 0.23, d));
    p = mix(p, light, smoothstep(0.54, 0.61, d));
    // Against the light the rims burn.
    p += warm * 0.55 * toward * smoothstep(0.75, 0.52, s.a);
    p += rift_col * smoothstep(0.40, 0.47, dot(n, rift) + (s.z - 0.5) * 0.3);
    // The foot melts into the haze, and so does distance.
    p = mix(p * unit, air, (1.0 - k) * 0.42 + 0.50 * smoothstep(0.30, 0.02, y));
    if (dawn > 0.0) {
      let b = dot(n, low) + (0.5 - s.z) * 0.30;
      var m = mix(body * 0.80, body * 1.08, smoothstep(0.02, 0.08, dot(n, vec3f(0.0, 0.9, 0.3)) + (s.z - 0.5) * 0.4 - 0.25));
      m = mix(m, mix(body, fire, 0.62), smoothstep(0.30, 0.36, b));
      m = mix(m, fire, max(smoothstep(0.58, 0.63, b), smoothstep(0.72, 0.60, s.a) * smoothstep(0.55, 0.95, sunward)));
      p = mix(p, mix(m * frame.dawn.z, air, (1.0 - k) * 0.30 + 0.25 * smoothstep(0.14, 0.02, y)), dawn);
    }
    c = mix(c, p, a);
  }
  // Rain: one grey sheet with a few broad strokes in it.
  let sheet = smoothstep(0.70, 0.95, cover);
  if (sheet > 0.0) {
    let s2 = textureSampleLevel(noise_tex, samp, q * vec2f(0.05, 0.11) + t * 0.0015, 1.0).g;
    let grey = (lum(air) * vec3f(0.62, 0.68, 0.80) + air * 0.15) * (0.80 + 0.12 * smoothstep(0.47, 0.51, s2) + 0.12 * smoothstep(0.58, 0.62, s2));
    c = mix(c, grey, sheet * 0.94);
  }
  return c;
}
