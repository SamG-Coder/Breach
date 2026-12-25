//! What one walks on: flags, setts, gutter and kerb of the Avenue, the rings of World's End, the milestones,
//! and a bridge that goes on for a while.
//!
//! Every stone is a stone: a convex outline with a worn edge, a colour of its own and a little to one side.
//! From thirty metres on it is only its top, from a hundred on the road is a few strips of paint.

use super::{bare, dressed, v2, v3};
use crate::math::*;
use crate::mesh::*;
use crate::scene::{Model, Part};
use glam::{Quat, Vec2, Vec3};

/// The road is laid in pieces this long, and a pair of lamps stands in the middle of each.
pub const PIECE: f32 = 13.92;
/// From the middle to the kerb, and to the far side of it.
pub const KERB: f32 = 7.95;
pub const KERB_OUT: f32 = 8.40;
/// How high the kerb stands above the road.
pub const KERB_UP: f32 = 0.15;
/// The same two for the ring round World's End.
pub const RING: f32 = 21.95;
pub const RING_OUT: f32 = 22.42;
/// How high the stones lie above the ground they are bedded in.
pub const TOP: f32 = 0.030;

const FLAGS: [u32; 5] = [0xdfd4c0, 0xd6cdbd, 0xe6dcc8, 0xcdc5b8, 0xdacbb2];
const SETTS: [u32; 6] = [0xb7b0a6, 0xaaa6a4, 0xc0b6a5, 0xa09ca0, 0xb4a896, 0x97939a];
const FOOTWAY: [u32; 4] = [0xd0c8ba, 0xc6beb2, 0xd8ceba, 0xbfb9b2];
const DARK: [u32; 3] = [0x716d78, 0x7b7680, 0x69666f];
const WHITE: [u32; 3] = [0xfaf5e8, 0xf4eee0, 0xf8f0dc];
const KERBSTONE: [u32; 3] = [0xa59d93, 0x9b958f, 0xaea394];

/// A stone in its bed.
#[derive(Clone)]
struct Stone {
    /// Seen from above, so that its top looks up: first along z, then along x.
    shape: Vec<Vec2>,
    top: f32,
    color: Vec3,
    /// How much of its edge has been worn off.
    worn: f32,
    /// None lies quite level.
    lean: Vec2,
    /// Which piece of the paint it has got.
    grain: Vec2,
    crack: bool,
}

impl Stone {
    fn new(r: &mut Rng, shape: Vec<Vec2>, colors: &[u32], shade: f32) -> Stone {
        let color = hex(*r.pick(colors)) * shade * r.range(0.93, 1.05);
        Stone { shape, top: TOP + r.s() * 0.004, color, worn: r.range(0.016, 0.030), lean: v2(r.s(), r.s()) * 0.010, grain: v2(r.f(), r.f()) * 9.0, crack: r.chance(0.10) }
    }
    fn mid(&self) -> Vec2 {
        self.shape.iter().sum::<Vec2>() / self.shape.len() as f32
    }
    fn mat(&self) -> Mat {
        Mat::new(self.color, layer::PLASTER, 0.93)
    }
    fn lay(&self, b: &mut Builder, fine: bool) {
        let mid = self.mid();
        let y = |p: Vec2| self.top + (p - mid).dot(self.lean);
        let up = v3(-self.lean.x, 1.0, -self.lean.y).normalize();
        let n = self.shape.len();
        b.with(self.mat());
        let rim = if fine { self.worn } else { 0.0 };
        let inner: Vec<Vec2> = self.shape.iter().map(|p| *p + (mid - *p).normalize_or_zero() * rim * 1.4).collect();
        let top: Vec<u32> = inner.iter().map(|q| b.vert(v3(q.x, y(*q), q.y), up, *q * 1.9 + self.grain)).collect();
        if n % 2 == 0 {
            for i in 0..n / 2 - 1 {
                b.quad_idx(top[i], top[i + 1], top[n - 2 - i], top[n - 1 - i]);
            }
        } else {
            (1..n - 1).for_each(|k| b.tri(top[0], top[k], top[k + 1]));
        }
        if !fine {
            return;
        }
        for k in 0..n {
            let (p, q, a, c) = (self.shape[k], self.shape[(k + 1) % n], inner[k], inner[(k + 1) % n]);
            let out = v3(-(q - p).y, 0.0, (q - p).x).normalize_or(Vec3::Y);
            let nn = (out * 0.72 + Vec3::Y * 0.70).normalize();
            let low = self.top - rim * 1.1;
            let ids = [(p, low), (q, low), (c, y(c)), (a, y(a))].map(|(p, y)| b.vert(v3(p.x, y, p.y), nn, p * 1.9 + self.grain));
            b.quad_idx(ids[0], ids[1], ids[2], ids[3]);
        }
        if self.crack {
            // Broken once, and laid again as if nothing had happened.
            let i = (self.grain.x * 7.0) as usize % n;
            let (p, q) = ((inner[i] + inner[(i + 1) % n]) * 0.5, (inner[(i + n / 2) % n] + inner[(i + n / 2 + 1) % n]) * 0.5);
            let side = (q - p).perp() * 0.09;
            let line = [p, p.lerp(q, 0.34) + side, p.lerp(q, 0.62) - side * 0.6, q];
            b.with(self.mat().tint(0.42));
            for w in line.windows(2) {
                let e = (w[1] - w[0]).perp().normalize_or_zero() * 0.006;
                flat_patch(b, &[w[0] - e, w[0] + e, w[1] + e, w[1] - e], self.top + 0.006);
            }
        }
    }
}

/// A piece of paint on the ground, whichever way round its corners come.
fn flat_patch(b: &mut Builder, p: &[Vec2], y: f32) {
    let area: f32 = (0..p.len()).map(|i| p[i].perp_dot(p[(i + 1) % p.len()])).sum();
    let ids: Vec<u32> = if area > 0.0 { p.iter().rev().collect::<Vec<_>>() } else { p.iter().collect() }.into_iter().map(|q| b.vert(v3(q.x, y, q.y), Vec3::Y, *q)).collect();
    (1..ids.len() - 1).for_each(|k| b.tri(ids[0], ids[k], ids[k + 1]));
}

/// Fills a strip of the road from `z0` to `z1` with `rows` rows of `wide` stones. Every other row begins with
/// half a stone.
fn strip(r: &mut Rng, (z0, z1): (f32, f32), rows: usize, wide: usize, gap: f32, mut stone: impl FnMut(&mut Rng, Vec<Vec2>)) {
    let deep = PIECE / rows as f32;
    let cuts: Vec<f32> = (0..=rows).map(|i| if i == 0 || i == rows { i as f32 * deep } else { (i as f32 + r.s() * 0.10) * deep }).collect();
    let w = (z1 - z0) / wide as f32;
    for i in 0..rows {
        let shift = if i % 2 == 0 || wide == 1 { 0.0 } else { 0.5 };
        let mut at = vec![z0];
        at.extend((1..wide + (shift > 0.0) as usize).map(|k| z0 + (k as f32 - shift + r.s() * 0.11) * w));
        at.push(z1);
        for q in at.windows(2) {
            let g = gap * 0.5;
            let mut c = |x: f32, z: f32| v2(x + r.s() * g * 0.7, z + r.s() * g * 0.7);
            let shape = vec![c(cuts[i] + g, q[0] + g), c(cuts[i] + g, q[1] - g), c(cuts[i + 1] - g, q[1] - g), c(cuts[i + 1] - g, q[0] + g)];
            stone(r, shape);
        }
    }
}

/// Every stone of a piece of road but its kerb. Its local x runs along the Avenue, from 0 to [`PIECE`].
fn road(seed: u64) -> Vec<Stone> {
    let mut r = Rng::new(seed);
    let mut out = vec![];
    // Down the middle the big pale ones, laid for two people side by side.
    strip(&mut r, (-1.62, 1.62), 13, 3, 0.030, |r, s| out.push(Stone::new(r, s, &FLAGS, 1.0)));
    for s in [-1.0f32, 1.0] {
        let span = |a: f32, b: f32| if s > 0.0 { (a, b) } else { (-b, -a) };
        strip(&mut r, span(1.62, 1.86), 17, 1, 0.026, |r, s| out.push(Stone::new(r, s, &DARK, 1.0)));
        strip(&mut r, span(1.86, 5.20), 26, 5, 0.036, |r, s| {
            let shade = r.range(0.88, 1.04);
            out.push(Stone::new(r, s, &SETTS, shade))
        });
        strip(&mut r, span(5.20, 5.44), 17, 1, 0.026, |r, s| out.push(Stone::new(r, s, &DARK, 1.0)));
        // Where he walks, and has walked, the stones have become paler.
        strip(&mut r, span(5.44, 7.46), 18, 2, 0.030, |r, q| {
            let near = q.iter().map(|p| p.y.abs()).sum::<f32>() / 4.0 < 6.45;
            out.push(Stone::new(r, q, if near { &FLAGS } else { &FOOTWAY }, if near { 0.97 } else { 1.0 }))
        });
        strip(&mut r, span(7.46, KERB), 13, 1, 0.022, |r, s| {
            let q = Stone::new(r, s, &DARK, 1.12);
            out.push(Stone { top: q.top - 0.016, ..q })
        });
    }
    out
}

/// What is between the stones: earth, and moss where nobody treads.
fn bed(b: &mut Builder, seed: u64, clip: &dyn Fn(Vec2) -> bool) {
    const N: [usize; 2] = [10, 14];
    let at = |i: usize, j: usize| v2(PIECE * i as f32 / N[0] as f32, lerp(-KERB, KERB, j as f32 / N[1] as f32));
    let mut ids = vec![];
    for i in 0..=N[0] {
        for j in 0..=N[1] {
            let p = at(i, j);
            let worn = smoothstep(2.4, 0.6, p.y.abs()).max(smoothstep(0.9, 0.2, (p.y.abs() - 6.0).abs()));
            let moss = smoothstep(-0.15, 0.35, noise2(p.x * 0.42 * TAU / PIECE * 2.0, p.y * 0.40, seed as u32 + 70)) * (1.0 - 0.8 * worn);
            b.with(Mat::new(hex(0x4d453f).lerp(hex(0x5d6b2f), moss), layer::NONE, 0.95));
            ids.push(b.vert(v3(p.x, 0.004, p.y), Vec3::Y, p));
        }
    }
    let k = |i: usize, j: usize| ids[i * (N[1] + 1) + j];
    for i in 0..N[0] {
        for j in 0..N[1] {
            if clip((at(i, j) + at(i + 1, j + 1)) * 0.5) {
                b.quad_idx(k(i, j), k(i, j + 1), k(i + 1, j + 1), k(i + 1, j));
            }
        }
    }
}

/// A block with a worn edge round its top, standing on `foot`. `mat` gets the number of a side, or nothing for
/// the top and its edge.
fn block(b: &mut Builder, shape: &[Vec2], top: f32, foot: f32, worn: f32, mat: &dyn Fn(Option<usize>) -> Mat) {
    let n = shape.len();
    let mid = shape.iter().sum::<Vec2>() / n as f32;
    let inner: Vec<Vec2> = shape.iter().map(|p| *p + (mid - *p).normalize_or_zero() * worn * 1.4).collect();
    b.with(mat(None));
    let ids: Vec<u32> = inner.iter().map(|q| b.vert(v3(q.x, top, q.y), Vec3::Y, *q * 1.7)).collect();
    if n % 2 == 0 {
        (0..n / 2 - 1).for_each(|i| b.quad_idx(ids[i], ids[i + 1], ids[n - 2 - i], ids[n - 1 - i]));
    } else {
        (1..n - 1).for_each(|k| b.tri(ids[0], ids[k], ids[k + 1]));
    }
    for k in 0..n {
        let (p, q, a, c) = (shape[k], shape[(k + 1) % n], inner[k], inner[(k + 1) % n]);
        let out = v3(-(q - p).y, 0.0, (q - p).x).normalize_or(Vec3::Y);
        let long = p.distance(q);
        if worn > 0.0 {
            b.with(mat(None));
            let nn = (out * 0.72 + Vec3::Y * 0.70).normalize();
            let e = [(p, top - worn), (q, top - worn), (c, top), (a, top)].map(|(p, y)| b.vert(v3(p.x, y, p.y), nn, p * 1.7));
            b.quad_idx(e[0], e[1], e[2], e[3]);
        }
        b.with(mat(Some(k)));
        let y = top - worn;
        let e = [(p, foot, 0.0), (q, foot, long), (q, y, long), (p, y, 0.0)].map(|(p, y, u)| b.vert(v3(p.x, y, p.y), out, v2(u, y)));
        b.quad_idx(e[0], e[1], e[2], e[3]);
    }
}

/// One stone of a kerb. Every second one has been whitewashed, year after year, so that the way can be found
/// even where a lamp has gone out: on top and towards the road, never outside, where nobody would see it.
fn kerb_stone(b: &mut Builder, r: &mut Rng, shape: &[Vec2], white: bool, up: f32, inner: usize, fine: bool) {
    let grain = Mat::new(hex(*r.pick(&KERBSTONE)) * r.range(0.92, 1.05), layer::PLASTER, 0.93);
    let paint = Mat::new(hex(*r.pick(&WHITE)) * r.range(0.97, 1.0), layer::PLASTER, 0.90);
    let top = up + r.s() * 0.008;
    let face = |k: Option<usize>| if white && k.is_none_or(|k| k == inner) { paint } else { grain };
    block(b, shape, top, -0.80, if fine { r.range(0.026, 0.042) } else { 0.0 }, &face);
    if !(white && fine) {
        return;
    }
    // Where feet have been it is stone again.
    b.with(grain.tint(1.06));
    let n = shape.len();
    let at = |u: f32, v: f32| shape[0].lerp(shape[n - 1], u).lerp(shape[n / 2 - 1].lerp(shape[n / 2], u), v);
    for _ in 0..r.below(4) {
        let (u, v, a) = (r.range(0.12, 0.88), r.range(0.10, 0.90), r.f() * TAU);
        let k = r.range(0.05, 0.13);
        let p: Vec<Vec2> = (0..5).map(|i| i as f32 / 5.0 * TAU + a).map(|t| at((u + t.cos() * k * r.range(0.4, 1.0)).clamp(0.06, 0.94), (v + t.sin() * k * r.range(0.8, 1.7)).clamp(0.11, 0.89))).collect();
        flat_patch(b, &p, top + 0.004);
    }
}

/// The kerb of a piece of road, on both sides.
fn kerbs(b: &mut Builder, seed: u64, fine: bool, keep: &dyn Fn(Vec2) -> bool) {
    let mut r = Rng::new(seed ^ 0x51);
    const N: usize = 14;
    for s in [-1.0f32, 1.0] {
        for i in 0..N {
            let x = |k: usize| PIECE * k as f32 / N as f32;
            let (x0, x1) = (x(i) + 0.007, x(i + 1) - 0.007);
            let wob = r.s() * 0.012;
            let (z0, z1) = if s > 0.0 { (KERB + wob, KERB_OUT + wob) } else { (-KERB_OUT + wob, -KERB + wob) };
            if keep(v2((x0 + x1) * 0.5, (z0 + z1) * 0.5)) {
                let shape = [v2(x0, z0), v2(x0, z1), v2(x1, z1), v2(x1, z0)];
                kerb_stone(b, &mut r, &shape, i % 2 == 0, KERB_UP, if s > 0.0 { 3 } else { 1 }, fine);
            }
        }
    }
}

/// What is left of a stone on the far side of a line: `n` looks at what is kept.
fn beyond(shape: &[Vec2], n: Vec2, d: f32) -> Vec<Vec2> {
    let mut out = vec![];
    for k in 0..shape.len() {
        let (a, b) = (shape[k], shape[(k + 1) % shape.len()]);
        let (x, y) = (a.dot(n) - d, b.dot(n) - d);
        if x >= 0.0 {
            out.push(a);
        }
        if (x < 0.0) != (y < 0.0) {
            out.push(a.lerp(b, x / (x - y)));
        }
    }
    out
}

/// A piece of the road, `seed` making it this one and no other. The one before World's End is cut round:
/// `end` is where the middle of that lies, seen from here.
pub fn piece(name: &'static str, seed: u64, end: Option<Vec2>) -> Model {
    let mut stones = road(seed);
    let outside = move |p: Vec2| end.is_none_or(|c| p.distance(c) > RING_OUT && p.x < c.x);
    if let Some(c) = end {
        stones = stones
            .into_iter()
            .filter(|s| s.mid().x < c.x)
            .filter_map(|s| {
                let n = (s.mid() - c).normalize();
                let shape = beyond(&s.shape, n, c.dot(n) + RING_OUT + 0.02);
                let area: f32 = (0..shape.len()).map(|i| shape[i].perp_dot(shape[(i + 1) % shape.len()])).sum::<f32>().abs() * 0.5;
                (area > 0.02).then_some(Stone { shape, crack: false, ..s })
            })
            .collect();
    }
    let near = |fine: bool| {
        let mut b = Builder::new();
        bed(&mut b, seed, &outside);
        stones.iter().for_each(|s| s.lay(&mut b, fine));
        kerbs(&mut b, seed, fine, &outside);
        Part::solid(b.finish())
    };
    // Far away: the same strips in one colour each, and the kerb, which must be seen from everywhere.
    let mut b = Builder::new();
    let long = if end.is_some() { 1.6 } else { PIECE };
    for (z0, z1, c, k) in [(-1.62f32, 1.62f32, FLAGS[1], 0.92f32), (1.62, 1.86, DARK[1], 0.90), (1.86, 5.20, SETTS[0], 0.84), (5.20, 5.44, DARK[1], 0.90), (5.44, 7.46, FOOTWAY[1], 0.92), (7.46, KERB, DARK[1], 1.0)] {
        for s in [1.0f32, -1.0] {
            if z0 < 0.0 && s < 0.0 {
                continue;
            }
            let (a, c0) = if s > 0.0 { (z0, z1) } else { (-z1, -z0) };
            b.with(Mat::new(hex(c) * k, layer::PLASTER, 0.93));
            flat_patch(&mut b, &[v2(0.0, a), v2(0.0, c0), v2(long, c0), v2(long, a)], TOP);
        }
    }
    kerbs(&mut b, seed, false, &outside);
    Model { name, lods: vec![(near(true), 34.0), (near(false), 105.0), (Part::solid(b.finish()), 1100.0)], impostor: 0.0, shell: false }
}

/// White and bare stones level with the road, straight across its head: this far and no further.
pub fn threshold() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(9);
    let n = 17;
    for i in 0..n {
        let z = |k: usize| lerp(-KERB_OUT, KERB_OUT, k as f32 / n as f32);
        let shape = [v2(-0.46, z(i) + 0.007), v2(-0.46, z(i + 1) - 0.007), v2(-0.01, z(i + 1) - 0.007), v2(-0.01, z(i) + 0.007)];
        kerb_stone(&mut b, &mut r, &shape, i % 2 == 0, 0.05, 0, true);
    }
    b.finish()
}

// ---------------------------------------------------------------------------- World's End

/// Where one ring ends and the next begins, and what it is laid with: 0 pale, 1 grey, 2 dark, 3 the gutter.
const RINGS: [(f32, u8); 19] = [
    (1.50, 0), (2.70, 1), (3.90, 0), (5.10, 1), (6.30, 2), (6.72, 0), (7.95, 1), (9.20, 0), (10.45, 1), (11.70, 2), (12.12, 0), (13.40, 1), (14.70, 0), (16.00, 1), (17.30, 2), (17.74, 0),
    (19.10, 0), (20.40, 1), (21.48, 3),
];

/// An outline between two circles, from one angle to another. Angles run from x to z.
fn arc(r0: f32, r1: f32, a0: f32, a1: f32) -> Vec<Vec2> {
    let m = ((a1 - a0) / 0.16).ceil().max(1.0) as usize;
    let at = |r: f32, k: usize| Vec2::from_angle(lerp(a0, a1, k as f32 / m as f32)) * r;
    (0..=m).rev().map(|k| at(r1, k)).chain((0..=m).map(|k| at(r0, k))).collect()
}

/// An eighth of World's End, between two lamps.
pub fn wedge(name: &'static str, seed: u64) -> Model {
    let mut r = Rng::new(seed);
    let mut stones = vec![];
    const HALF: f32 = PI / 8.0;
    for (i, &(r0, kind)) in RINGS.iter().enumerate() {
        let r1 = RINGS.get(i + 1).map_or(RING, |x| x.0);
        let long = if kind == 2 { 0.95 } else if kind == 3 { 1.1 } else { 1.42 };
        let n = ((r0 + r1) * HALF / long).round().max(1.0) as usize;
        let shift = if n > 1 && i % 2 == 1 { 0.5 } else { 0.0 };
        let mut cuts = vec![-HALF];
        cuts.extend((1..n + (shift > 0.0) as usize).map(|k| lerp(-HALF, HALF, (k as f32 - shift + r.s() * 0.09) / n as f32)));
        cuts.push(HALF);
        for c in cuts.windows(2) {
            let g = 0.015;
            let m = (r0 + r1) * 0.5;
            let shape = arc(r0 + g, r1 - g, c[0] + g / m, c[1] - g / m);
            let s = match kind {
                0 => Stone::new(&mut r, shape, &FLAGS, 1.0),
                1 => Stone::new(&mut r, shape, &FOOTWAY, 0.94),
                2 => Stone::new(&mut r, shape, &DARK, 1.0),
                _ => Stone::new(&mut r, shape, &DARK, 1.12),
            };
            stones.push(s);
        }
    }
    let part = |fine: bool| {
        let mut b = Builder::new();
        // Its bed.
        b.with(Mat::hex(0x504942, layer::NONE, 0.95));
        for k in 0..6 {
            let a = |k: i32| lerp(-HALF, HALF, k as f32 / 6.0);
            let (p, q) = (Vec2::from_angle(a(k)) * RING, Vec2::from_angle(a(k + 1)) * RING);
            let ids = [Vec2::ZERO, q, p].map(|p| b.vert(v3(p.x, 0.004, p.y), Vec3::Y, p));
            b.tri(ids[0], ids[1], ids[2]);
        }
        stones.iter().for_each(|s| s.lay(&mut b, fine));
        Part::solid(b.finish())
    };
    Model { name, lods: vec![(part(true), 58.0), (part(false), 900.0)], impostor: 0.0, shell: false }
}

/// The stone in the middle, and the star round it whose points show where the eight lamps are.
pub fn heart() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(40);
    let disc: Vec<Vec2> = (0..32).rev().map(|k| Vec2::from_angle(k as f32 / 32.0 * TAU) * 1.47).collect();
    let s = Stone { crack: false, worn: 0.03, lean: Vec2::ZERO, ..Stone::new(&mut r, disc, &FLAGS, 1.02) };
    s.lay(&mut b, true);
    // A hundred years of standing here at midnight.
    b.with(Mat::new(hex(0xefe6d4), layer::PLASTER, 0.9));
    flat_patch(&mut b, &(0..16).map(|k| k as f32 / 16.0 * TAU).map(|a| Vec2::from_angle(a) * (0.74 + 0.05 * (a * 3.0).sin())).collect::<Vec<_>>(), TOP + 0.008);
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0 * TAU;
        let (d, s) = (Vec2::from_angle(a), Vec2::from_angle(a).perp());
        let long = if i % 2 == 0 { 6.15 } else { 5.0 };
        for (k, c) in [(-1.0f32, 0x5f5c68u32), (1.0, 0x8d8994)] {
            b.with(Mat::new(hex(c), layer::PLASTER, 0.9));
            flat_patch(&mut b, &[d * 1.56, d * 2.35 + s * 0.40 * k, d * long], TOP + 0.007);
        }
    }
    b.finish()
}

/// Where the ring has come loose: from this angle to that one its stones lie in the grass. One could push
/// somebody through there, if one were that kind of person.
pub const GAP: (f32, f32) = (0.96, 1.11);

/// The kerb round World's End. It is level with the stones where the Avenue comes in and where the bridge
/// goes out.
pub fn ring() -> Model {
    let n = 140;
    let part = |fine: bool| {
        let mut b = Builder::new();
        let mut r = Rng::new(77);
        for i in 0..n {
            let a = |k: f32| k / n as f32 * TAU;
            let (a0, a1) = (a(i as f32) + 0.0003, a(i as f32 + 1.0) - 0.0003);
            let mid = wrap_angle((a0 + a1) * 0.5);
            let gone = mid > GAP.0 && mid < GAP.1;
            let way_in = (Vec2::from_angle(mid) * RING).y.abs() < KERB && mid.abs() > PI * 0.5;
            let way_out = mid.abs() < 0.155;
            let shape = arc(RING, RING_OUT, a0, a1);
            if gone {
                // Its bed is still there.
                b.with(Mat::hex(0x5a5048, layer::NONE, 0.95));
                flat_patch(&mut b, &shape, 0.012);
                continue;
            }
            kerb_stone(&mut b, &mut r, &shape, i % 2 == 0, if way_in || way_out { TOP + 0.012 } else { KERB_UP + 0.02 }, 2, fine);
        }
        // The loose ones, half sunk into the grass below.
        for (a, out, turn, tip, white) in [(0.985f32, 0.55f32, 0.5f32, 0.5f32, true), (1.040, 0.95, -0.7, -0.25, false), (1.085, 0.42, 0.2, 0.9, true)] {
            let p = Vec2::from_angle(a) * (RING_OUT + out);
            b.at(v3(p.x, -0.56, p.y), Quat::from_rotation_y(-a + turn) * Quat::from_rotation_z(tip));
            b.with(Mat::new(hex(if white { WHITE[1] } else { KERBSTONE[0] }), layer::PLASTER, 0.93));
            b.cube(Vec3::ZERO, v3(0.21, 0.13, 0.46), 0.03);
            b.pop();
        }
        Part::solid(b.finish())
    };
    Model { name: "end kerb", lods: vec![(part(true), 60.0), (part(false), 1000.0)], impostor: 0.0, shell: false }
}

// ---------------------------------------------------------------------------- Milestones

/// How far it still is. The front with the number looks along +Z.
pub fn milestone(n: usize) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(300 + n as u64);
    let pale = Mat::new(hex(0xd8d0c0), layer::PLASTER, 0.93);
    b.at(Vec3::ZERO, Quat::from_rotation_x(-0.03 + r.s() * 0.03) * Quat::from_rotation_z(r.s() * 0.045));
    b.with(pale.tint(0.80));
    b.cube(v3(0.0, -0.05, 0.0), v3(0.33, 0.20, 0.23), 0.03);
    b.with(pale);
    // Upright sides and a round head.
    let (w, h) = (0.245, 0.98);
    let mut o = vec![v2(-w, 0.10), v2(w, 0.10)];
    o.extend((0..=8).map(|k| k as f32 / 8.0 * PI).map(|a| v2(a.cos() * w, h - w * 0.72 + a.sin() * w * 0.72)));
    b.prism(&o, -0.12, 0.12);
    // A cut line all round the face, and the number.
    b.with(Mat::hex(0x34313c, layer::NONE, 0.9));
    b.at(v3(0.0, 0.58, 0.121), Quat::IDENTITY);
    b.write(&n.to_string(), 0.30, 0.046, true);
    b.pop();
    b.at(v3(0.0, 0.29, 0.121), Quat::IDENTITY);
    b.with(Mat::hex(0x8d8579, layer::NONE, 0.9));
    b.cube(Vec3::ZERO, v3(0.15, 0.007, 0.002), 0.0);
    b.pop();
    // Lichen.
    for _ in 0..4 {
        b.with(Mat::hex(*r.pick(&[0xc8a94e, 0xa9ad7a, 0xb9b39a]), layer::NONE, 0.95));
        let c = v3(r.range(-0.17, 0.17), r.range(0.16, 0.42), 0.1225);
        let k = r.range(0.018, 0.045);
        let p: Vec<Vec3> = (0..6).map(|i| i as f32 / 6.0 * TAU).map(|a| c + v3(a.cos(), a.sin(), 0.0) * k * r.range(0.6, 1.1)).collect();
        b.facet(&p, Vec3::Z);
    }
    b.pop();
    b.finish()
}

// ---------------------------------------------------------------------------- The bridge

/// Half as wide as it is, and how far from the middle of World's End one can still walk on it.
pub const SPAN: f32 = 3.25;
pub const BROKEN: f32 = 45.5;

/// A block given by the middle and half sizes of its foot and of its head.
fn tapered(b: &mut Builder, (c0, h0): (Vec3, Vec2), (c1, h1): (Vec3, Vec2)) {
    for n in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z] {
        let right = Vec3::Y.cross(n);
        let p = |c: Vec3, h: Vec2, s: f32| c + (n + right * s) * v3(h.x, 0.0, h.y);
        b.quad(p(c0, h0, -1.0), p(c0, h0, 1.0), p(c1, h1, 1.0), p(c1, h1, -1.0));
    }
    let p = |x: f32, z: f32| c1 + v3(h1.x * x, 0.0, h1.y * z);
    b.quad(p(-1.0, 1.0), p(1.0, 1.0), p(1.0, -1.0), p(-1.0, -1.0));
}

/// How high the underside of an arch is that springs at `foot` from a pier at 0 and has its crown at `reach`.
fn under(x: f32, reach: f32, foot: f32, rise: f32) -> f32 {
    foot + rise * (1.0 - ((reach - x) / reach).powi(2)).max(0.0).sqrt()
}

/// Half an arch that nobody has closed: it leaves a pier at `x0` along `way` (1 or -1), carries the road at
/// height 0 and ends after `long` metres in the middle of a stone.
fn half_arch(b: &mut Builder, r: &mut Rng, x0: f32, way: f32, long: f32, foot: f32, half: f32) {
    let (reach, rise) = (13.0, -foot - 1.15);
    let n = (long / 0.85).ceil() as usize;
    let x = |i: usize| (i as f32 * 0.85).min(long);
    for i in 0..n {
        let (a, c) = (x(i), x(i + 1));
        // The further out, the less of it is left.
        let end = smoothstep(long - 3.4, long, c);
        let (y0, y1) = (under(a, reach, foot, rise), under(c, reach, foot, rise));
        let deck = -0.05 - 0.9 * end * r.f();
        for s in [-1.0f32, 1.0] {
            let z = s * (half - 0.10 - 0.55 * end * r.f());
            let (p0, p1) = (x0 + way * a, x0 + way * c);
            b.with(dressed(0xcfc5b2).tint(1.0 - 0.10 * end));
            let q = [v3(p0, y0, z), v3(p1, y1, z), v3(p1, deck, z), v3(p0, deck, z)];
            if s * way > 0.0 { b.quad(q[0], q[1], q[2], q[3]) } else { b.quad(q[1], q[0], q[3], q[2]) }
            // The ring of the arch stands a hand's breadth before the wall.
            let t = v3(p1 - p0, y1 - y0, 0.0);
            let nn = v3(-t.y, t.x, 0.0).normalize() * way;
            b.with(bare(0xddd4c2).tint(r.range(0.86, 1.02)));
            let m = v3((p0 + p1) * 0.5, (y0 + y1) * 0.5, z + s * 0.05) + nn * 0.34;
            b.at(m, look_rot(Vec3::Z * s, nn));
            b.cube(Vec3::ZERO, v3(t.length() * 0.5 - 0.012, 0.36, 0.17), 0.03);
            b.pop();
        }
        // Its underside, dark.
        b.with(dressed(0xb4aa9b).tint(0.72));
        let (p0, p1) = (x0 + way * a, x0 + way * c);
        let q = [v3(p0, y0, half - 0.1), v3(p0, y0, 0.1 - half), v3(p1, y1, 0.1 - half), v3(p1, y1, half - 0.1)];
        if way > 0.0 { b.quad(q[0], q[1], q[2], q[3]) } else { b.quad(q[1], q[0], q[3], q[2]) }
        if i + 1 == n {
            // The broken end: rubble in mortar, and a few stones that have not made up their minds.
            b.with(bare(0x8f8578).tint(0.80));
            let q = [v3(p1, y1, half - 0.1), v3(p1, y1, 0.1 - half), v3(p1, deck, 0.1 - half), v3(p1, deck, half - 0.1)];
            if way > 0.0 { b.quad(q[0], q[1], q[2], q[3]) } else { b.quad(q[1], q[0], q[3], q[2]) }
            for _ in 0..9 {
                b.with(bare(*r.pick(&[0xcdc3b1, 0xbdb3a4, 0xd9cfbd])));
                let z = r.range(-half + 0.5, half - 0.5);
                let y = r.range(y1 + 0.2, deck - 0.1);
                b.at(v3(p1 + way * r.range(-0.1, 0.35), y, z), Quat::from_rotation_y(r.s() * 0.5) * Quat::from_rotation_z(r.s() * 0.4));
                b.cube(Vec3::ZERO, v3(r.range(0.22, 0.5), r.range(0.14, 0.24), r.range(0.22, 0.46)), 0.04);
                b.pop();
            }
        }
    }
}

/// The beginning of a bridge. Its origin is the middle of World's End, x runs out to sea, and the road lies at
/// height 0.
pub fn bridge() -> Model {
    let mut b = Builder::new();
    let mut r = Rng::new(61);
    // The road on it, out to where it ends in the air: no two stones at the same place.
    let from = RING_OUT;
    let edge = |z: f32| BROKEN + 1.2 * (z * 1.7 + 0.6).sin() + 0.7 * (z * 4.1).sin();
    let rows = ((BROKEN + 2.0 - from) / 0.62) as usize;
    b.with(Mat::hex(0x55504a, layer::NONE, 0.95));
    flat_patch(&mut b, &[v2(from, -SPAN), v2(from, SPAN), v2(BROKEN - 1.6, SPAN), v2(BROKEN - 1.6, -SPAN)], 0.004);
    for i in 0..rows {
        let (x0, x1) = (from + i as f32 * 0.62, from + (i + 1) as f32 * 0.62);
        let shift = (i % 2) as f32 * 0.5;
        let mut at = vec![-SPAN + 0.28];
        at.extend((1..5 + (i % 2)).map(|k| -SPAN + 0.28 + (k as f32 - shift + r.s() * 0.08) * (SPAN * 2.0 - 0.56) / 5.0));
        at.push(SPAN - 0.28);
        for q in at.windows(2) {
            if x1 > edge((q[0] + q[1]) * 0.5) {
                continue;
            }
            let g = 0.016;
            let s = [v2(x0 + g, q[0] + g), v2(x0 + g, q[1] - g), v2(x1 - g, q[1] - g), v2(x1 - g, q[0] + g)];
            Stone::new(&mut r, s.to_vec(), &FOOTWAY, 0.96).lay(&mut b, true);
        }
    }
    // What carries it: a pier with its foot in the cliff, and the first half of an arch.
    b.with(dressed(0xc6bcaa));
    tapered(&mut b, (v3(29.5, -4.0, 0.0), v2(7.2, SPAN + 0.02)), (v3(29.5, -0.02, 0.0), v2(7.2, SPAN + 0.02)));
    b.with(dressed(0xc2b8a6).tint(0.94));
    tapered(&mut b, (v3(35.2, -34.0, 0.0), v2(2.9, 4.6)), (v3(35.2, -8.4, 0.0), v2(2.3, 3.9)));
    b.with(bare(0xd9cfbd));
    b.cube(v3(35.2, -8.2, 0.0), v3(2.55, 0.26, 4.15), 0.05);
    b.with(dressed(0xccc2af));
    tapered(&mut b, (v3(35.2, -8.0, 0.0), v2(2.1, SPAN - 0.06)), (v3(35.2, -0.05, 0.0), v2(2.1, SPAN - 0.06)));
    half_arch(&mut b, &mut r, 37.2, 1.0, BROKEN - 37.2 + 0.4, -8.0, SPAN);
    // Walls as high as one's hip, with a gap or two.
    for s in [-1.0f32, 1.0] {
        let z = s * (SPAN + 0.02);
        let mut x = 23.6;
        while x < BROKEN - 1.0 {
            let long = r.range(0.9, 1.35);
            let left = 1.0 - smoothstep(38.0, BROKEN + 1.0, x);
            let gone = (s > 0.0 && (31.5..33.2).contains(&x)) || r.f() > left + 0.32;
            if !gone {
                let h = lerp(0.30, 0.66, left) + r.s() * 0.02;
                b.with(bare(0xd5cbb9).tint(r.range(0.90, 1.02)));
                b.cube(v3(x + long * 0.5, h * 0.5 - 0.05, z), v3(long * 0.5 - 0.01, h * 0.5 + 0.05, 0.20), 0.025);
                if left > 0.4 {
                    b.with(bare(0xe2d9c7).tint(r.range(0.94, 1.02)));
                    b.cube(v3(x + long * 0.5, h + 0.055, z), v3(long * 0.5 - 0.004, 0.065, 0.265), 0.025);
                }
            }
            x += long;
        }
        // It begins with a post on either side.
        b.with(bare(0xddd4c2));
        b.cube(v3(23.15, 0.42, z), v3(0.36, 0.62, 0.36), 0.04);
        b.cube(v3(23.15, 1.09, z), v3(0.44, 0.07, 0.44), 0.03);
        b.at(v3(23.15, 1.16, z), Quat::IDENTITY);
        b.lathe(&[(0.40, 0.0), (0.12, 0.22), (0.16, 0.27), (0.17, 0.36), (0.11, 0.45), (0.0, 0.48)], 8, false);
        b.pop();
    }
    let near = Part::solid(b.finish());
    // From afar.
    let mut b = Builder::new();
    b.with(bare(0xcfc5b4));
    b.cube(v3(33.0, -0.30, 0.0), v3(10.6, 0.33, SPAN), 0.0);
    b.with(dressed(0xc2b8a6));
    tapered(&mut b, (v3(35.2, -34.0, 0.0), v2(2.9, 4.6)), (v3(35.2, -0.3, 0.0), v2(2.1, 3.6)));
    for s in [-1.0f32, 1.0] {
        b.cube(v3(31.0, 0.35, s * SPAN), v3(8.0, 0.38, 0.22), 0.0);
    }
    let mut q = Rng::new(61);
    half_arch(&mut b, &mut q, 37.2, 1.0, BROKEN - 37.2 + 0.4, -8.0, SPAN);
    Model { name: "broken bridge", lods: vec![(near, 90.0), (Part::solid(b.finish()), 1400.0)], impostor: 0.0, shell: false }
}

/// A pier that is still waiting for its road. The origin is where that would lie; the sea is `deep` below.
/// `left` is how much of its two arms there is, towards the land and away from it, in metres.
pub fn pier(name: &'static str, deep: f32, head: f32, left: [f32; 2], seed: u64) -> Model {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    b.with(dressed(0xbdb3a1).tint(0.92));
    let foot = -deep - 3.0;
    tapered(&mut b, (v3(0.0, foot, 0.0), v2(2.9, 4.9)), (v3(0.0, (-8.4f32).min(head), 0.0), v2(2.2, 3.9)));
    // Water has two faces to run against.
    for s in [-1.0f32, 1.0] {
        let top = foot + (deep - 8.0) * 0.62;
        let p = |x: f32, y: f32, z: f32| v3(x, y, s * z);
        for k in [-1.0f32, 1.0] {
            let q = [p(k * 2.7, foot, 4.6), p(0.0, foot, 7.4), p(0.0, top, 6.2), p(k * 2.4, top, 4.3)];
            if s * k > 0.0 { b.quad(q[0], q[1], q[2], q[3]) } else { b.quad(q[1], q[0], q[3], q[2]) }
            let q = [p(k * 2.4, top, 4.3), p(0.0, top, 6.2), p(0.0, top + 2.2, 3.9)];
            if s * k > 0.0 { b.tri3(q[0], q[1], q[2]) } else { b.tri3(q[1], q[0], q[2]) }
        }
    }
    if head > -8.0 {
        b.with(bare(0xd3c9b7));
        b.cube(v3(0.0, -8.2, 0.0), v3(2.45, 0.26, 4.15), 0.04);
        b.with(dressed(0xc8beab));
        tapered(&mut b, (v3(0.0, -8.0, 0.0), v2(2.0, SPAN - 0.06)), (v3(0.0, head, 0.0), v2(2.0, SPAN - 0.06)));
    }
    for (way, long) in [(-1.0f32, left[0]), (1.0, left[1])] {
        if long > 0.8 {
            half_arch(&mut b, &mut r, way * 2.0, way, long, -8.0, SPAN);
        }
    }
    // Its broken head.
    for _ in 0..12 {
        b.with(bare(*r.pick(&[0xcdc3b1, 0xbdb3a4, 0xd9cfbd])));
        b.at(v3(r.range(-1.7, 1.7), head + r.range(-0.1, 0.35), r.range(-2.7, 2.7)), Quat::from_rotation_y(r.s() * 0.6) * Quat::from_rotation_z(r.s() * 0.25));
        b.cube(Vec3::ZERO, v3(r.range(0.35, 0.8), r.range(0.2, 0.42), r.range(0.35, 0.8)), 0.05);
        b.pop();
    }
    Model::simple(name, b.finish(), 1800.0)
}

/// A bank of cloud, flat below. They lie under World's End as other places have a garden.
pub fn cloud(name: &'static str, seed: u64) -> Model {
    let mut r = Rng::new(seed);
    let mut puffs: Vec<(Vec3, Vec3)> = vec![];
    let n = 7 + r.below(3);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
        let q = lerp(3.4, 1.7, t.abs()) * r.range(0.8, 1.2);
        puffs.push((v3(t * 9.5 + r.s(), q * r.range(0.25, 0.55), r.s() * 2.4), v3(q * 1.35, q, q * 1.15)));
    }
    let part = |fine: bool| {
        let mut b = Builder::new();
        for (c, q) in &puffs {
            b.with(Mat { model: model::FOLIAGE, ..Mat::new(Vec3::splat(0.90), layer::NONE, 0.95) });
            let from = b.mesh.verts.len();
            b.blob(if fine { 3 } else { 2 }, |d| {
                let p = *c + d * *q * (1.0 + 0.10 * noise3(d * 2.6 + *c, 5));
                v3(p.x, p.y.max(-0.35 + 0.10 * p.y), p.z)
            });
            // The heap is one thing: it turns to the light as a whole.
            for v in &mut b.mesh.verts[from..] {
                let p = Vec3::from(v.pos);
                let whole = v3(p.x * 0.10, p.y * 0.55 + 0.4, p.z * 0.30).normalize_or(Vec3::Y);
                v.normal = pack_normal((unpack_normal(v.normal) * 0.62 + whole * 0.55).normalize_or(Vec3::Y), 0.0);
                v.color[3] = unorm8(lerp(0.62, 1.0, smoothstep(-0.4, 1.6, p.y)));
            }
        }
        Part::solid(b.finish())
    };
    Model { name, lods: vec![(part(true), 70.0), (part(false), 1500.0)], impostor: 0.0, shell: true }
}
