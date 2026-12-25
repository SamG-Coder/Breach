//! What the town is built from: white walls with deep holes in them, canvas, rope, paper lanterns, pots.
//! Fronts face +Z.

use crate::foliage::{self, leaf};
use crate::kit::*;
use crate::math::*;
use crate::mesh::*;
use crate::scene::{Model, Part};
use glam::{Mat4, Quat, Vec2, Vec3};

pub fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
/// Turns the front (+Z) towards +X.
pub fn turn(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
pub fn tip(a: f32) -> Quat {
    Quat::from_rotation_z(a)
}

// Limewash, new and old, and the stone the giants left.
pub const LIME: u32 = 0xf5eddc;
pub const BONE: u32 = 0xeadfc8;
pub const GIANT: u32 = 0xeee5d3;
/// Three colours of canvas: it all came off the same ships once, and has been in the sun since.
pub const CREAM: u32 = 0xf3e4c2;
pub const BRICK: u32 = 0xb8543d;
pub const INDIGO: u32 = 0x46569a;
pub const OCHRE: u32 = 0xd9a24a;
pub const POT: u32 = 0xc66a43;
pub const PLANK: u32 = 0xa87a4e;
pub const POST: u32 = 0x74513a;
pub const ROPE: u32 = 0xdcc592;
pub const SLATE: u32 = 0x2b3340;
pub const INK: u32 = 0x2a2430;

pub fn lime(c: u32) -> Mat {
    Mat::hex(c, layer::PLASTER, 0.94)
}
/// Plain paint, no grain.
pub fn dab(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.85)
}
/// Stone as big as a house: the brush marks lie on it from three sides, however it is turned.
pub fn giant(k: f32) -> Mat {
    Mat::hex(GIANT, layer::PLASTER, 0.94).model(model::ROUGH).tint(k)
}
/// Canvas. The sun shines through it.
pub fn sailcloth(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.9).model(model::FOLIAGE)
}
pub fn glass(lit: f32) -> Mat {
    Mat { emissive: lit, ..Mat::hex(0xffbe62, layer::PANE, 0.2) }
}
pub fn glow(c: u32, k: f32) -> Mat {
    Mat { emissive: k, ..Mat::hex(c, layer::LAMP, 0.5) }
}
/// Water that runs: `v` is the way it takes.
pub fn stream() -> Mat {
    Mat { color: Vec3::ONE, layer: layer::FALLS, model: model::STANDARD, rough: 0.6, metal: 0.0, emissive: 0.22 }
}
pub fn still_water() -> Mat {
    Mat::hex(0x3fa9c0, layer::NONE, 0.12)
}

/// A quad whose corners each lie in their own depth of shade.
pub fn quad_ao(b: &mut Builder, p: [Vec3; 4], ao: [f32; 4]) {
    let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or((p[2] - p[1]).cross(p[3] - p[1]).normalize_or(Vec3::Y));
    let u = (p[1] - p[0]).normalize_or(Vec3::X);
    let w = n.cross(u);
    let was = b.ao;
    let id: Vec<u32> = (0..4)
        .map(|k| {
            b.ao = was * ao[k];
            b.vert(p[k], n, v2((p[k] - p[0]).dot(u), (p[k] - p[0]).dot(w)))
        })
        .collect();
    b.ao = was;
    b.quad_idx(id[0], id[1], id[2], id[3]);
}

// ---------------------------------------------------------------- Walls with holes in them

/// What sits in a hole.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fill {
    /// Glass that shines this brightly after dark, and the colour of its frame.
    Pane(f32, u32),
    /// Planks of this colour.
    Door(u32),
    /// The back of a niche or of a shop: as far in as the hole is deep.
    Back,
    /// Nothing at all.
    Air,
}

/// A hole in a wall: the middle of its foot, how wide, how high up to its crown.
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// How much of the height is a round head.
    pub head: f32,
    pub deep: f32,
    pub fill: Fill,
    /// Boards that stand open beside it.
    pub shutters: Option<u32>,
    /// A band of paint round it.
    pub band: Option<u32>,
    /// A box with flowers under it, and which.
    pub flowers: Option<u64>,
    pub sill: bool,
}

impl Hole {
    pub fn window(x: f32, y: f32) -> Hole {
        Hole { x, y, w: 0.84, h: 1.22, head: 0.0, deep: 0.24, fill: Fill::Pane(4.6, CREAM), shutters: None, band: None, flowers: None, sill: true }
    }
    pub fn door(x: f32, c: u32) -> Hole {
        Hole { w: 1.08, h: 2.16, head: 0.40, deep: 0.30, fill: Fill::Door(c), sill: false, ..Hole::window(x, 0.0) }
    }
    /// A deep arch one can put a shop or a bench into.
    pub fn arch(x: f32, w: f32, h: f32, deep: f32) -> Hole {
        Hole { w, h, head: w * 0.5, deep, fill: Fill::Back, sill: false, ..Hole::window(x, 0.0) }
    }
    pub fn size(mut self, w: f32, h: f32) -> Hole {
        self.head *= w / self.w;
        (self.w, self.h) = (w, h);
        self
    }
    pub fn round(mut self) -> Hole {
        self.head = self.w * 0.5;
        self
    }
    pub fn at(mut self, y: f32) -> Hole {
        self.y = y;
        self
    }
    /// How brightly it is lit at night; 0.3 is somebody out for the evening.
    pub fn lit(mut self, e: f32) -> Hole {
        if let Fill::Pane(k, _) = &mut self.fill {
            *k = e;
        }
        self
    }
    pub fn shutters(mut self, c: u32) -> Hole {
        self.shutters = Some(c);
        self
    }
    pub fn band(mut self, c: u32) -> Hole {
        self.band = Some(c);
        self
    }
    pub fn flowers(mut self, seed: u64) -> Hole {
        self.flowers = Some(seed);
        self
    }
    fn crown(&self, x: f32) -> f32 {
        let u = ((x - self.x) / (self.w * 0.5)).clamp(-1.0, 1.0);
        self.y + self.h - self.head + self.head * (1.0 - u * u).max(0.0).sqrt()
    }
    /// How many pieces its head is drawn in.
    fn pieces(&self) -> usize {
        if self.head > 0.0 { 8 } else { 1 }
    }
    fn xs(&self) -> Vec<f32> {
        let n = self.pieces();
        // Denser towards the sides, where the curve is steep.
        (0..=n).map(|i| self.x - (i as f32 / n as f32 * PI).cos() * self.w * 0.5).collect()
    }
}

/// A wall on the local XY plane between `foot(x)` and `top(x)`, with holes in it. `at` are the places along
/// it where its outline bends, both ends included; `ground` is where it meets the dirt. It is of what the
/// builder holds; the holes are empty until [`fitted`].
pub fn pierced(b: &mut Builder, at: &[f32], ground: f32, foot: &dyn Fn(f32) -> f32, top: &dyn Fn(f32) -> f32, holes: &[Hole]) {
    let (x0, x1) = (at[0], at[at.len() - 1]);
    let mut xs = at.to_vec();
    let n = ((x1 - x0) / 1.7).ceil().max(1.0) as i32;
    xs.extend((1..n).map(|i| lerp(x0, x1, i as f32 / n as f32)));
    for h in holes {
        xs.extend(h.xs());
    }
    xs.retain(|q| *q >= x0 - 1e-4 && *q <= x1 + 1e-4);
    xs.sort_by(f32::total_cmp);
    xs.dedup_by(|p, q| (*p - *q).abs() < 1e-3);
    const LEVELS: [f32; 9] = [0.42, 1.0, 2.4, 3.9, 5.4, 6.9, 8.4, 9.9, 11.4];
    let was = b.ao;
    let strip = |b: &mut Builder, a: f32, c: f32, low: [f32; 2], high: [f32; 2]| {
        let mut from = low;
        for l in LEVELS.iter().map(|l| ground + l).chain([f32::MAX]) {
            let to = [l.clamp(low[0], high[0].max(low[0])), l.clamp(low[1], high[1].max(low[1]))];
            if to[0] - from[0] > 1e-3 || to[1] - from[1] > 1e-3 {
                let id = [(a, from[0]), (c, from[1]), (c, to[1]), (a, to[0])].map(|(x, y)| {
                    // Where a wall meets the ground it is never quite clean.
                    b.ao = was * lerp(0.66, 1.0, smoothstep(0.0, 0.9, y - ground));
                    b.vert(v3(x, y, 0.0), Vec3::Z, v2(x, y))
                });
                b.quad_idx(id[0], id[1], id[2], id[3]);
            }
            from = to;
        }
    };
    for w in xs.windows(2) {
        let (a, c) = (w[0], w[1]);
        let mid = (a + c) * 0.5;
        let mut here: Vec<&Hole> = holes.iter().filter(|h| (mid - h.x).abs() < h.w * 0.5).collect();
        here.sort_by(|p, q| p.y.total_cmp(&q.y));
        let mut low = [foot(a), foot(c)];
        for h in here {
            strip(b, a, c, low, [h.y; 2]);
            low = [h.crown(a), h.crown(c)];
        }
        strip(b, a, c, low, [top(a), top(c)]);
    }
    b.ao = was;
}

/// Where a line straight up at `x` enters and leaves a convex outline.
pub fn between(outline: &[Vec2], x: f32) -> [f32; 2] {
    let mut y = [f32::MAX, f32::MIN];
    for (i, p) in outline.iter().enumerate() {
        let q = outline[(i + 1) % outline.len()];
        let (a, c) = if p.x < q.x { (*p, q) } else { (q, *p) };
        if x < a.x - 1e-3 || x > c.x + 1e-3 {
            continue;
        }
        let ends = if c.x - a.x < 1e-4 { [a.y, c.y] } else { [lerp(a.y, c.y, saturate((x - a.x) / (c.x - a.x))); 2] };
        for e in ends {
            y = [y[0].min(e), y[1].max(e)];
        }
    }
    y
}

/// Glass and its frame in a hole, `z` in front of the wall. One only sees it from outside: from in there one
/// looks through.
pub fn glazing(b: &mut Builder, h: &Hole, z: f32, lit: f32, sash: u32) {
    let xs = h.xs();
    let (x0, x1) = (h.x - h.w * 0.5, h.x + h.w * 0.5);
    let spring = h.y + h.h - h.head;
    b.with(glass(lit));
    for w in xs.windows(2) {
        let id = [(w[0], h.y), (w[1], h.y), (w[1], h.crown(w[1])), (w[0], h.crown(w[0]))].map(|(x, y)| b.vert(v3(x, y, z), Vec3::Z, v2(x, y)));
        b.quad_idx(id[0], id[1], id[2], id[3]);
    }
    b.with(dab(sash));
    let t = 0.075;
    for x in [x0 + t * 0.5, x1 - t * 0.5] {
        b.cube(v3(x, (h.y + spring) * 0.5, z + 0.03), v3(t * 0.5, (spring - h.y) * 0.5, 0.035), 0.0);
    }
    b.cube(v3(h.x, h.y + t * 0.5, z + 0.03), v3(h.w * 0.5, t * 0.5, 0.036), 0.0);
    for w in xs.windows(2) {
        b.beam(v3(w[0], h.crown(w[0]) - t * 0.5, z + 0.03), v3(w[1], h.crown(w[1]) - t * 0.5, z + 0.03), t, 0.07, Vec3::Z, 0.0);
    }
    let n = (h.w / 0.46).round().max(1.0) as i32;
    for i in 1..n {
        let x = lerp(x0, x1, i as f32 / n as f32);
        b.cube(v3(x, (h.y + h.crown(x)) * 0.5, z + 0.022), v3(0.020, (h.crown(x) - h.y) * 0.5, 0.022), 0.0);
    }
    let n = ((spring - h.y) / 0.50).round().max(1.0) as i32;
    for i in 1..=n {
        if i < n || h.head > 0.0 {
            b.cube(v3(h.x, lerp(h.y, spring, i as f32 / n as f32), z + 0.021), v3(h.w * 0.5, 0.019, 0.020), 0.0);
        }
    }
}

/// The sides of a hole and what sits in it. `wall` is the paint of the reveal.
pub fn fitted(s: &mut Site, h: &Hole, wall: Mat) {
    let b = &mut s.b;
    let (x0, x1, d) = (h.x - h.w * 0.5, h.x + h.w * 0.5, h.deep);
    let spring = h.y + h.h - h.head;
    let xs = h.xs();
    let dim = lerp(0.62, 0.34, saturate(d / 2.0));
    b.with(wall);
    quad_ao(b, [v3(x0, h.y, 0.0), v3(x0, h.y, -d), v3(x0, spring, -d), v3(x0, spring, 0.0)], [0.95, dim, dim, 0.95]);
    quad_ao(b, [v3(x1, h.y, -d), v3(x1, h.y, 0.0), v3(x1, spring, 0.0), v3(x1, spring, -d)], [dim, 0.95, 0.95, dim]);
    if h.fill != Fill::Air || h.y > 0.2 {
        b.with(if d > 0.9 { Mat::hex(0xa99b86, layer::COBBLE, 0.95).tint(1.3) } else { wall });
        quad_ao(b, [v3(x0, h.y, 0.0), v3(x1, h.y, 0.0), v3(x1, h.y, -d), v3(x0, h.y, -d)], [1.0, 1.0, dim, dim]);
    }
    b.with(wall);
    for w in xs.windows(2) {
        let (p, q) = (h.crown(w[0]), h.crown(w[1]));
        quad_ao(b, [v3(w[0], p, -d), v3(w[1], q, -d), v3(w[1], q, 0.0), v3(w[0], p, 0.0)], [dim * 0.9, dim * 0.9, 0.80, 0.80]);
    }
    // The back of it.
    let z = -d + 0.012;
    let back = |b: &mut Builder, m: Mat, ao: f32| {
        b.with(m);
        let was = b.ao;
        b.ao = ao;
        for w in xs.windows(2) {
            let id = [(w[0], h.y), (w[1], h.y), (w[1], h.crown(w[1])), (w[0], h.crown(w[0]))].map(|(x, y)| b.vert(v3(x, y, z), Vec3::Z, v2(x, y)));
            b.quad_idx(id[0], id[1], id[2], id[3]);
        }
        b.ao = was;
    };
    match h.fill {
        Fill::Air => {}
        Fill::Back => back(b, wall, dim),
        Fill::Pane(lit, sash) => glazing(b, h, z, lit, sash),
        Fill::Door(c) => {
            back(b, plank_mat(c).tint(1.12), 1.0);
            b.with(iron());
            for y in [0.20f32, 0.66] {
                b.cube(v3(h.x - h.w * 0.08, h.y + h.h * y, z + 0.02), v3(h.w * 0.40, 0.036, 0.012), 0.0);
            }
            b.with(brass());
            b.at(v3(h.x + h.w * 0.32, h.y + h.h * 0.45, z + 0.015), Quat::from_rotation_x(PI * 0.5));
            b.lathe(&[(0.05, 0.0), (0.045, 0.012), (0.014, 0.018), (0.014, 0.045), (0.036, 0.055), (0.034, 0.080), (0.0, 0.090)], 8, false);
            b.pop();
            // A small eye of glass, so that one sees who is there.
            b.with(glass(4.0));
            b.at(v3(h.x, h.y + h.h * 0.78, z + 0.004), Quat::from_rotation_x(PI * 0.5));
            b.disc(0.0, 0.11, 10, true);
            b.with(iron());
            b.lathe(&[(0.10, 0.0), (0.145, 0.0), (0.145, 0.022), (0.10, 0.022)], 10, true);
            b.pop();
        }
    }
    if let Some(c) = h.band {
        b.with(lime(c));
        let t = 0.13;
        let z = 0.014;
        for (a, c) in [(x0 - t, x0), (x1, x1 + t)] {
            b.quad(v3(a, h.y, z), v3(c, h.y, z), v3(c, spring, z), v3(a, spring, z));
        }
        let n = if h.head > 0.0 { 8 } else { 1 };
        for i in 0..n {
            let at = |i: usize, out: f32| {
                if h.head > 0.0 {
                    let a = PI - i as f32 / n as f32 * PI;
                    v3(h.x + a.cos() * (h.w * 0.5 + out), spring + a.sin() * (h.head + out), z)
                } else {
                    v3(if i == 0 { x0 - out } else { x1 + out }, spring + out, z)
                }
            };
            b.quad(at(i, 0.0), at(i + 1, 0.0), at(i + 1, t), at(i, t));
        }
    }
    if h.sill {
        b.with(stone_mat(BONE));
        b.cube(v3(h.x, h.y - 0.035, 0.05), v3(h.w * 0.5 + 0.10, 0.045, 0.13), 0.014);
    }
    if h.fill != Fill::Air && matches!(h.fill, Fill::Door(_)) {
        b.with(stone_mat(BONE));
        b.cube(v3(h.x, h.y - 0.10, 0.10), v3(h.w * 0.5 + 0.18, 0.115, 0.34), 0.02);
    }
    if let Some(c) = h.shutters {
        for e in [-1.0f32, 1.0] {
            b.at(v3(h.x + e * (h.w * 0.5 + 0.015), h.y, 0.035), turn(-e * 0.20));
            let k = h.w * 0.26;
            let tall = h.h - h.head * 0.4;
            b.with(plank_mat(c).tint(1.15));
            b.cube(v3(e * k, tall * 0.5, 0.0), v3(k - 0.01, tall * 0.5, 0.020), 0.0);
            b.with(dab(c).tint(0.62));
            for y in [0.18f32, 0.82] {
                b.cube(v3(e * k, tall * y, 0.028), v3(k - 0.03, 0.040, 0.012), 0.0);
            }
            b.pop();
        }
    }
    if let Some(seed) = h.flowers {
        s.flower_box(v3(h.x, h.y - 0.02, 0.24), h.w * 1.05, seed);
    }
}

/// A box with soft corners and a flat roof behind a parapet. A house is one or two of these.
pub struct Volume<'a> {
    pub w: f32,
    pub d: f32,
    /// Up to the roof, and how much higher the parapet is.
    pub h: f32,
    pub rim: f32,
    /// Where the walls begin.
    pub foot: f32,
    pub soft: f32,
    pub wall: Mat,
    pub floor: u32,
    /// Front, right, back, left.
    pub holes: [&'a [Hole]; 4],
}

impl Default for Volume<'_> {
    fn default() -> Self {
        Volume { w: 6.0, d: 5.0, h: 3.0, rim: 0.55, foot: -0.4, soft: 0.22, wall: lime(LIME), floor: 0xd8c4a0, holes: [&[], &[], &[], &[]] }
    }
}

pub fn volume(s: &mut Site, at: Vec3, q: &Volume) {
    let (r, top) = (q.soft, q.h + q.rim);
    s.b.at(at, Quat::IDENTITY);
    for (k, holes) in q.holes.iter().enumerate() {
        let (long, out) = if k % 2 == 0 { (q.w, q.d * 0.5) } else { (q.d, q.w * 0.5) };
        s.b.at(Vec3::ZERO, turn(k as f32 * PI * 0.5));
        s.b.at(Vec3::Z * out, Quat::IDENTITY);
        s.b.with(q.wall);
        pierced(&mut s.b, &[-long * 0.5 + r, long * 0.5 - r], q.foot, &|_| q.foot, &|_| top, holes);
        for h in holes.iter() {
            fitted(s, h, q.wall);
        }
        let b = &mut s.b;
        b.with(q.wall);
        // Round the corner to the next side.
        let c = v2(long * 0.5 - r, -r);
        for (y0, y1) in [(q.foot, q.foot + 0.9), (q.foot + 0.9, top)] {
            let mut last = [0u32; 2];
            for j in 0..=3 {
                let a = j as f32 / 3.0 * PI * 0.5;
                let n = v3(a.sin(), 0.0, a.cos());
                let p = v3(c.x, 0.0, c.y) + n * r;
                let x = c.x + a * r;
                let cur = [y0, y1].map(|y| {
                    b.ao = lerp(0.66, 1.0, smoothstep(0.0, 0.9, y - q.foot));
                    b.vert(p + Vec3::Y * y, n, v2(x, y))
                });
                b.ao = 1.0;
                if j > 0 {
                    b.quad_idx(last[0], cur[0], cur[1], last[1]);
                }
                last = cur;
            }
        }
        // The parapet from inside, and what lies on it.
        let t = 0.24;
        let half = long * 0.5 - t;
        quad_ao(b, [v3(half, q.h, -t), v3(-half, q.h, -t), v3(-half, top, -t), v3(half, top, -t)], [0.7, 0.7, 1.0, 1.0]);
        b.with(q.wall.tint(1.04));
        b.beam(v3(-long * 0.5 + 0.10, top + 0.015, -t * 0.5), v3(long * 0.5 - 0.10, top + 0.015, -t * 0.5), t + 0.07, 0.11, Vec3::Y, 0.045);
        s.b.pop();
        s.b.pop();
    }
    let b = &mut s.b;
    b.with(lime(q.floor));
    let (x, z) = (q.w * 0.5 - 0.2, q.d * 0.5 - 0.2);
    b.quad(v3(-x, q.h, z), v3(x, q.h, z), v3(x, q.h, -z), v3(-x, q.h, -z));
    s.b.pop();
}

/// Where the plaster has come off and one sees what is underneath: `at` lies on the wall, `s` across.
pub fn worn_patch(b: &mut Builder, at: Vec3, s: f32, seed: u64) {
    let mut r = Rng::new(seed);
    let ring = |r: &mut Rng, k: f32| -> Vec<Vec3> {
        (0..9).map(|i| i as f32 / 9.0 * TAU).map(|a| at + v3(a.cos() * s * k * r.range(0.72, 1.12), a.sin() * s * 0.62 * k * r.range(0.72, 1.12), 0.0)).collect()
    };
    let mut q = r;
    let outer = ring(&mut r, 1.10);
    b.with(lime(0xd3c5ab));
    b.facet(&outer.iter().map(|p| *p + Vec3::Z * 0.008).collect::<Vec<_>>(), Vec3::Z);
    b.with(stone_mat(0xcfc2ab));
    let inner = ring(&mut q, 1.0);
    let ids: Vec<u32> = inner.iter().map(|p| b.vert(*p + Vec3::Z * 0.014, Vec3::Z, v2(p.x, p.y))).collect();
    for k in 1..ids.len() - 1 {
        b.tri(ids[0], ids[k], ids[k + 1]);
    }
}

// ---------------------------------------------------------------- What is being built

/// Something that stops one: an oriented box in the space of the model.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub c: Vec2,
    pub half: Vec2,
    pub yaw: f32,
    pub y0: f32,
    pub y1: f32,
}

/// A light that belongs to a model: where, how far it reaches, what colour.
pub type Shine = (Vec3, f32, Vec3);

/// Something one can walk on, from the middle of one end to the middle of the other, and half its width.
pub type Walk = (Vec3, Vec3, f32);

/// Lamplight of the town.
pub const AMBER: Vec3 = Vec3::new(1.0, 0.60, 0.24);

/// Something under construction: what is solid, what grows on it, and what the world has to know about it.
pub struct Site {
    pub b: Builder,
    pub green: Mesh,
    pub blocks: Vec<Block>,
    pub walks: Vec<Walk>,
    pub shines: Vec<Shine>,
    /// Open fires: where they burn and how high.
    pub fires: Vec<(Vec3, f32)>,
    pub smoke: Vec<Vec3>,
}

/// The same when it is finished.
pub struct Thing {
    pub model: Model,
    pub blocks: Vec<Block>,
    pub walks: Vec<Walk>,
    pub shines: Vec<Shine>,
    /// Open fires: where they burn and how high.
    pub fires: Vec<(Vec3, f32)>,
    pub smoke: Vec<Vec3>,
}

impl Site {
    pub fn new() -> Site {
        Site { b: Builder::new(), green: Mesh::default(), blocks: vec![], walks: vec![], shines: vec![], fires: vec![], smoke: vec![] }
    }
    pub fn finish(self, name: &'static str, far: f32) -> Thing {
        let part = Part { solid: self.b.finish(), leafy: self.green };
        Thing { model: Model { name, lods: vec![(part, far)], impostor: 0.0, shell: false }, blocks: self.blocks, walks: self.walks, shines: self.shines, fires: self.fires, smoke: self.smoke }
    }
    /// Where the builder stands now, in the space of the model.
    pub fn here(&self, p: Vec3) -> Vec3 {
        self.b.xf.transform_point3(p)
    }
    /// A box that stops people, given where the builder stands now.
    pub fn block(&mut self, c: Vec3, half: Vec3) {
        let x = self.b.xf.transform_vector3(Vec3::X);
        let p = self.here(c);
        self.blocks.push(Block { c: xz(p), half: v2(half.x, half.z), yaw: (-x.z).atan2(x.x), y0: p.y - half.y, y1: p.y + half.y });
    }
    /// Something to walk on between two places, given where the builder stands now.
    pub fn walk(&mut self, a: Vec3, b: Vec3, half: f32) {
        let w = (self.here(a), self.here(b), half);
        self.walks.push(w);
    }
    pub fn shine(&mut self, at: Vec3, reach: f32, k: f32) {
        let p = self.here(at);
        self.shines.push((p, reach, AMBER * k));
    }
    /// Masses of leaves (x, height, z, radius) where the builder stands now, dyed.
    pub fn plant(&mut self, kind: u8, heart: u32, dye: Vec3, masses: &[(f32, f32, f32, f32)], seed: u64) {
        let mut m = foliage::shrub("", kind, hex(heart), masses, 1.0, seed);
        let mut near = std::mem::take(&mut m.lods[0].0.leafy);
        if dye != Vec3::ONE {
            for v in &mut near.verts {
                for k in 0..3 {
                    let c = (v.color[k] as f32 / 255.0).powi(2) * dye[k];
                    v.color[k] = unorm8(c.sqrt());
                }
            }
        }
        self.green.append(&near, self.b.xf);
    }
    pub fn bush(&mut self, masses: &[(f32, f32, f32, f32)], seed: u64) {
        self.plant(leaf::BUSH, 0x356b34, Vec3::ONE, masses, seed);
    }
    pub fn ivy(&mut self, masses: &[(f32, f32, f32, f32)], seed: u64) {
        self.plant(leaf::IVY, 0x2c5c30, Vec3::ONE, masses, seed);
    }
    /// The one that flowers all summer and takes over any wall that lets it.
    pub fn blaze(&mut self, masses: &[(f32, f32, f32, f32)], seed: u64) {
        self.plant(leaf::SAKURA, 0x7a1f4a, v3(0.98, 0.34, 0.60), masses, seed);
    }

    /// Flowers with their faces to whoever comes by, scattered over a box round `at`.
    pub fn blossoms(&mut self, at: Vec3, half: Vec3, n: usize, tones: &[u32], seed: u64) {
        let mut r = Rng::new(seed);
        for i in 0..n {
            let p = at + v3(r.s() * half.x, r.s() * half.y, r.s() * half.z);
            self.b.at(p, Quat::from_euler(glam::EulerRot::XYZ, -0.5 + r.s() * 0.5, r.s() * 0.8, r.f() * TAU));
            self.b.with(dab(tones[i % tones.len()]).model(model::FOLIAGE));
            let s = r.range(0.045, 0.066);
            let star: Vec<Vec3> = (0..10).map(|k| (k as f32 / 10.0 * TAU, if k % 2 == 0 { s } else { s * 0.6 })).map(|(a, q)| v3(a.cos() * q, a.sin() * q, 0.0)).collect();
            self.b.facet(&star, Vec3::Z);
            self.b.with(dab(0xffe9a0).model(model::FOLIAGE));
            self.b.facet(&[v3(-s * 0.26, -s * 0.2, 0.006), v3(s * 0.26, -s * 0.2, 0.006), v3(0.0, s * 0.3, 0.006)], Vec3::Z);
            self.b.pop();
        }
    }
    /// A window box; `at` is the middle of its upper edge, against the wall.
    pub fn flower_box(&mut self, at: Vec3, w: f32, seed: u64) {
        self.b.with(plank_mat(POST));
        self.b.cube(at - Vec3::Y * 0.09, v3(w * 0.5, 0.09, 0.11), 0.0);
        self.b.at(at, Quat::IDENTITY);
        let n = (w / 0.30).round().max(2.0) as i32;
        let masses: Vec<_> = (0..n).map(|i| ((i as f32 + 0.5) / n as f32 * w - w * 0.5, 0.05, 0.02, 0.17)).collect();
        self.bush(&masses, seed);
        self.b.pop();
        let tones: &[u32] = [&[0xff6a58u32, 0xffffff][..], &[0xffffff, 0xffd84a][..], &[0xf59ac0, 0xffffff][..]][(seed % 3) as usize];
        self.blossoms(at + v3(0.0, 0.12, 0.17), v3(w * 0.45, 0.08, 0.04), (w * 11.0) as usize, tones, seed);
    }
    /// A clay pot, `k` across, with something in it: 0 a round bush, 1 flowers, 2 a small tree, 3 nothing yet.
    pub fn pot(&mut self, at: Vec3, k: f32, what: u32, seed: u64) {
        let mut r = Rng::new(seed);
        self.b.at(at, turn(r.f() * TAU));
        self.b.with(dab(if r.chance(0.25) { BONE } else { POT }).tint(r.range(0.86, 1.08)));
        self.b.lathe(&[(k * 0.33, 0.0), (k * 0.46, k * 0.52), (k * 0.49, k * 0.72), (k * 0.56, k * 0.74), (k * 0.56, k * 0.86), (k * 0.45, k * 0.86), (k * 0.43, k * 0.74), (0.0, k * 0.74)], 10, true);
        match what {
            0 => self.bush(&[(0.0, k * 1.20, 0.0, k * 0.72)], seed),
            1 => {
                self.bush(&[(0.0, k * 1.02, 0.0, k * 0.60)], seed);
                let tones: &[u32] = [&[0xff6a58u32, 0xffc94a][..], &[0xffffff, 0x9a8cf0][..], &[0xf59ac0, 0xffffff][..]][(seed % 3) as usize];
                for i in 0..7 {
                    let a = i as f32 * 2.4;
                    self.blossoms(v3(a.cos() * k * 0.42, k * 1.38, a.sin() * k * 0.42), Vec3::splat(0.05), 1, tones, seed + i);
                }
            }
            2 => {
                self.b.with(Mat::hex(0x8a6a50, layer::BARK, 0.95).tint(1.3));
                self.b.tube(&[v3(0.0, k * 0.7, 0.0), v3(k * 0.08, k * 1.7, 0.02), v3(-k * 0.02, k * 2.6, 0.0)], &[k * 0.075, k * 0.06, k * 0.045], 6, 1.0, Vec3::X, false);
                self.bush(&[(0.0, k * 3.05, 0.0, k * 0.82), (k * 0.42, k * 2.62, k * 0.1, k * 0.5), (-k * 0.4, k * 2.70, -k * 0.12, k * 0.48)], seed);
                for i in 0..6 {
                    let a = i as f32 * 2.4;
                    let c = v3(a.cos() * k * 0.66, k * (2.45 + 0.13 * i as f32), a.sin() * k * 0.66);
                    self.b.with(dab(0xffc23a));
                    self.b.blob(1, |d| c + d * v3(0.055, 0.068, 0.055) * (k / 0.5));
                }
            }
            _ => {}
        }
        self.b.pop();
    }
}

/// Nothing here was built with a ruler: everything from vertex `from` on leans and swells a little, the
/// more the higher it is.
pub fn settle(b: &mut Builder, from: usize, lean: Vec2, swell: f32, seed: u32) {
    for v in &mut b.mesh.verts[from..] {
        let p = Vec3::from(v.pos);
        let q = p * 0.36;
        let k = saturate(p.y / 2.5);
        v.pos[0] += lean.x * p.y.max(0.0) + noise3(q, seed) * swell * k;
        v.pos[2] += lean.y * p.y.max(0.0) + noise3(q, seed + 1) * swell * k;
        v.pos[1] += noise3(q, seed + 2) * swell * 0.6 * k;
    }
}

// ---------------------------------------------------------------- Cloth and rope

/// How far a rope hangs through, `t` of the way along it.
fn slack(t: f32) -> f32 {
    4.0 * t * (1.0 - t)
}
pub fn rope(b: &mut Builder, p: Vec3, q: Vec3, sag: f32, r: f32) {
    let n = ((p.distance(q) / 0.9).ceil() as usize).clamp(2, 24);
    let n = if sag < 0.01 { 1 } else { n };
    let pts: Vec<Vec3> = (0..=n).map(|i| i as f32 / n as f32).map(|t| p.lerp(q, t) - Vec3::Y * sag * slack(t)).collect();
    b.tube(&pts, &vec![r; n + 1], 4, 1.0, Vec3::Y, false);
}

/// A sail for shade between four anchors, counter-clockwise seen from above. It is sewn from strips that
/// run from the first side to the third; `hang` is how deep its belly is, less than nothing if the wind is under it.
pub fn shade_sail(b: &mut Builder, anchors: [Vec3; 4], hang: f32, strips: &[u32], seed: u64) {
    let mut r = Rng::new(seed);
    let mid = anchors.iter().sum::<Vec3>() * 0.25;
    let c = anchors.map(|a| a + (mid - a).normalize_or(Vec3::Y) * (0.35 + 0.05 * a.distance(mid)));
    let size = c[0].distance(c[2]).max(c[1].distance(c[3]));
    const HOLLOW: f32 = 0.17;
    let at = |u: f32, v: f32| {
        let uu = lerp(u, 0.5, HOLLOW * slack(v) * (2.0 * u - 1.0).abs());
        let vv = lerp(v, 0.5, HOLLOW * slack(u) * (2.0 * v - 1.0).abs());
        let p = c[0].lerp(c[1], uu).lerp(c[3].lerp(c[2], uu), vv);
        // Every seam pulls a small crease.
        p - Vec3::Y * (hang * slack(u) * slack(v) + 0.012 * size * 0.1 * (u * strips.len() as f32 * PI).sin().abs())
    };
    let face = |u: f32, v: f32| {
        let e = 0.03;
        (at(u + e, v) - at(u - e, v)).cross(at(u, v + e) - at(u, v - e)).normalize_or(Vec3::Y)
    };
    let (m, n) = (strips.len(), 8);
    let tones: Vec<f32> = (0..m).map(|_| r.range(0.93, 1.05)).collect();
    let patch = (r.below(m), 1 + r.below(n - 3));
    for (i, colour) in strips.iter().enumerate() {
        for half in 0..2 {
            let (u0, u1) = ((i as f32 + half as f32 * 0.5) / m as f32, (i as f32 + half as f32 * 0.5 + 0.5) / m as f32);
            for j in 0..n {
                let (v0, v1) = (j as f32 / n as f32, (j + 1) as f32 / n as f32);
                let hem = j == 0 || j == n - 1;
                let mended = (i, j) == patch;
                let k = tones[i] * if hem { 0.90 } else { 1.0 };
                b.with(sailcloth(if mended { *r.pick(&[BRICK, INDIGO, CREAM, OCHRE]) } else { *colour }).tint(k));
                for (side, off) in [(1.0f32, 0.0f32), (-1.0, -0.014)] {
                    let ids = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)].map(|(u, v)| {
                        let f = face(u, v);
                        let up = f * f.y.signum();
                        b.ao = if side > 0.0 { 1.0 } else { 0.72 };
                        let id = b.vert(at(u, v) + up * off, up * side, v2(u, v) * size);
                        b.mesh.verts[id as usize].normal[3] = snorm16(0.30 * slack(u) * slack(v));
                        id
                    });
                    b.ao = 1.0;
                    // Whichever way the anchors went round, the upper side looks up.
                    let up = face(0.5 * (u0 + u1), 0.5 * (v0 + v1)).y > 0.0;
                    if up == (side > 0.0) { b.quad_idx(ids[0], ids[1], ids[2], ids[3]) } else { b.quad_idx(ids[3], ids[2], ids[1], ids[0]) }
                }
            }
        }
    }
    b.with(dab(ROPE));
    for (a, q) in anchors.iter().zip(&c) {
        rope(b, *a, *q, 0.0, 0.022);
        b.blob(0, |d| *q + d * 0.05);
    }
}

/// An awning: canvas from the wall (y0) out over two sticks, in stripes of two colours.
pub fn awning(b: &mut Builder, x: [f32; 2], y: [f32; 2], out: f32, colours: [u32; 2]) {
    let n = (((x[1] - x[0]) / 0.42).round() as i32).max(3) | 1;
    let f = |t: f32| (lerp(y[0], y[1], t) - 0.10 * slack(t), 0.04 + out * t);
    for i in 0..n {
        let (x0, x1) = (lerp(x[0], x[1], i as f32 / n as f32), lerp(x[0], x[1], (i + 1) as f32 / n as f32));
        b.with(sailcloth(colours[(i % 2) as usize]));
        for k in 0..4 {
            let (p, q) = (f(k as f32 / 4.0), f((k + 1) as f32 / 4.0));
            b.quad(v3(x0, q.0, q.1), v3(x1, q.0, q.1), v3(x1, p.0, p.1), v3(x0, p.0, p.1));
            b.ao = 0.7;
            b.quad(v3(x1, q.0 - 0.014, q.1), v3(x0, q.0 - 0.014, q.1), v3(x0, p.0 - 0.014, p.1), v3(x1, p.0 - 0.014, p.1));
            b.ao = 1.0;
        }
        // The hem hangs in points.
        let z = out + 0.04;
        let m = (x0 + x1) * 0.5;
        b.facet(&[v3(x0, y[1], z), v3(m, y[1] - 0.24, z + 0.02), v3(x1, y[1], z)], Vec3::Z);
        b.facet(&[v3(x1, y[1], z - 0.01), v3(m, y[1] - 0.24, z + 0.01), v3(x0, y[1], z - 0.01)], Vec3::NEG_Z);
    }
    b.with(beam_mat(POST));
    b.timber(v3(x[0] - 0.05, y[1] + 0.01, out), v3(x[1] + 0.05, y[1] + 0.01, out), 0.055);
    for e in x {
        b.timber(v3(e, y[1] - 0.55, 0.02), v3(e, y[1], out), 0.045);
    }
}

/// The lantern of the town, hanging from the origin: a sheet of oiled paper folded round a flame, with a
/// tin hat. `s` is how tall it is.
pub fn lantern(b: &mut Builder, s: f32, light: f32) {
    b.push(Mat4::from_scale(Vec3::splat(s)));
    b.with(dab(0x3a3038));
    b.lathe(&[(0.34, -0.20), (0.10, -0.07), (0.035, -0.04), (0.03, 0.0)], 6, true);
    b.with(dab(0x241d26));
    b.lathe(&[(0.0, -0.21), (0.34, -0.20)], 6, true);
    // Six sides, each folded once: that is why it glows in facets.
    let ring = |r: f32, y: f32, i: usize| {
        let a = i as f32 / 6.0 * TAU;
        v3(a.cos() * r, y, a.sin() * r)
    };
    for i in 0..6 {
        let k = if i % 2 == 0 { 1.0 } else { 0.86 };
        for (r0, y0, r1, y1, t) in [(0.17f32, -0.96f32, 0.31f32, -0.60f32, 0.88f32), (0.31, -0.60, 0.21, -0.21, 1.0)] {
            b.with(glow(0xffcf86, light).tint(k * t));
            b.quad(ring(r0, y0, i + 1), ring(r0, y0, i), ring(r1, y1, i), ring(r1, y1, i + 1));
        }
    }
    b.with(dab(0x3a3038));
    b.lathe(&[(0.0, -1.02), (0.17, -1.01), (0.20, -0.94), (0.15, -0.94)], 6, true);
    b.pop();
}

/// Lanterns on a rope, in world directions from the first end.
pub fn lantern_run(span: Vec3, sag: f32, step: f32, seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    b.with(dab(0x4a3c34));
    rope(&mut b, Vec3::ZERO, span, sag, 0.014);
    let n = (span.length() / step).round().max(2.0) as i32;
    for i in 1..n {
        let t = i as f32 / n as f32;
        let p = span * t - Vec3::Y * sag * slack(t);
        b.at(p, turn(r.f() * TAU));
        lantern(&mut b, r.range(0.40, 0.52), r.range(5.2, 6.6));
        b.pop();
    }
    b.finish()
}

/// A washing line, in world directions from the first end: what the town wore yesterday.
pub fn washing(span: Vec3, sag: f32, seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    b.with(dab(ROPE));
    rope(&mut b, Vec3::ZERO, span, sag, 0.012);
    let long = span.length();
    let along = span / long;
    let out = along.cross(Vec3::Y).normalize();
    let mut x = 0.5;
    while x < long - 0.7 {
        let kind = r.below(5);
        let (w, l) = match kind {
            0 => (r.range(1.0, 1.4), r.range(0.95, 1.25)),
            1 | 2 => (0.52, 0.66),
            3 => (0.40, 0.84),
            _ => (0.13, 0.30),
        };
        let c = *r.pick(&[0xfff8ea, 0xf7ecd2, 0xfff8ea, BRICK, INDIGO, 0xe8c26a, 0x9fb4d8]);
        let t = (x + w * 0.5) / long;
        let p = span * t - Vec3::Y * (sag * slack(t) + 0.01);
        let blow = r.range(0.05, 0.16);
        let v0 = b.mesh.verts.len();
        b.with(sailcloth(c));
        let outline: Vec<Vec2> = match kind {
            // Two sleeves.
            1 | 2 => vec![v2(-0.17, -0.66), v2(0.17, -0.66), v2(0.18, -0.22), v2(0.30, -0.36), v2(0.40, -0.26), v2(0.24, -0.02), v2(0.0, -0.06), v2(-0.24, -0.02), v2(-0.40, -0.26), v2(-0.30, -0.36), v2(-0.18, -0.22)],
            3 => vec![v2(-0.20, -0.84), v2(-0.05, -0.84), v2(0.0, -0.30), v2(0.05, -0.84), v2(0.20, -0.84), v2(0.19, 0.0), v2(-0.19, 0.0)],
            _ => vec![v2(-w * 0.5, -l), v2(w * 0.5, -l), v2(w * 0.5, 0.0), v2(-w * 0.5, 0.0)],
        };
        let put = |q: Vec2, side: f32| p + along * q.x + Vec3::Y * q.y + out * (blow * (q.y / l) * (q.y / l) + side * 0.006);
        let hub = v2(0.0, -0.12);
        for side in [1.0f32, -1.0] {
            let n = outline.len();
            b.ao = if side > 0.0 { 1.0 } else { 0.8 };
            let ids: Vec<u32> = outline.iter().map(|q| b.vert(put(*q, side), out * side, *q)).collect();
            let h = b.vert(put(hub, side), out * side, hub);
            for k in 0..n {
                let (i, j) = (ids[k], ids[(k + 1) % n]);
                // Seen along -out the outline runs the other way.
                if side > 0.0 { b.tri(h, i, j) } else { b.tri(h, j, i) }
            }
        }
        b.ao = 1.0;
        for v in &mut b.mesh.verts[v0..] {
            v.normal[3] = snorm16(saturate((p.y - v.pos[1]) / l) * 0.30);
        }
        b.with(dab(PLANK));
        for e in [-0.4f32, 0.4] {
            b.cube(p + along * e * w + Vec3::Y * 0.015, v3(0.012, 0.04, 0.012), 0.0);
        }
        x += w + r.range(0.10, 0.35);
    }
    b.finish()
}

/// A bridge of planks on ropes, in world directions from the middle of the first end. Its middle hangs
/// `sag` lower. The planks lie where a [`crate::world::Deck`] with this rise has them.
pub fn rope_bridge(span: Vec3, wide: f32, sag: f32, seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    let long = span.length();
    let along = span / long;
    let side = along.cross(Vec3::Y).normalize();
    let at = |t: f32| span * t - Vec3::Y * sag * crate::built::hump(t);
    let n = (long / 0.31) as i32;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let (p, q) = (at(t - 0.2 / n as f32), at(t + 0.2 / n as f32));
        b.at(at(t) - Vec3::Y * 0.03, look_rot(q - p, Vec3::Y) * Quat::from_rotation_y(r.s() * 0.03));
        b.with(plank_mat(*r.pick(&[PLANK, 0xb98a5c, 0x94683f])).tint(r.range(0.86, 1.10)));
        // One has been mended with somebody's shutter.
        if r.chance(0.05) {
            b.with(plank_mat(INDIGO));
        }
        b.cube(v3(r.s() * 0.03, 0.0, 0.0), v3(wide * 0.5 + r.f() * 0.05, 0.026, 0.135), 0.0);
        b.pop();
    }
    b.with(dab(ROPE));
    let m = ((long / 1.6).round() as i32).max(3);
    for s in [-1.0f32, 1.0] {
        let off = side * s * (wide * 0.5 + 0.02);
        for (up, rad) in [(0.0f32, 0.035f32), (0.52, 0.022), (1.02, 0.032)] {
            let k = 20;
            let pts: Vec<Vec3> = (0..=k).map(|i| i as f32 / k as f32).map(|t| at(t) + off * (1.0 + 0.10 * up) + Vec3::Y * (up - 0.03)).collect();
            b.tube(&pts, &vec![rad; k + 1], 5, 1.0, Vec3::Y, false);
        }
        for i in 1..m {
            let p = at(i as f32 / m as f32) + off;
            b.beam(p, p + off * 0.10 + Vec3::Y * 1.0, 0.026, 0.026, side, 0.0);
        }
    }
    // Posts at both ends, with something to hold on to and something to see by.
    for (t, d) in [(0.0f32, -1.0f32), (1.0, 1.0)] {
        for s in [-1.0f32, 1.0] {
            let p = at(t) + side * s * (wide * 0.5 + 0.09) + along * d * 0.08;
            b.with(beam_mat(POST));
            b.timber(p - Vec3::Y * 0.5, p + Vec3::Y * 1.55, 0.15);
            b.with(dab(ROPE));
            for k in 0..3 {
                b.cylinder(p + Vec3::Y * (0.92 + 0.06 * k as f32), p + Vec3::Y * (0.97 + 0.06 * k as f32), 0.115, 0.115, 7, true);
            }
        }
        let p = at(t) + side * (wide * 0.5 + 0.09) + along * d * 0.08;
        b.with(iron());
        b.beam(p + Vec3::Y * 1.48, p + Vec3::Y * 1.58 + side * 0.34, 0.03, 0.03, Vec3::Y, 0.0);
        b.at(p + Vec3::Y * 1.57 + side * 0.32, Quat::IDENTITY);
        lantern(&mut b, 0.42, 6.0);
        b.pop();
    }
    b.finish()
}

// ---------------------------------------------------------------- Wood

/// A mast stepped in a block of stone. Everything in this town that is not a wall hangs from one.
pub fn mast(b: &mut Builder, h: f32, r: f32) {
    b.with(giant(0.92));
    b.cube(v3(0.0, 0.10, 0.0), v3(0.42, 0.30, 0.42), 0.07);
    b.with(beam_mat(POST));
    b.lathe(&[(r, 0.3), (r * 0.94, h * 0.5), (r * 0.72, h)], 8, false);
    b.with(iron());
    for y in [0.46, h * 0.55, h - 0.25] {
        b.lathe(&[(r * 0.9, y - 0.05), (r + 0.03, y - 0.04), (r + 0.03, y + 0.04), (r * 0.9, y + 0.05)], 8, true);
    }
    b.with(brass());
    b.lathe(&[(r * 0.7, h - 0.02), (r + 0.02, h + 0.04), (r * 0.6, h + 0.14), (r * 0.8, h + 0.24), (0.0, h + 0.40)], 8, false);
}

pub fn railing(b: &mut Builder, p: Vec3, q: Vec3, h: f32) {
    let l = p.distance(q);
    let d = (q - p) / l;
    b.with(beam_mat(POST));
    b.beam(p + Vec3::Y * h, q + Vec3::Y * h, 0.10, 0.08, Vec3::Y, 0.012);
    b.beam(p + Vec3::Y * 0.14, q + Vec3::Y * 0.14, 0.06, 0.06, Vec3::Y, 0.0);
    let n = (l / 1.3).round().max(1.0) as i32;
    for i in 0..=n {
        let c = p.lerp(q, i as f32 / n as f32);
        b.beam(c, c + Vec3::Y * (h + 0.05), 0.09, 0.09, d.cross(Vec3::Y), 0.0);
    }
    // Between the posts two sticks cross.
    for i in 0..n {
        let (c, e) = (p.lerp(q, i as f32 / n as f32), p.lerp(q, (i + 1) as f32 / n as f32));
        b.beam(c + Vec3::Y * 0.16, e + Vec3::Y * (h - 0.05), 0.045, 0.045, Vec3::Y, 0.0);
        b.beam(e + Vec3::Y * 0.16, c + Vec3::Y * (h - 0.05), 0.045, 0.045, Vec3::Y, 0.0);
    }
}

/// A wooden balcony in front of the wall at z = 0: `at` is the middle of its floor on the wall.
pub fn balcony(b: &mut Builder, at: Vec3, w: f32, out: f32) {
    b.at(at, Quat::IDENTITY);
    b.with(plank_mat(PLANK));
    b.cube(v3(0.0, -0.04, out * 0.5), v3(w * 0.5, 0.04, out * 0.5), 0.0);
    b.with(beam_mat(POST));
    let n = (w / 1.2).round().max(1.0) as i32;
    for i in 0..=n {
        let x = lerp(-w * 0.5 + 0.10, w * 0.5 - 0.10, i as f32 / n as f32);
        b.timber(v3(x, -0.13, -0.05), v3(x, -0.13, out + 0.06), 0.10);
        b.timber(v3(x, -0.72, 0.02), v3(x, -0.15, out * 0.72), 0.075);
    }
    let (x, z) = (w * 0.5 - 0.06, out - 0.06);
    railing(b, v3(-x, 0.0, z), v3(x, 0.0, z), 0.92);
    for e in [-1.0f32, 1.0] {
        railing(b, v3(e * x, 0.0, 0.04), v3(e * x, 0.0, z), 0.92);
    }
    b.pop();
}

/// Steps up along the wall behind them (z = 0), from the left to the right, solid down to the ground. One
/// can go up them. Returns where they end.
pub fn wall_steps(s: &mut Site, from: Vec3, wide: f32, up: f32, run: f32, wall: Mat) -> Vec3 {
    let n = (up / 0.20).round() as i32;
    let (dy, dx) = (up / n as f32, run / n as f32);
    let b = &mut s.b;
    for i in 0..n {
        let x = from.x + (i as f32 + 0.5) * dx;
        let y = from.y + (i + 1) as f32 * dy;
        b.with(wall.tint(0.96));
        b.cube(v3(x, (from.y - 0.4 + y) * 0.5 - 0.03, wide * 0.5), v3(dx * 0.5, (y - from.y + 0.4) * 0.5 - 0.03, wide * 0.5), 0.0);
        b.with(stone_mat(BONE));
        b.cube(v3(x - 0.02, y - 0.03, wide * 0.5 + 0.03), v3(dx * 0.5 + 0.03, 0.035, wide * 0.5 + 0.02), 0.0);
    }
    let mid = Vec3::Z * wide * 0.5;
    s.walk(from + mid + v3(-dx, dy * 0.5, 0.0), from + mid + v3(run, up, 0.0), wide * 0.5);
    for k in 0..4 {
        let (t0, t1) = (k as f32 / 4.0, (k + 1) as f32 / 4.0);
        let top = up * t0 + 0.1;
        s.block(from + mid + v3(run * (t0 + t1) * 0.5, top * 0.5 - 0.5, 0.0), v3(run * 0.125, top * 0.5 + 0.5, wide * 0.5));
    }
    from + v3(run, up, 0.0)
}

/// Clay pots one upon the other, and smoke out of the topmost. `at` stands on the roof.
pub fn chimney(s: &mut Site, at: Vec3, k: f32, seed: u64) {
    let mut r = Rng::new(seed);
    let b = &mut s.b;
    b.at(at, turn(r.f() * TAU));
    b.with(lime(BONE));
    b.cube(v3(0.0, 0.30 * k, 0.0), v3(0.32, 0.42, 0.32) * k, 0.06);
    b.with(dab(POT));
    let mut y = 0.68 * k;
    for i in 0..2 + r.below(2) {
        b.with(dab(POT).tint(1.0 - 0.10 * (i % 2) as f32));
        b.lathe(&[(0.17 * k, y), (0.13 * k, y + 0.34 * k), (0.17 * k, y + 0.36 * k), (0.17 * k, y + 0.42 * k), (0.10 * k, y + 0.42 * k)], 9, true);
        y += 0.38 * k;
    }
    // A tile on three stones keeps the rain out.
    b.with(stone_mat(BONE));
    b.cube(v3(0.0, y + 0.16 * k, 0.0), v3(0.24, 0.035, 0.24) * k, 0.0);
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU;
        b.cube(v3(a.cos() * 0.14, 0.0, a.sin() * 0.14) * k + Vec3::Y * (y + 0.08 * k), v3(0.03, 0.09, 0.03) * k, 0.0);
    }
    b.pop();
    let top = s.here(at + Vec3::Y * (y + 0.3 * k));
    s.smoke.push(top);
}

/// A lamp on an iron arm: `at` lies on the wall at z = 0.
pub fn wall_lamp(s: &mut Site, at: Vec3, reach: f32, k: f32) {
    let b = &mut s.b;
    b.with(iron());
    let arm: Vec<Vec3> = [(0.0f32, 0.0f32), (0.12, 0.20), (0.34, 0.26), (0.50, 0.16), (0.50, 0.08)].iter().map(|q| at + v3(0.0, q.1, q.0)).collect();
    b.tube(&arm, &[0.024; 5], 5, 1.0, Vec3::X, true);
    b.cube(at, v3(0.05, 0.10, 0.02), 0.0);
    b.at(at + v3(0.0, 0.10, 0.50), Quat::IDENTITY);
    lantern(b, 0.50, 7.0);
    b.pop();
    s.shine(at + v3(0.0, -0.20, 0.62), reach, k);
}

pub fn ladder(b: &mut Builder, p: Vec3, q: Vec3, wide: f32) {
    let d = (q - p).normalize();
    let side = d.cross(Vec3::Z).normalize_or(Vec3::X) * wide * 0.5;
    b.with(beam_mat(PLANK));
    for s in [-1.0f32, 1.0] {
        b.beam(p + side * s, q + side * s, 0.06, 0.07, Vec3::Z, 0.0);
    }
    let n = (p.distance(q) / 0.32) as i32;
    for i in 1..n {
        let c = p.lerp(q, i as f32 / n as f32);
        b.beam(c - side, c + side, 0.045, 0.045, Vec3::Y, 0.0);
    }
}

/// Ends of the floor beams sticking out of a wall, between two places on it.
pub fn beam_ends(b: &mut Builder, x: [f32; 2], y: f32) {
    b.with(beam_mat(POST));
    let n = ((x[1] - x[0]) / 0.75).round().max(1.0) as i32;
    for i in 0..=n {
        let c = v3(lerp(x[0], x[1], i as f32 / n as f32), y, 0.0);
        b.cylinder(c - Vec3::Z * 0.1, c + Vec3::Z * 0.24, 0.075, 0.07, 7, true);
    }
}

// ---------------------------------------------------------------- Words

/// Strokes of a letter on a grid two wide and four high.
fn strokes(c: char) -> &'static [&'static [(f32, f32)]] {
    match c {
        'A' => &[&[(0.0, 0.0), (0.0, 2.8), (0.7, 4.0), (1.3, 4.0), (2.0, 2.8), (2.0, 0.0)], &[(0.0, 1.6), (2.0, 1.6)]],
        'B' => &[&[(0.0, 0.0), (0.0, 4.0), (1.4, 4.0), (1.9, 3.5), (1.9, 2.7), (1.4, 2.2), (0.0, 2.2)], &[(1.4, 2.2), (2.0, 1.6), (2.0, 0.6), (1.4, 0.0), (0.0, 0.0)]],
        'C' => &[&[(2.0, 3.3), (1.4, 4.0), (0.6, 4.0), (0.0, 3.3), (0.0, 0.7), (0.6, 0.0), (1.4, 0.0), (2.0, 0.7)]],
        'D' => &[&[(0.0, 0.0), (0.0, 4.0), (1.2, 4.0), (2.0, 3.1), (2.0, 0.9), (1.2, 0.0), (0.0, 0.0)]],
        'E' => &[&[(1.9, 4.0), (0.0, 4.0), (0.0, 0.0), (1.9, 0.0)], &[(0.0, 2.1), (1.5, 2.1)]],
        'F' => &[&[(1.9, 4.0), (0.0, 4.0), (0.0, 0.0)], &[(0.0, 2.1), (1.5, 2.1)]],
        'G' => &[&[(2.0, 3.3), (1.4, 4.0), (0.6, 4.0), (0.0, 3.3), (0.0, 0.7), (0.6, 0.0), (1.4, 0.0), (2.0, 0.7), (2.0, 1.8), (1.1, 1.8)]],
        'H' => &[&[(0.0, 0.0), (0.0, 4.0)], &[(2.0, 0.0), (2.0, 4.0)], &[(0.0, 2.1), (2.0, 2.1)]],
        'I' => &[&[(1.0, 0.0), (1.0, 4.0)]],
        'J' => &[&[(1.7, 4.0), (1.7, 0.7), (1.1, 0.0), (0.6, 0.0), (0.1, 0.6)]],
        'K' => &[&[(0.0, 0.0), (0.0, 4.0)], &[(2.0, 4.0), (0.0, 1.8)], &[(0.7, 2.5), (2.0, 0.0)]],
        'L' => &[&[(0.0, 4.0), (0.0, 0.0), (1.9, 0.0)]],
        'M' => &[&[(0.0, 0.0), (0.0, 4.0), (1.0, 2.0), (2.0, 4.0), (2.0, 0.0)]],
        'N' => &[&[(0.0, 0.0), (0.0, 4.0), (2.0, 0.0), (2.0, 4.0)]],
        'O' | '0' => &[&[(0.6, 0.0), (0.0, 0.7), (0.0, 3.3), (0.6, 4.0), (1.4, 4.0), (2.0, 3.3), (2.0, 0.7), (1.4, 0.0), (0.6, 0.0)]],
        'P' => &[&[(0.0, 0.0), (0.0, 4.0), (1.4, 4.0), (2.0, 3.4), (2.0, 2.4), (1.4, 1.8), (0.0, 1.8)]],
        'Q' => &[&[(0.6, 0.0), (0.0, 0.7), (0.0, 3.3), (0.6, 4.0), (1.4, 4.0), (2.0, 3.3), (2.0, 0.7), (1.4, 0.0), (0.6, 0.0)], &[(1.2, 1.0), (2.1, -0.3)]],
        'R' => &[&[(0.0, 0.0), (0.0, 4.0), (1.4, 4.0), (2.0, 3.4), (2.0, 2.5), (1.4, 1.9), (0.0, 1.9)], &[(1.0, 1.9), (2.0, 0.0)]],
        'S' => &[&[(1.9, 3.4), (1.4, 4.0), (0.6, 4.0), (0.0, 3.4), (0.0, 2.7), (0.6, 2.2), (1.4, 1.9), (2.0, 1.3), (2.0, 0.6), (1.4, 0.0), (0.6, 0.0), (0.0, 0.6)]],
        'T' => &[&[(0.0, 4.0), (2.0, 4.0)], &[(1.0, 4.0), (1.0, 0.0)]],
        'U' => &[&[(0.0, 4.0), (0.0, 0.7), (0.6, 0.0), (1.4, 0.0), (2.0, 0.7), (2.0, 4.0)]],
        'V' => &[&[(0.0, 4.0), (1.0, 0.0), (2.0, 4.0)]],
        'W' => &[&[(0.0, 4.0), (0.5, 0.0), (1.0, 2.4), (1.5, 0.0), (2.0, 4.0)]],
        'X' => &[&[(0.0, 0.0), (2.0, 4.0)], &[(0.0, 4.0), (2.0, 0.0)]],
        'Y' => &[&[(0.0, 4.0), (1.0, 1.9), (2.0, 4.0)], &[(1.0, 1.9), (1.0, 0.0)]],
        'Z' => &[&[(0.0, 4.0), (2.0, 4.0), (0.0, 0.0), (2.0, 0.0)]],
        '1' => &[&[(0.4, 3.2), (1.1, 4.0), (1.1, 0.0)]],
        '2' => &[&[(0.0, 3.3), (0.6, 4.0), (1.4, 4.0), (2.0, 3.3), (2.0, 2.6), (0.0, 0.0), (2.0, 0.0)]],
        '3' => &[&[(0.0, 3.4), (0.6, 4.0), (1.4, 4.0), (2.0, 3.4), (2.0, 2.7), (1.3, 2.1), (2.0, 1.5), (2.0, 0.6), (1.4, 0.0), (0.6, 0.0), (0.0, 0.6)]],
        '4' => &[&[(1.5, 0.0), (1.5, 4.0), (0.0, 1.2), (2.0, 1.2)]],
        '5' => &[&[(1.9, 4.0), (0.2, 4.0), (0.0, 2.2), (1.3, 2.4), (2.0, 1.7), (2.0, 0.7), (1.3, 0.0), (0.5, 0.0), (0.0, 0.5)]],
        '6' => &[&[(1.8, 3.5), (1.3, 4.0), (0.6, 4.0), (0.0, 3.2), (0.0, 0.7), (0.6, 0.0), (1.4, 0.0), (2.0, 0.7), (2.0, 1.6), (1.4, 2.2), (0.0, 1.8)]],
        '7' => &[&[(0.0, 4.0), (2.0, 4.0), (0.8, 0.0)]],
        '8' => &[&[(0.6, 2.1), (0.1, 2.7), (0.1, 3.4), (0.6, 4.0), (1.4, 4.0), (1.9, 3.4), (1.9, 2.7), (1.4, 2.1), (0.6, 2.1), (0.0, 1.4), (0.0, 0.6), (0.6, 0.0), (1.4, 0.0), (2.0, 0.6), (2.0, 1.4), (1.4, 2.1)]],
        '9' => &[&[(0.2, 0.5), (0.7, 0.0), (1.4, 0.0), (2.0, 0.8), (2.0, 3.3), (1.4, 4.0), (0.6, 4.0), (0.0, 3.3), (0.0, 2.4), (0.6, 1.8), (2.0, 2.2)]],
        '.' => &[&[(0.2, 0.0), (0.2, 0.25)]],
        ',' => &[&[(0.4, 0.3), (0.1, -0.7)]],
        ':' => &[&[(0.3, 0.8), (0.3, 1.05)], &[(0.3, 2.6), (0.3, 2.85)]],
        '-' => &[&[(0.4, 2.0), (1.6, 2.0)]],
        '\'' => &[&[(0.3, 4.0), (0.1, 3.1)]],
        _ => &[],
    }
}

fn advance(c: char) -> f32 {
    match c {
        'I' | '1' => 2.1,
        '.' | ',' | ':' | '\'' => 1.2,
        ' ' => 1.7,
        'M' | 'W' => 2.95,
        _ => 2.85,
    }
}

/// Lettering by somebody who had a brush and no ruler, centred on the origin in the XY plane, `h` high.
pub fn words(b: &mut Builder, text: &str, h: f32, z: f32) {
    let k = h / 4.0;
    let long: f32 = text.chars().map(advance).sum::<f32>() - 0.85;
    let mut x = -long * 0.5;
    for (i, c) in text.chars().enumerate() {
        let wob = ((i as f32 * 2.3).sin() * 0.10, (i as f32 * 3.7).sin() * 0.03);
        // Narrow ones stand in the middle of their own little room.
        let back = if c == 'I' { 0.75 } else { 0.0 };
        for s in strokes(c) {
            let at = |q: &(f32, f32)| v3((x + q.0 - back + q.1 * wob.1) * k, (q.1 - 2.0 + wob.0) * k, z);
            for w in s.windows(2) {
                let (p, q) = (at(&w[0]), at(&w[1]));
                let d = (q - p).normalize_or(Vec3::X) * 0.16 * k;
                b.beam(p - d, q + d, h * 0.115, 0.012, Vec3::Z, 0.0);
            }
        }
        x += advance(c);
    }
}

/// A board with lines of writing on it, hanging flat on the XY plane and facing +Z. Returns half its height.
pub fn board(b: &mut Builder, lines: &[&str], h: f32, wood: u32, ink: u32) -> f32 {
    let wide = lines.iter().map(|l| l.chars().map(advance).sum::<f32>()).fold(0.0, f32::max) * h / 4.0;
    let (w, t) = (wide * 0.5 + h * 0.75, lines.len() as f32 * h * 0.82 + h * 0.30);
    b.with(plank_mat(wood));
    b.cube(Vec3::ZERO, v3(w, t, 0.028), 0.01);
    b.with(beam_mat(POST));
    for e in [-1.0f32, 1.0] {
        b.beam(v3(-w - 0.03, e * t, 0.0), v3(w + 0.03, e * t, 0.0), 0.06, 0.085, Vec3::Z, 0.0);
    }
    b.with(dab(ink));
    for (i, l) in lines.iter().enumerate() {
        b.at(v3(0.0, ((lines.len() - 1) as f32 * 0.5 - i as f32) * h * 1.62, 0.0), Quat::IDENTITY);
        words(b, l, h, 0.034);
        b.pop();
    }
    t
}

// ---------------------------------------------------------------- What the giants left

/// A block the size of a cart or of a house: hewn once, dropped since. It stands on its middle.
pub fn fallen(b: &mut Builder, half: Vec3, worn: f32, tone: f32, seed: u64) {
    let mut r = Rng::new(seed);
    let mut cuts = vec![];
    for (axis, h) in [(Vec3::X, half.x), (Vec3::Y, half.y), (Vec3::Z, half.z)] {
        for s in [-1.0f32, 1.0] {
            let n = (axis * s + v3(r.s(), r.s(), r.s()) * 0.035).normalize();
            cuts.push((n, h * r.range(0.97, 1.0)));
        }
    }
    // One or two corners did not survive it.
    for i in 0..8 {
        if r.chance(0.55) {
            let side = |bit: i32| if i & bit == 0 { -1.0f32 } else { 1.0 };
            let c = v3(side(1), side(2), side(4));
            let n = (c + v3(r.s(), r.s(), r.s()) * 0.4).normalize();
            cuts.push((n, n.dot(c * half) - half.min_element() * r.range(0.10, 0.45)));
        }
    }
    let tones: Vec<f32> = (0..16).map(|_| tone * r.range(0.92, 1.05)).collect();
    b.hewn_worn(&cuts, worn, &|i, _, edge| giant(if edge { tone * 1.10 } else { tones[i % 16] }));
}
