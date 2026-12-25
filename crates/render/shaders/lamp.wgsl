// Lamps, near and far. A near one is in the list that every pixel goes through. There is no end to
// the far ones, so each lights only the pixels round it: a box is drawn about it, and what lies in
// the box is lit by the same rule. Nobody can tell where the one becomes the other.

struct Light {
  pos: vec4f,   // xyz, radius of influence
  col: vec4f,   // rgb intensity, source size
  more: vec4f,  // where its circle on the ground ends, if it ends; how much of a halo the air gives it
};
@group(1) @binding(9) var lamp_sum: texture_2d<f32>;    // what the far ones add up to (frame.folded.w: if there are any)
@group(1) @binding(10) var lamp_way: texture_2d<f32>;   // and, for figures, from where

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

/// Many lamps make a place warmer, not whiter. What all of them give together (over PI) is added up
/// first and bent here, with its hue untouched: as it is up to about half of what paper needs to be
/// white, and never more than a fifth above that, however many people bring a light.
fn together(e: vec3f) -> vec3f {
  let x = max(e.r, max(e.g, e.b)) / on_screen();
  let knee = 0.50;
  let cap = 1.20;
  if (x <= knee) { return e; }
  return e * (cap - (cap - knee) * exp((knee - x) / (cap - knee))) / x;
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
// They are not painted yet, only added up: how much light there is, and where most of it comes from.
struct Sum {
  @location(0) light: vec4f,
  @location(1) way: vec4f,
};
@fragment fn fs_wick(v: WOut) -> Sum {
  let px = vec2i(v.pos.xy);
  let d = textureLoad(g_depth, px, 0);
  if (d <= 0.0) { discard; }
  let li = wicks[v.id];
  let pos = world_pos(v.pos.xy * frame.size.zw, d);
  let to = li.pos.xyz - pos;
  let d2 = dot(to, to);
  if (d2 > li.pos.w * li.pos.w) { discard; }
  let way = to / sqrt(d2);
  if (textureLoad(g_mat, px, 0).a > 0.018) {
    // A figure wants to know the way as well: it has one light side and one dark one.
    let e = li.col.rgb * lamplight(li, pos, vec3f(0.0), d2 + 0.30) / PI;
    return Sum(vec4f(e, 0.0), vec4f(way * lum(e), 0.0));
  }
  let n = oct_dec(textureLoad(g_normal, px, 0).xy);
  let k = 0.12 + 0.88 * smoothstep(-0.15, 0.60, dot(n, way));
  return Sum(vec4f(li.col.rgb * lamplight(li, pos, n, d2) * k / PI, 0.0), vec4f(0.0));
}
