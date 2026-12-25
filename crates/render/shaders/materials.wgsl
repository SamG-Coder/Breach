// Surface textures and terrain maps (group 1), and how to sample them.

@group(1) @binding(0) var m_albedo: texture_2d_array<f32>;
@group(1) @binding(1) var m_normal: texture_2d_array<f32>;
@group(1) @binding(2) var leaf_albedo: texture_2d_array<f32>;
@group(1) @binding(3) var leaf_normal: texture_2d_array<f32>;
@group(1) @binding(4) var t_height: texture_2d<f32>;
@group(1) @binding(5) var t_normal: texture_2d<f32>;
@group(1) @binding(6) var t_biome: texture_2d<f32>;
@group(1) @binding(7) var t_land: texture_2d_array<f32>;

// Texture repeats per metre, one per layer.
const LAYER_SCALE: array<f32, 16> = array<f32, 16>(
  0.42, 0.34, 0.36, 0.13, 0.42, 0.18, 0.52, 0.62, 0.75, 0.30, 0.55, 0.62, 0.60, 1.10, 6.50, 6.00);

struct Lay { alb: vec3f, h: f32, n: vec2f, r: f32, ao: f32 };

// Rock comes as slopes: how light a facet is, where its lit edge runs, how near a crack is.
// The borders are drawn here, so that they are clean lines right up close.
fn drawn_rock(h: f32, lip: f32, crack: f32, n: vec2f) -> Lay {
  let w = clamp(fwidth(h) * 0.8, 0.004, 0.25);
  let tone = 0.5 * (smoothstep(0.34 - w, 0.34 + w, h) + smoothstep(0.65 - w, 0.65 + w, h));
  let we = clamp(fwidth(lip) * 0.8, 0.010, 0.40);
  let wc = clamp(fwidth(crack) * 0.8, 0.010, 0.40);
  let ink = smoothstep(0.5 - wc, 0.5 + wc, crack);
  var c = mix(vec3f(0.245, 0.230, 0.275), vec3f(0.470, 0.440, 0.450), tone);
  c = mix(c, vec3f(0.640, 0.600, 0.560), smoothstep(0.5 - we, 0.5 + we, lip) * 0.6);
  c = mix(c, vec3f(0.115, 0.105, 0.160), ink * 0.85);
  return Lay(c, 0.35 + 0.45 * tone, n, 0.92, 1.0 - 0.3 * ink);
}
fn lay(layer: i32, uv: vec2f) -> Lay {
  let a = textureSample(m_albedo, samp, uv, layer);
  let b = textureSample(m_normal, samp, uv, layer);
  if (layer == 3) { return drawn_rock(a.a, b.z, 1.0 - b.w, b.xy * 2.0 - 1.0); }
  return Lay(a.rgb * a.rgb, a.a, b.xy * 2.0 - 1.0, b.z, b.w);
}
fn lay_grad(layer: i32, uv: vec2f, dx: vec2f, dy: vec2f) -> Lay {
  let a = textureSampleGrad(m_albedo, samp, uv, layer, dx, dy);
  let b = textureSampleGrad(m_normal, samp, uv, layer, dx, dy);
  if (layer == 3) { return drawn_rock(a.a, b.z, 1.0 - b.w, b.xy * 2.0 - 1.0); }
  return Lay(a.rgb * a.rgb, a.a, b.xy * 2.0 - 1.0, b.z, b.w);
}
fn lay_mix(a: Lay, b: Lay, k: f32) -> Lay {
  return Lay(mix(a.alb, b.alb, k), mix(a.h, b.h, k), mix(a.n, b.n, k), mix(a.r, b.r, k), mix(a.ao, b.ao, k));
}
// Blends by weight, letting the taller texture win where they meet.
fn lay_over(a: Lay, b: Lay, w: f32) -> Lay {
  let k = smoothstep(0.32, 0.68, w + (b.h - a.h) * 0.55 * (1.0 - abs(2.0 * w - 1.0)));
  return lay_mix(a, b, k);
}

fn height_at(p: vec2f) -> f32 {
  let f = (p + WORLD * 0.5) * (GRID / WORLD);
  let i = floor(f);
  let t = f - i;
  let m = vec2i(i32(GRID) - 1);
  let c = vec2i(i);
  let a = textureLoad(t_height, clamp(c, vec2i(0), m), 0).r;
  let b = textureLoad(t_height, clamp(c + vec2i(1, 0), vec2i(0), m), 0).r;
  let d = textureLoad(t_height, clamp(c + vec2i(0, 1), vec2i(0), m), 0).r;
  let e = textureLoad(t_height, clamp(c + vec2i(1, 1), vec2i(0), m), 0).r;
  return mix(mix(a, b, t.x), mix(d, e, t.x), t.y);
}
fn ground_normal(p: vec2f) -> vec3f {
  let n = textureSampleLevel(t_normal, samp_clamp, (p + WORLD * 0.5) / WORLD + 0.5 / GRID, 0.0).xy;
  return vec3f(n.x, sqrt(max(1.0 - dot(n, n), 0.01)), n.y);
}
// The same over a wider reach: the lie of the land without its wrinkles.
fn broad_normal(p: vec2f, r: f32) -> vec3f {
  let x = height_at(p - vec2f(r, 0.0)) - height_at(p + vec2f(r, 0.0));
  let z = height_at(p - vec2f(0.0, r)) - height_at(p + vec2f(0.0, r));
  return normalize(vec3f(x, 2.0 * r, z));
}
fn biome_at(p: vec2f) -> vec4f {
  return textureSampleLevel(t_biome, samp_clamp, (p + WORLD * 0.5) / WORLD, 0.0);
}
// What the ground is like: `ground.rs` says it, in two maps. The first holds the colour of the grass and
// how tall it stands (0.5 is knee-high), the second red rock, pages, ash and paving.
fn land_at(p: vec2f, map: i32) -> vec4f {
  return textureSampleLevel(t_land, samp_clamp, (p + WORLD * 0.5) / WORLD, map, 0.0);
}
// Rock the way a cake is cut: layers of unequal thickness that dip and swell a little, each with a dark
// seam at its foot and a bright lip on top. Pale stone, or red and ochre and white, or slate.
fn strata(p: vec3f, red: f32, ash: f32) -> vec3f {
  let a = textureSampleLevel(noise_tex, samp, p.xz / 380.0, 2.0);
  let b = textureSampleLevel(noise_tex, samp, vec2f(p.x + p.z * 0.7, p.y * 0.35) / 23.0, 0.0);
  let y = p.y + (a.r - 0.5) * 22.0 + (b.g - 0.5) * 1.3;
  // Two sets of layers, thick ones and thin ones between them.
  let t = y / 5.3;
  let i = floor(t);
  let f = t - i;
  let h = hash22(vec2f(i, 3.7));
  let cut = 0.38 + 0.40 * h.y;
  let thin = f > cut;
  let k = fract(h.x * 1.7 + select(0.0, 0.37, thin));
  let w = clamp(fwidth(t) * 0.9, 0.006, 0.45);
  let edge = min(select(f, f - cut, thin), 1.0);
  let top = select(cut - f, 1.0 - f, thin);
  var warm = mix(vec3f(0.420, 0.128, 0.070), vec3f(0.560, 0.222, 0.092), step(0.26, k));
  warm = mix(warm, vec3f(0.690, 0.400, 0.150), step(0.52, k));
  warm = mix(warm, vec3f(0.800, 0.690, 0.530), step(0.80, k));
  var pale = mix(vec3f(0.455, 0.385, 0.315), vec3f(0.585, 0.505, 0.390), step(0.30, k));
  pale = mix(pale, vec3f(0.690, 0.630, 0.520), step(0.62, k));
  let slate = mix(vec3f(0.165, 0.175, 0.215), vec3f(0.290, 0.300, 0.330), step(0.45, k));
  var c = mix(mix(pale, warm, red), slate, ash);
  // From afar the seams run together.
  let near = smoothstep(0.42, 0.10, w);
  c *= 1.0 - 0.42 * near * smoothstep(0.05 + w, 0.05 - w, edge);
  c *= 1.0 + 0.20 * near * smoothstep(0.075 + w, 0.075 - w, top);
  return c;
}
// Shared so that blades of grass and the ground under them agree at a distance.
fn grass_color(p: vec2f) -> vec3f {
  let own = land_at(p, 0).rgb;
  let c = own * own;
  let a = textureSampleLevel(noise_tex, samp, p / 210.0, 0.0);
  let b = textureSampleLevel(noise_tex, samp, p / 37.0 + 0.21, 0.0);
  // Three pots of paint, laid on in patches with a clean edge: as it is, paler, and deeper.
  let k = mix(c, c * vec3f(1.10, 1.16, 1.20) + vec3f(0.050, 0.046, 0.016), smoothstep(0.545, 0.595, a.r * 0.65 + b.g * 0.35) * 0.85);
  return mix(k, c * vec3f(0.70, 0.62, 0.60), smoothstep(0.450, 0.400, a.g * 0.8 + b.b * 0.2) * 0.85);
}

// Normal mapping without stored tangents (after Mikkelsen).
fn perturb(n: vec3f, p: vec3f, uv: vec2f, t: vec2f, strength: f32) -> vec3f {
  let dp1 = dpdx(p);
  let dp2 = dpdy(p);
  let du1 = dpdx(uv);
  let du2 = dpdy(uv);
  let a = cross(dp2, n);
  let b = cross(n, dp1);
  let tt = a * du1.x + b * du2.x;
  let bb = a * du1.y + b * du2.y;
  let s = 1.0 / sqrt(max(max(dot(tt, tt), dot(bb, bb)), 1e-20));
  return normalize(n + (tt * t.x + bb * t.y) * s * strength);
}
