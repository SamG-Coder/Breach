// The land struck like scenery: pieces of it tip up round a hinge, with everything that grows on
// them. Things that stand there are carried by the processor (fold.rs); this is for whatever knows
// its place only in here: the ground, the grass, the water. Nobody asks unless something moves.

struct Turned {
  p: vec3f,
  piece: f32,   // which one took it along, 0 if none did
  gone: f32,
};
/// Where a point has got to that belongs to the land at `at`.
fn turned(p: vec3f, at: vec2f) -> Turned {
  for (var i = 0; i < i32(frame.folded.x); i++) {
    let h = frame.folds[i * 3];
    let o = frame.folds[i * 3 + 1];
    let t = frame.folds[i * 3 + 2];
    let q = at - h.xz;
    let across = dot(q, o.xz);
    if (across <= 0.0 || across > o.w || abs(dot(q, vec2f(-o.z, o.x))) > h.w) { continue; }
    let r = p - h.xyz;
    let a = dot(r.xz, o.xz);
    let b = vec2f(a * t.x - r.y * t.y, a * t.y + r.y * t.x);
    return Turned(p + vec3f(o.x * (b.x - a), b.y - r.y, o.z * (b.x - a)), f32(i + 1), t.z);
  }
  return Turned(p, 0.0, 0.0);
}
/// The same for a direction on that piece.
fn turned_way(n: vec3f, piece: f32) -> vec3f {
  let i = i32(piece + 0.5) - 1;
  let o = frame.folds[i * 3 + 1];
  let t = frame.folds[i * 3 + 2];
  let a = dot(n.xz, o.xz);
  let b = vec2f(a * t.x - n.y * t.y, a * t.y + n.y * t.x);
  return vec3f(n.x + o.x * (b.x - a), b.y, n.z + o.z * (b.x - a));
}
// Nowhere: all corners of what is gone lie in one point outside of the picture.
const NOWHERE: vec4f = vec4f(3.0, 3.0, 3.0, 1.0);
