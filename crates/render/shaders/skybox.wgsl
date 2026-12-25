// What is behind everything on this side of the crack: sun, moon and stars.

fn stars(dir: vec3f) -> vec3f {
  let a = abs(dir);
  var uv: vec2f;
  var f: f32;
  if (a.x > a.y && a.x > a.z) { uv = dir.yz / a.x; f = select(1.0, 2.0, dir.x > 0.0); }
  else if (a.y > a.z) { uv = dir.xz / a.y; f = select(3.0, 4.0, dir.y > 0.0); }
  else { uv = dir.xy / a.z; f = select(5.0, 6.0, dir.z > 0.0); }
  var c = vec3f(0.0);
  for (var k = 0.0; k < 2.0; k += 1.0) {
    let g = uv * (70.0 + 90.0 * k);
    let i = floor(g);
    let h = hash22(i + f * 37.0 + k * 91.0);
    let h2 = hash12(i * 1.7 + f * 11.0 + k * 3.0);
    let d = length(fract(g) - 0.2 - h * 0.6);
    let m = pow(h2, 14.0 - 4.0 * k);
    let tw = 0.75 + 0.25 * sin(frame.cam.w * (2.0 + h.x * 4.0) + h.y * 40.0);
    c += mix(vec3f(1.0, 0.78, 0.60), vec3f(0.65, 0.78, 1.0), h.x) * m * tw * smoothstep(0.11, 0.0, d);
  }
  // A band of unresolved stars.
  let band = exp(-sq(dot(dir, normalize(vec3f(0.55, 0.35, 0.75))) * 3.4));
  let n = textureSampleLevel(noise_tex, samp, dir.xz * 0.45 + dir.y * 0.21, 0.0);
  c += vec3f(0.55, 0.60, 0.95) * band * smoothstep(0.38, 0.85, n.r * 0.6 + n.b * 0.4) * 0.05;
  return c;
}

fn sky_full(dir: vec3f) -> vec3f {
  let base = sky(dir);
  let night = frame.sun_dir.w;
  let tr = transmittance(0.1, max(dir.y, 0.0));
  let above = smoothstep(-0.02, 0.05, dir.y);
  var space = vec3f(0.0);
  if (night > 0.01) { space += stars(dir) * night * 0.55; }
  // Moon: small, bright, cratered.
  let md = dot(dir, frame.moon_dir.xyz);
  let mr = 0.022;
  if (md > cos(mr)) {
    let t = (dir - frame.moon_dir.xyz * md) / mr;
    let k = textureSampleLevel(noise_tex, samp, t.xy * 0.35 + 0.5, 0.0);
    space = vec3f(0.85, 0.90, 1.0) * (0.55 + 0.7 * k.g) * 2.2 * (0.15 + night);
  }
  space += vec3f(0.45, 0.55, 0.85) * pow(sat(md), 220.0) * 0.10 * night;
  var c = base + space * tr * above * (1.0 - 0.94 * frame.breach.w);
  // Sun disc and corona.
  let sd = dot(dir, frame.sun_dir.xyz);
  let disc = smoothstep(0.99994, 0.99997, sd) * 900.0 + pow(sat(sd), 1800.0) * 14.0 + pow(sat(sd), 90.0) * 0.55;
  c += tr * disc * above * (1.0 - night) * (1.0 - frame.dawn.x);
  if (frame.dawn.x > 0.0) {
    // When it rises it is as large as everybody remembers it: a flat disc that one can look at, and
    // a broad glow over the place where it will come up.
    let off = length(dir - frame.sun_dir.xyz);
    let px = frame.cam_up.w * 2.0 * frame.size.w;
    let glow = vec3f(1.00, 0.52, 0.20) * (0.55 * exp(-off * 7.5) + 0.35 * exp(-off * 26.0)) * smoothstep(1.2, 2.6, frame.dawn.y);
    c += glow * frame.dawn.z * frame.dawn.x * smoothstep(-0.10, 0.02, dir.y);
    c = mix(c, vec3f(1.90, 1.62, 1.08) * frame.dawn.z, sat(0.5 + (0.0235 - off) / px) * smoothstep(0.0, 0.004, dir.y) * frame.dawn.x);
  }
  return c;
}
