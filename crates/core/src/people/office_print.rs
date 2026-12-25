//! Patterns on cloth: checks, stripes, row upon row of knitting.

use crate::body::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::{pack_weights, Field};
use glam::{Vec2, Vec3};

/// A place on a garment.
#[derive(Clone, Copy)]
struct Dot {
    p: Vec3,
    n: Vec3,
    ao: f32,
    joints: [u8; 4],
    weights: [u8; 4],
}

/// A garment as it has come out, folds and all, to be printed on.
///
/// Laid on the solid it was cut from, a line would sink into it wherever its triangles cut a corner, and
/// would be lit by other normals. So this asks the triangles, and takes everything over from them.
pub(crate) struct Print {
    tris: Vec<[Dot; 3]>,
    /// Which of them lie in which cube of space: those of cube `i` are `list[first[i]..first[i + 1]]`.
    lo: Vec3,
    size: [usize; 3],
    first: Vec<u32>,
    list: Vec<u32>,
}
/// How big such a cube is.
const CUBE: f32 = 0.022;

impl Print {
    /// Everything that was put on `b` since its mesh had `from` indices.
    pub fn of(b: &Body, from: usize) -> Print {
        let dot = |i: u32| {
            let v = &b.mesh.verts[i as usize];
            Dot { p: v.v.pos.into(), n: unpack_normal(v.v.normal), ao: v.v.color[3] as f32 / 255.0, joints: v.joints, weights: v.weights }
        };
        let tris: Vec<[Dot; 3]> = b.mesh.idx[from..].chunks_exact(3).map(|t| [dot(t[0]), dot(t[1]), dot(t[2])]).collect();
        let (lo, hi) = tris.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |(a, b), d| (a.min(d.p), b.max(d.p)));
        let lo = lo - CUBE;
        let size = ((hi + CUBE - lo) / CUBE).ceil().to_array().map(|x| x as usize + 1);
        let mut print = Print { tris, lo, size, first: vec![0; size[0] * size[1] * size[2] + 1], list: vec![] };
        // Count, add up, then put them in.
        let cubes: Vec<(usize, u32)> = print.tris.iter().enumerate().flat_map(|(i, t)| print.touched(t).into_iter().map(move |c| (c, i as u32))).collect();
        for (c, _) in &cubes {
            print.first[c + 1] += 1;
        }
        for i in 1..print.first.len() {
            print.first[i] += print.first[i - 1];
        }
        let mut next = print.first.clone();
        print.list = vec![0; cubes.len()];
        for (c, i) in cubes {
            print.list[next[c] as usize] = i;
            next[c] += 1;
        }
        print
    }
    fn cube(&self, p: Vec3) -> Option<usize> {
        let q = ((p - self.lo) / CUBE).floor();
        let [x, y, z] = self.size;
        (q.min_element() >= 0.0 && (q.x as usize) < x && (q.y as usize) < y && (q.z as usize) < z).then(|| (q.z as usize * y + q.y as usize) * x + q.x as usize)
    }
    /// The cubes in which a ray that looks around every half a cube could find this triangle.
    fn touched(&self, t: &[Dot; 3]) -> Vec<usize> {
        let (a, b) = (t[0].p.min(t[1].p).min(t[2].p) - CUBE * 0.25, t[0].p.max(t[1].p).max(t[2].p) + CUBE * 0.25);
        let at = |p: Vec3| ((p - self.lo) / CUBE).floor().max(Vec3::ZERO).to_array().map(|x| x as usize);
        let (a, b) = (at(a), at(b));
        let mut v = vec![];
        for z in a[2]..=b[2].min(self.size[2] - 1) {
            for y in a[1]..=b[1].min(self.size[1] - 1) {
                v.extend((a[0]..=b[0].min(self.size[0] - 1)).map(|x| (z * self.size[1] + y) * self.size[0] + x));
            }
        }
        v
    }
    /// The first place where somebody who walks from `o` along `d`, at most `far`, comes out of the cloth.
    fn out(&self, o: Vec3, d: Vec3, far: f32) -> Option<Dot> {
        let mut best: Option<(f32, u32, f32, f32)> = None;
        let mut last = None;
        let mut s = 0.0;
        while s < far + CUBE && best.is_none_or(|b| s < b.0 + CUBE) {
            let c = self.cube(o + d * s);
            if let Some(c) = c.filter(|_| c != last) {
                for &i in &self.list[self.first[c] as usize..self.first[c + 1] as usize] {
                    let [p, q, r] = self.tris[i as usize].map(|x| x.p);
                    let (e, f) = (q - p, r - p);
                    let n = e.cross(f);
                    let along = n.dot(d);
                    if along <= 1e-12 {
                        continue;
                    }
                    let x = n.dot(p - o) / along;
                    if x < 0.0 || x > far || best.is_some_and(|b| b.0 <= x) {
                        continue;
                    }
                    let (h, k) = (o + d * x - p, 1.0 / n.length_squared());
                    let (u, v) = (h.cross(f).dot(n) * k, e.cross(h).dot(n) * k);
                    if u >= -1e-3 && v >= -1e-3 && u + v <= 1.002 {
                        best = Some((x, i, u, v));
                    }
                }
            }
            last = c;
            s += CUBE * 0.5;
        }
        let (x, i, u, v) = best?;
        let t = &self.tris[i as usize];
        let k = [1.0 - u - v, u, v];
        let mut w: Vec<(u8, f32)> = Vec::with_capacity(8);
        for (d, k) in t.iter().zip(k) {
            for (j, a) in d.joints.iter().zip(d.weights).filter(|q| q.1 > 0) {
                match w.iter_mut().find(|q| q.0 == *j) {
                    Some(q) => q.1 += a as f32 * k,
                    None => w.push((*j, a as f32 * k)),
                }
            }
        }
        w.sort_by(|a, b| b.1.total_cmp(&a.1));
        let (joints, weights) = pack_weights(&w);
        Some(Dot { p: o + d * x, n: (t[0].n * k[0] + t[1].n * k[1] + t[2].n * k[2]).normalize_or(d), ao: t[0].ao * k[0] + t[1].ao * k[1] + t[2].ao * k[2], joints, weights })
    }

    /// A line `w` wide through the places `path` of a chart, `lift` over the cloth. It ends where the cloth
    /// does and goes on where that does.
    pub fn line(&self, b: &mut Body, chart: &Chart, path: &[Vec2], w: f32, lift: f32, m: Mat) {
        /// No piece of it is longer than this: cloth is round.
        const PIECE: f32 = 0.0085;
        let find = |q: Vec2| {
            let (o, d) = (chart.ray)(q);
            let far = d.length();
            self.out(o, d / far, far).filter(|x| chart.keep.iter().all(|k| k(x.p)))
        };
        let mut on: Vec<Option<Dot>> = vec![find(path[0])];
        for q in path.windows(2) {
            let (a, b) = (on.last().copied().flatten(), find(q[1]));
            let long = match (a, b) { (Some(a), Some(b)) => a.p.distance(b.p), (None, None) => 0.0, _ => PIECE * 4.0 };
            let n = (long / PIECE).ceil().max(1.0) as usize;
            on.extend((1..n).map(|i| find(q[0].lerp(q[1], i as f32 / n as f32))));
            on.push(b);
        }
        let wide: &[f32] = if w > 0.0075 { &[-0.5, 0.0, 0.5] } else { &[-0.5, 0.5] };
        for run in on.split(|q| q.is_none()).filter(|r| r.len() > 1) {
            let run: Vec<Dot> = run.iter().flatten().copied().collect();
            let (n, start) = (run.len(), b.mesh.verts.len() as u32);
            let closed = n > 4 && run[0].p.distance(run[n - 1].p) < 0.001;
            let mut along = 0.0;
            for (i, c) in run.iter().enumerate() {
                let (a, z) = if closed { (run[(i + n - 2) % (n - 1)].p, run[(i + 1) % (n - 1)].p) } else { (run[i.saturating_sub(1)].p, run[(i + 1).min(n - 1)].p) };
                let side = c.n.cross(z - a).normalize_or(Vec3::Y);
                along += if i > 0 { c.p.distance(run[i - 1].p) } else { 0.0 };
                for x in wide {
                    let q = c.p + side * x * w;
                    let dot = if *x == 0.0 { *c } else { self.out(q - c.n * 0.012, c.n, 0.024).unwrap_or(Dot { p: q, ..*c }) };
                    let v = Vertex { pos: (dot.p + dot.n * lift).into(), uv: [along, x * w], normal: pack_normal(dot.n, 0.0), color: m.pack_color(dot.ao), mat: m.pack_mat() };
                    let mut v = SkinVertex::new(v, dot.joints, dot.weights);
                    // Printed, not sewn on: nothing about it has an outline.
                    v.hull[3] = 0;
                    b.mesh.verts.push(v);
                }
            }
            let k = wide.len() as u32;
            for i in 0..n as u32 - 1 {
                for j in 0..k - 1 {
                    let a = start + i * k + j;
                    b.mesh.idx.extend([a, a + k, a + k + 1, a, a + k + 1, a + 1]);
                }
            }
        }
    }
}

type Ray<'a> = Box<dyn Fn(Vec2) -> (Vec3, Vec3) + 'a>;
type Keep<'a> = Box<dyn Fn(Vec3) -> bool + 'a>;

/// How two numbers become a place on somebody: a walk from inside the body to the cloth, no longer than
/// it says. And which places count.
pub(crate) struct Chart<'a> {
    pub ray: Ray<'a>,
    pub keep: Vec<Keep<'a>>,
}

/// Where a sleeve is set in, as far as patterns are concerned: metres down the arm.
pub(crate) const SEAM: f32 = 0.030;

/// How far down the arm of side `s` a place is.
fn down(b: &Body, s: usize) -> impl Fn(Vec3) -> f32 + use<> {
    let (a, w) = (b.j(ARM[s]), b.j(HAND[s]));
    let d = (w - a).normalize();
    move |p| (p - a).dot(d)
}

impl<'a> Chart<'a> {
    fn between_sleeves(b: &Body, ray: Ray<'a>) -> Chart<'a> {
        let (l, r) = (down(b, L), down(b, R));
        Chart { ray, keep: vec![Box::new(move |p| if p.x < 0.0 { l(p) < SEAM } else { r(p) < SEAM })] }
    }
    /// Round the trunk: an angle, 0 being the front and growing to the right, and a height.
    pub fn trunk(b: &Body) -> Chart<'a> {
        let c = b.j(SPINE);
        Chart::between_sleeves(b, Box::new(move |q| (v3(c.x, q.y, c.z), v3(q.x.sin(), 0.0, -q.x.cos()) * 0.24)))
    }
    /// Over the shoulders: how far to the right, and an angle, 0 being straight ahead and a right angle
    /// straight up.
    pub fn over(b: &Body, mid: f32) -> Chart<'a> {
        let z = b.j(SPINE).z;
        Chart::between_sleeves(b, Box::new(move |q| (v3(q.x, mid, z), v3(0.0, q.y.sin(), -q.y.cos()) * 0.46)))
    }
    /// As one looks at somebody from in front (`z` -1) or from behind (1): right, and up.
    pub fn flat(b: &Body, z: f32) -> Chart<'a> {
        let c = b.j(SPINE);
        Chart::between_sleeves(b, Box::new(move |q| (v3(q.x, q.y, c.z), Vec3::Z * z * 0.24)))
    }
    /// Round the arm of side `s`: an angle, 0 being the back of it, and metres down from the shoulder.
    pub fn sleeve(b: &Body, s: usize) -> Chart<'a> {
        let (a, w) = (b.j(ARM[s]), b.j(HAND[s]));
        let d = (w - a).normalize();
        let x = d.cross(Vec3::Z).normalize();
        let on = down(b, s);
        Chart { ray: Box::new(move |q| (a + d * q.y, (x * q.x.sin() + Vec3::Z * q.x.cos()) * 0.125)), keep: vec![Box::new(move |p| on(p) > SEAM)] }
    }
    /// Only what `f` does not cover.
    pub fn under(mut self, f: &'a Field) -> Chart<'a> {
        self.keep.push(Box::new(move |p| f.eval(p) > -0.002));
        self
    }
    /// Only where `k` says so.
    pub fn only(mut self, k: impl Fn(Vec3) -> bool + 'a) -> Chart<'a> {
        self.keep.push(Box::new(k));
        self
    }
}

/// A row once round, at height (or depth) `y`.
pub(crate) fn round(y: f32) -> Vec<Vec2> {
    (0..=24).map(|i| Vec2::new(i as f32 / 24.0 * TAU, y)).collect()
}
/// The same as a zigzag of `n` waves, `high` from top to bottom. Two that disagree in sign are diamonds.
pub(crate) fn zigzag(y: f32, high: f32, n: usize) -> Vec<Vec2> {
    (0..=n * 2).map(|i| Vec2::new(i as f32 / (n * 2) as f32 * TAU, y + high * if i % 2 == 0 { 0.5 } else { -0.5 })).collect()
}
