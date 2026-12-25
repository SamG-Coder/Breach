// Lamps, near and far. A near one is in the list that every pixel goes through. There is no end to
// the far ones, so each lights only the pixels round it: a box is drawn about it, and what lies in
// the box is lit by the same rule. Nobody can tell where the one becomes the other.

struct Light {
  pos: vec4f,   // xyz, radius of influence
  col: vec4f,   // rgb intensity, source size
  more: vec4f,  // where its circle on the ground ends, if it ends; how much of a halo the air gives it
};

/// How strongly it arrives on something that looks `n`, all in all, over PI. `d2` is the square of
/// how far away it is, `nl` how directly it falls.
fn lamplight(li: Light, pos: vec3f, n: vec3f, d2: f32) -> f32 {
  let rad = li.pos.w;
  let win = sq(sat(1.0 - sq(d2 / (rad * rad))));
  let edge = li.more.x;
  if (edge <= 0.0) { return win / (d2 + li.col.w * li.col.w + 0.05); }
  // A lamp whose circle is a promise: it hardly weakens on the way out, and then it ends, with a
  // line that one can put one's toes on.
  let r = distance(pos.xz, li.pos.xz);
  let e = 0.03 + 0.0016 * distance(pos, frame.cam.xyz);
  let up = li.pos.y - pos.y;
  let calm = 1.0 / (up * up + r * r * 0.42 + li.col.w * li.col.w + 0.05);
  let inside = smoothstep(edge + e, edge - e, r);
  let line = smoothstep(0.16 + e, 0.05, abs(r - edge + 0.12)) * smoothstep(0.4, 0.7, n.y);
  return calm * (inside * (1.0 + 1.5 * line) + 0.07 * win * (1.0 - inside));
}

// ---- The far ones ---------------------------------------------------------------

@group(2) @binding(0) var<storage, read> wicks: array<Light>;

struct WOut {
  @builtin(position) pos: vec4f,
  @location(0) @interpolate(flat) id: u32,
};
@vertex fn vs_wick(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> WOut {
  // Unit cube as a 14-vertex strip, seen from inside, so that one can stand in it.
  let b = 1u << vi;
  let c = vec3f(f32((0x287au & b) != 0u), f32((0x02afu & b) != 0u), f32((0x31e3u & b) != 0u)) * 2.0 - 1.0;
  return WOut(frame.view_proj * vec4f(wicks[ii].pos.xyz + c * wicks[ii].pos.w, 1.0), ii);
}
@fragment fn fs_wick(v: WOut) -> @location(0) vec4f {
  let px = vec2i(v.pos.xy);
  let d = textureLoad(g_depth, px, 0);
  if (d <= 0.0) { discard; }
  let li = wicks[v.id];
  let pos = world_pos(v.pos.xy * frame.size.zw, d);
  let to = li.pos.xyz - pos;
  let d2 = dot(to, to);
  if (d2 > li.pos.w * li.pos.w) { discard; }
  let ga = textureLoad(g_albedo, px, 0);
  let gn = textureLoad(g_normal, px, 0);
  let gm = textureLoad(g_mat, px, 0);
  let n = oct_dec(gn.xy);
  let nl = dot(n, to / sqrt(d2));
  // Figures in two tones, everything else softly, as in `cel` and `fs`.
  let k = select(0.12 + 0.88 * smoothstep(-0.15, 0.60, nl), mix(0.22, 0.95, smoothstep(0.02, 0.18, nl)), gm.a > 0.018);
  let c = ga.rgb * li.col.rgb * lamplight(li, pos, n, d2) * k * (0.45 + 0.55 * ga.a) / PI;
  let to_eye = pos - frame.cam.xyz;
  let z = length(to_eye);
  return vec4f(c * (1.0 - fog_amount(frame.cam.xyz, to_eye / max(z, 1e-3), z)), 0.0);
}
