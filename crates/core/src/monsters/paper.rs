//! Paper to fold things out of: facets with two sides and a thin edge, what is written on them, and
//! the pen that goes round each of them.
//!
//! A facet knows where it lies on its page, so whatever is printed there runs on from one to the
//! next when the page lies flat, and in all directions once it has been folded.

use crate::body::cloth;
use crate::math::*;
use crate::mesh::*;
use crate::sdf::pack_weights;
use glam::{Vec2, Vec3};

/// How thick paper is here. The real thing would have no edge to catch the light.
const THICK: f32 = 0.0046;
/// How far print stands off the page, so that it never flickers.
const LIFT: f32 = 0.0013;
/// How far the line drawn round a facet stands out beyond it.
const RIM: f32 = 0.0036;

/// One mark on a page: a convex shape, in metres, x across and y down.
#[derive(Clone, Debug)]
pub struct Stroke {
    at: Vec<Vec2>,
    mat: Mat,
    lo: Vec2,
    hi: Vec2,
}

impl Stroke {
    pub fn new(at: Vec<Vec2>, mat: Mat) -> Stroke {
        let (lo, hi) = at.iter().fold((Vec2::MAX, Vec2::MIN), |b, p| (b.0.min(*p), b.1.max(*p)));
        Stroke { at, mat, lo, hi }
    }
}

/// A kind of paper: its two sides, its edge, the line drawn round it, and what it says.
#[derive(Clone)]
pub struct Stock {
    pub front: Mat,
    pub back: Mat,
    pub edge: Mat,
    pub ink: Mat,
    pub print: Vec<Stroke>,
    /// And on the other side.
    pub lining: Vec<Stroke>,
    /// How big the page is.
    pub size: Vec2,
}

impl Stock {
    pub fn plain(front: u32, back: u32, size: Vec2) -> Stock {
        let f = cloth(front);
        Stock { front: f, back: cloth(back), edge: cloth(front).tint(1.12), ink: cloth(0x3a3238), print: vec![], lining: vec![], size }
    }
    /// The other way round, with nothing on it.
    pub fn turned(&self) -> Stock {
        Stock { front: self.back, back: self.front, edge: self.back.tint(1.2), print: self.lining.clone(), lining: vec![], ..self.clone() }
    }
    /// The same, blank.
    pub fn blank(&self) -> Stock {
        Stock { print: vec![], lining: vec![], ..self.clone() }
    }
}

/// Which joints hold a point of a facet, by where it is between the corners.
type Hold = ([u8; 4], [u8; 4]);

/// Makes figures out of facets.
#[derive(Default)]
pub struct Folder {
    pub mesh: SkinMesh,
    /// If there is one, facets turn their printed side away from it, whichever way round their
    /// corners are given.
    pub heart: Option<Vec3>,
    /// Counts scraps, so that no two show the same part of a page.
    scraps: i32,
}

/// The same paper in the light in which a painter would show it: what looks up is a little lighter
/// than what looks to the side, and that than what looks down, on top of what the sun does.
fn toned(m: Mat, k: f32) -> Mat {
    let warm = Vec3::new(1.0, 0.985, 0.945);
    Mat { color: m.color * k * Vec3::ONE.lerp(warm, saturate((1.0 - k) * 5.0)), ..m }
}
pub fn tone_of(n: Vec3, chance: f32) -> f32 {
    lerp(0.76, 1.05, 0.5 + 0.5 * n.dot(Vec3::new(0.34, 0.82, -0.46))) + 0.05 * (chance - 0.5)
}

/// The normal of a flat outline, counter-clockwise seen from where it points.
fn normal(p: &[Vec3]) -> Vec3 {
    let mut n = Vec3::ZERO;
    for i in 0..p.len() {
        n += (p[i] - p[0]).cross(p[(i + 1) % p.len()] - p[0]);
    }
    n.normalize_or(Vec3::Y)
}

/// What of `shape` lies inside of `frame`; both convex.
pub fn cut(shape: &[Vec2], frame: &[Vec2]) -> Vec<Vec2> {
    let area: f32 = (0..frame.len()).map(|i| frame[i].perp_dot(frame[(i + 1) % frame.len()])).sum();
    let mut out = shape.to_vec();
    for i in 0..frame.len() {
        let (a, b) = (frame[i], frame[(i + 1) % frame.len()]);
        let side = |p: Vec2| (b - a).perp_dot(p - a) * area.signum();
        let mut kept = Vec::with_capacity(out.len() + 1);
        for k in 0..out.len() {
            let (p, q) = (out[k], out[(k + 1) % out.len()]);
            let (x, y) = (side(p), side(q));
            if x >= 0.0 {
                kept.push(p);
            }
            if (x > 0.0) != (y > 0.0) && (x - y).abs() > 1e-9 {
                kept.push(p.lerp(q, (x / (x - y)).clamp(0.0, 1.0)));
            }
        }
        out = kept;
        if out.len() < 3 {
            return vec![];
        }
    }
    out
}

impl Folder {
    fn face(&mut self, p: &[Vec3], n: Vec3, mat: Mat, pen: i8, hull: &dyn Fn(usize) -> Vec3, hold: &dyn Fn(usize) -> Hold) {
        let base = self.mesh.verts.len() as u32;
        for (i, q) in p.iter().enumerate() {
            let v = Vertex { pos: (*q).into(), uv: [0.0, 0.0], normal: pack_normal(n, 0.0), color: mat.pack_color(1.0), mat: mat.pack_mat() };
            let (joints, weights) = hold(i);
            let h = hull(i) * 127.0;
            self.mesh.verts.push(SkinVertex { v, joints, weights, hull: [h.x.round() as i8, h.y.round() as i8, h.z.round() as i8, pen] });
        }
        for i in 1..p.len() as u32 - 1 {
            self.mesh.idx.extend([base, base + i, base + i + 1]);
        }
    }

    /// A facet: its corners in space, counter-clockwise seen from the printed side, which joint
    /// holds each of them, and where they lie on the page. `tone` is how light it is.
    pub fn facet(&mut self, p: &[Vec3], joints: &[u8], on: &[Vec2], tone: f32, s: &Stock) {
        let k = p.len();
        let n = normal(p);
        let t = n * THICK * 0.5;
        let rev = |i: usize| k - 1 - i;
        // The pen goes outwards within the plane of the facet: a fold that points at us gets a
        // line, one that points away gets none, and neither does a page that lies flat.
        let out: Vec<Vec3> = (0..k)
            .map(|i| {
                let (a, b, c) = (p[(i + k - 1) % k], p[i], p[(i + 1) % k]);
                ((b - a).cross(n).normalize_or_zero() + (c - b).cross(n).normalize_or_zero()).normalize_or(n)
            })
            .collect();
        let one = |i: usize| -> Hold { ([joints[i], 0, 0, 0], [255, 0, 0, 0]) };
        let up: Vec<Vec3> = p.iter().map(|q| *q + t).collect();
        let down: Vec<Vec3> = p.iter().rev().map(|q| *q - t).collect();
        self.face(&up, n, toned(s.front, tone), 0, &|i| out[i], &one);
        self.face(&down, -n, toned(s.back, tone), 0, &|i| out[rev(i)], &|i| one(rev(i)));
        for i in 0..k {
            let j = (i + 1) % k;
            let side = (p[j] - p[i]).cross(n).normalize_or(n);
            self.face(&[p[i] + t, p[i] - t, p[j] - t, p[j] + t], side, s.edge, 0, &|_| side, &|c| one([i, i, j, j][c]));
        }
        // Between the two sides lies a sheet of pure line, a little larger than they are.
        let wide: Vec<Vec3> = (0..k)
            .map(|i| {
                let (a, b, c) = (p[(i + k - 1) % k], p[i], p[(i + 1) % k]);
                let (u, w) = ((b - a).cross(n).normalize_or_zero(), (c - b).cross(n).normalize_or_zero());
                b + ((u + w) / (1.0 + u.dot(w)).max(0.12)).clamp_length_max(3.2) * RIM
            })
            .collect();
        self.face(&wide, n, s.ink, PEN, &|i| out[i], &one);
        let back: Vec<Vec3> = wide.iter().rev().copied().collect();
        self.face(&back, -n, s.ink, PEN, &|i| out[rev(i)], &|i| one(rev(i)));
        self.write(p, joints, on, &s.print, n);
        self.write(p, joints, on, &s.lining, -n);
    }

    /// Puts on it what stands on that part of the page.
    fn write(&mut self, p: &[Vec3], joints: &[u8], on: &[Vec2], print: &[Stroke], n: Vec3) {
        if print.is_empty() {
            return;
        }
        // The three corners that span it best.
        let k = p.len();
        let area = |c: &[usize; 3]| (on[c[1]] - on[c[0]]).perp_dot(on[c[2]] - on[c[0]]);
        let mut best = [0, 1, 2];
        for a in 0..k {
            for b in a + 1..k {
                for c in b + 1..k {
                    if area(&[a, b, c]).abs() > area(&best).abs() {
                        best = [a, b, c];
                    }
                }
            }
        }
        let whole = area(&best);
        if whole.abs() < 1e-7 {
            return;
        }
        let [a, b, c] = best;
        let part = |q: Vec2| {
            let (u, v) = ((q - on[a]).perp_dot(on[c] - on[a]) / whole, (on[b] - on[a]).perp_dot(q - on[a]) / whole);
            [1.0 - u - v, u, v]
        };
        let same = joints.iter().all(|j| *j == joints[0]);
        let (lo, hi) = on.iter().fold((Vec2::MAX, Vec2::MIN), |m, q| (m.0.min(*q), m.1.max(*q)));
        let up = n * (THICK * 0.5 + LIFT);
        for s in print {
            if s.lo.x > hi.x || s.lo.y > hi.y || s.hi.x < lo.x || s.hi.y < lo.y {
                continue;
            }
            let q = cut(&s.at, on);
            if q.len() < 3 {
                continue;
            }
            let w: Vec<[f32; 3]> = q.iter().map(|q| part(*q)).collect();
            let mut at: Vec<Vec3> = w.iter().map(|w| p[a] * w[0] + p[b] * w[1] + p[c] * w[2] + up).collect();
            let mut held: Vec<Hold> = w
                .iter()
                .map(|w| if same { ([joints[0], 0, 0, 0], [255, 0, 0, 0]) } else { pack_weights(&[(joints[a], w[0].max(0.0)), (joints[b], w[1].max(0.0)), (joints[c], w[2].max(0.0))]) })
                .collect();
            if normal(&at).dot(n) < 0.0 {
                at.reverse();
                held.reverse();
            }
            self.face(&at, n, s.mat, 0, &|_| n, &|i| held[i]);
        }
    }

    /// A facet for which it does not matter where on the page it was: somewhere, with the lines
    /// running along `along`.
    pub fn scrap(&mut self, p: &[Vec3], joints: &[u8], along: Vec3, s: &Stock) {
        self.scraps += 1;
        let (mut p, mut joints) = (p.to_vec(), joints.to_vec());
        let mut n = normal(&p);
        if self.heart.is_some_and(|h| (p.iter().sum::<Vec3>() / p.len() as f32 - h).dot(n) < 0.0) {
            p.reverse();
            joints.reverse();
            n = -n;
        }
        let u = (along - n * along.dot(n)).normalize_or(n.any_orthonormal_vector());
        let v = u.cross(n);
        let mid = p.iter().sum::<Vec3>() / p.len() as f32;
        let r = p.iter().map(|q| q.distance(mid)).fold(0.0, f32::max);
        let room = (s.size * 0.5 - r).max(Vec2::ZERO);
        let k = self.scraps;
        let at = Vec2::new(hash01(k, 3, 11) * 2.0 - 1.0, hash01(k, 7, 11) * 2.0 - 1.0) * room;
        let on: Vec<Vec2> = p.iter().map(|q| at + Vec2::new((*q - mid).dot(u), (*q - mid).dot(v))).collect();
        self.facet(&p, &joints, &on, tone_of(n, hash01(k, 5, 23)), s);
    }
    /// The same held by one joint alone.
    pub fn stiff(&mut self, p: &[Vec3], joint: u8, along: Vec3, s: &Stock) {
        self.scrap(p, &vec![joint; p.len()], along, s);
    }
    /// The same on the right and, mirrored, on the left. `joints` are those of the left and the
    /// right side.
    pub fn both(&mut self, p: &[Vec3], joints: [u8; 2], along: Vec3, s: &Stock) {
        self.stiff(p, joints[1], along, s);
        let m = Vec3::new(-1.0, 1.0, 1.0);
        let q: Vec<Vec3> = p.iter().rev().map(|p| *p * m).collect();
        let heart = self.heart;
        self.heart = heart.map(|h| h * m);
        self.stiff(&q, joints[0], along * m, s);
        self.heart = heart;
    }
    /// A single facet that turns its printed side towards `out`.
    pub fn facing(&mut self, p: &[Vec3], joint: u8, out: Vec3, along: Vec3, s: &Stock) {
        let heart = self.heart.replace(p.iter().sum::<Vec3>() / p.len() as f32 - out);
        self.stiff(p, joint, along, s);
        self.heart = heart;
    }
    /// Something flat without print or edge: an eye, the end of a nose. Seen from one side only.
    pub fn spot(&mut self, p: &[Vec3], joint: u8, mat: Mat) {
        let n = normal(p);
        self.face(p, n, mat, 0, &|_| n, &|_| ([joint, 0, 0, 0], [255, 0, 0, 0]));
    }
    pub fn spots(&mut self, p: &[Vec3], joints: [u8; 2], mat: Mat) {
        self.spot(p, joints[1], mat);
        let q: Vec<Vec3> = p.iter().rev().map(|p| *p * Vec3::new(-1.0, 1.0, 1.0)).collect();
        self.spot(&q, joints[0], mat);
    }
}

// ---------------------------------------------------------------- What is written on it

/// A line from one point to another.
pub fn line(out: &mut Vec<Stroke>, a: Vec2, b: Vec2, w: f32, mat: Mat) {
    let d = (b - a).normalize_or(Vec2::X) * w * 0.5;
    let s = d.perp();
    out.push(Stroke::new(vec![a - d + s, b + d + s, b + d - s, a - d - s], mat));
}

/// A line through many points.
pub fn path(out: &mut Vec<Stroke>, p: &[Vec2], w: f32, mat: Mat) {
    p.windows(2).for_each(|q| line(out, q[0], q[1], w, mat));
}

/// Letters nobody has ever used: strokes in a box three fifths as wide as it is high, y down.
const SIGNS: [&[[f32; 4]]; 14] = [
    &[[0.10, 0.00, 0.10, 1.00], [0.10, 1.00, 0.52, 1.00]],
    &[[0.30, 0.00, 0.30, 1.00], [0.04, 0.34, 0.56, 0.34]],
    &[[0.05, 1.00, 0.30, 0.10], [0.30, 0.10, 0.55, 1.00]],
    &[[0.08, 0.08, 0.52, 0.08], [0.52, 0.08, 0.10, 1.00]],
    &[[0.10, 0.00, 0.10, 0.52], [0.10, 0.52, 0.52, 0.52], [0.52, 0.52, 0.52, 1.00]],
    &[[0.30, 0.34, 0.30, 1.00], [0.22, 0.04, 0.38, 0.04]],
    &[[0.05, 0.20, 0.30, 1.00], [0.30, 1.00, 0.55, 0.20]],
    &[[0.10, 0.00, 0.52, 0.50], [0.52, 0.50, 0.10, 1.00]],
    &[[0.10, 0.30, 0.10, 1.00], [0.10, 0.30, 0.52, 0.30], [0.52, 0.30, 0.52, 1.00]],
    &[[0.52, 0.00, 0.10, 0.30], [0.10, 0.30, 0.10, 1.00], [0.10, 1.00, 0.52, 0.70]],
    &[[0.10, 0.62, 0.52, 0.62], [0.30, 0.20, 0.30, 0.36], [0.30, 0.86, 0.30, 1.00]],
    &[[0.06, 0.50, 0.30, 0.10], [0.30, 0.10, 0.54, 0.50], [0.54, 0.50, 0.30, 0.90], [0.30, 0.90, 0.06, 0.50]],
    &[[0.10, 0.00, 0.10, 1.00], [0.34, 0.00, 0.34, 1.00]],
    &[[0.52, 0.00, 0.52, 1.00], [0.10, 0.50, 0.52, 0.50]],
];

/// One of them, `h` high, its upper left corner at `at`.
fn sign(out: &mut Vec<Stroke>, at: Vec2, h: f32, which: usize, mat: Mat) {
    for s in SIGNS[which % SIGNS.len()] {
        line(out, at + Vec2::new(s[0], s[1]) * h, at + Vec2::new(s[2], s[3]) * h, h * 0.15, mat);
    }
}

/// A row of words from `at` to the right, as long as `w`.
fn words(out: &mut Vec<Stroke>, at: Vec2, w: f32, h: f32, r: &mut Rng, mat: Mat) {
    let mut x = 0.0;
    while x < w - h {
        for _ in 0..2 + r.below(5) {
            if x < w - h {
                sign(out, at + Vec2::new(x, 0.0), h, r.below(SIGNS.len()), mat);
                x += h * 0.74;
            }
        }
        x += h * 0.62;
    }
}

/// An account book: pale rules, a red margin, columns of figures that somebody has added up.
pub fn ledger(size: Vec2, seed: u64) -> Vec<Stroke> {
    let mut r = Rng::new(seed);
    let mut o = vec![];
    let h = size * 0.5;
    let (rule, red, ink) = (cloth(0xa9bcd8), cloth(0xd9604c), cloth(0x39436a));
    let step = 0.0520;
    let head = 0.150;
    let rows = ((size.y - head - 0.04) / step) as usize;
    for i in 0..=rows {
        let y = -h.y + head + i as f32 * step;
        line(&mut o, Vec2::new(-h.x, y), Vec2::new(h.x, y), 0.0042, rule);
    }
    let cols = [-0.62f32, 0.16, 0.44, 0.72];
    for (i, c) in cols.iter().enumerate() {
        for d in if i == 0 { vec![-0.007f32, 0.007] } else { vec![0.0] } {
            line(&mut o, Vec2::new(c * h.x + d, -h.y), Vec2::new(c * h.x + d, h.y), 0.0048, red);
        }
    }
    line(&mut o, Vec2::new(-h.x, -h.y + head - 0.018), Vec2::new(h.x, -h.y + head - 0.018), 0.010, ink);
    words(&mut o, Vec2::new(-0.50 * h.x, -h.y + 0.042), size.x * 0.52, 0.060, &mut r, ink);
    let sh = 0.0270;
    for i in 0..rows {
        let y = -h.y + head + (i as f32 + 0.36) * step;
        if r.chance(0.12) {
            continue;
        }
        sign(&mut o, Vec2::new(-0.86 * h.x, y), sh, i * 5, ink);
        words(&mut o, Vec2::new(-0.56 * h.x, y), size.x * 0.5 * r.range(0.36, 0.66), sh, &mut r, ink);
        for c in &cols[1..] {
            let n = 2 + r.below(3);
            let m = if r.chance(0.14) { red } else { ink };
            for k in 0..n {
                sign(&mut o, Vec2::new((c + 0.24) * h.x - k as f32 * sh * 0.78, y), sh, r.below(SIGNS.len()), m);
            }
        }
    }
    o
}

/// Land nobody has been to: hills in rings, a river, a way with a cross at the end of it.
pub fn map(size: Vec2, seed: u64) -> Vec<Stroke> {
    let mut r = Rng::new(seed);
    let mut o = vec![];
    let h = size * 0.5;
    let (grid, hill, water, way, ink) = (cloth(0xcdd4b0), cloth(0xb08a58), cloth(0x5d9ec4), cloth(0xd2452f), cloth(0x4a4436));
    for i in 1..6 {
        let t = i as f32 / 6.0 * 2.0 - 1.0;
        line(&mut o, Vec2::new(t * h.x, -h.y), Vec2::new(t * h.x, h.y), 0.0034, grid);
        line(&mut o, Vec2::new(-h.x, t * h.y), Vec2::new(h.x, t * h.y), 0.0034, grid);
    }
    for (c, n, big) in [(Vec2::new(-0.44, -0.42), 6, 0.34f32), (Vec2::new(0.50, 0.10), 5, 0.30), (Vec2::new(-0.36, 0.56), 5, 0.27), (Vec2::new(0.62, -0.74), 3, 0.18)] {
        let (p, q) = (r.f() * TAU, r.f() * TAU);
        for k in 0..n {
            let rad = big * (k as f32 + 0.7) / n as f32;
            let ring: Vec<Vec2> = (0..=30)
                .map(|i| {
                    let a = i as f32 / 30.0 * TAU;
                    let w = 1.0 + 0.20 * (a * 2.0 + p + 0.2 * k as f32).sin() + 0.11 * (a * 3.0 + q).sin();
                    c * h + Vec2::new(a.cos() * 1.15, a.sin()) * rad * w
                })
                .collect();
            path(&mut o, &ring, if k % 3 == 2 { 0.0062 } else { 0.0038 }, hill);
        }
    }
    let river: Vec<Vec2> = (0..=26).map(|i| { let t = i as f32 / 26.0; Vec2::new((t * 2.0 - 1.0) * h.x, h.y * (0.28 - 0.52 * t + 0.16 * (t * 9.0).sin() + 0.05 * (t * 23.0).sin())) }).collect();
    path(&mut o, &river, 0.024, water);
    path(&mut o, &river, 0.008, cloth(0xa9d4e4));
    // On foot, by the look of it.
    let feet = [Vec2::new(-0.86, 0.86), Vec2::new(-0.50, 0.30), Vec2::new(-0.02, 0.36), Vec2::new(0.06, -0.20), Vec2::new(0.34, -0.42), Vec2::new(0.20, -0.72)];
    let long: Vec<Vec3> = feet.iter().map(|p| (*p * h).extend(0.0)).collect();
    for i in (0..56).step_by(2) {
        let (a, b) = (curve(&long, i as f32 / 56.0), curve(&long, (i as f32 + 1.1) / 56.0));
        line(&mut o, a.truncate(), b.truncate(), 0.0095, way);
    }
    let x = feet[5] * h;
    for s in [-1.0f32, 1.0] {
        line(&mut o, x + Vec2::new(-0.042 * s, -0.042), x + Vec2::new(0.042 * s, 0.042), 0.0140, way);
    }
    for (at, w) in [(Vec2::new(-0.72, -0.86), 0.20f32), (Vec2::new(0.28, 0.44), 0.16), (Vec2::new(-0.80, 0.20), 0.13), (Vec2::new(0.10, 0.80), 0.24), (Vec2::new(0.36, -0.94), 0.17)] {
        words(&mut o, at * h, w, 0.028, &mut r, ink);
    }
    o
}

/// A tune: staves, and notes for an instrument with other ideas.
pub fn music(size: Vec2, seed: u64) -> Vec<Stroke> {
    let mut r = Rng::new(seed);
    let mut o = vec![];
    let h = size * 0.5;
    let (stave, ink) = (cloth(0x8d8574), cloth(0x2c2a36));
    let gap = 0.0130;
    let mut y = -h.y + 0.05;
    while y + gap * 6.0 < h.y {
        for k in 0..5 {
            line(&mut o, Vec2::new(-h.x * 0.92, y + gap * k as f32), Vec2::new(h.x * 0.92, y + gap * k as f32), 0.0022, stave);
        }
        // Something like a clef.
        let c = Vec2::new(-h.x * 0.84, y + gap * 2.0);
        path(&mut o, &(0..=12).map(|i| { let a = i as f32 / 12.0 * TAU * 1.4; c + Vec2::new(a.cos(), a.sin()) * gap * (0.5 + 1.6 * i as f32 / 12.0) }).collect::<Vec<_>>(), 0.0042, ink);
        let mut x = -h.x * 0.66;
        while x < h.x * 0.88 {
            let p = Vec2::new(x, y + gap * (r.below(9) as f32) * 0.5);
            let s = gap * 0.62;
            o.push(Stroke::new(vec![p + Vec2::new(-s * 1.3, 0.0), p + Vec2::new(0.0, -s), p + Vec2::new(s * 1.3, 0.0), p + Vec2::new(0.0, s)], ink));
            let up = if p.y > y + gap * 2.0 { -1.0 } else { 1.0 };
            let top = p + Vec2::new(-up * s, up * gap * 2.9);
            line(&mut o, p + Vec2::new(-up * s, 0.0), top, 0.0032, ink);
            if r.chance(0.4) {
                line(&mut o, top, top + Vec2::new(gap * 1.4, -up * gap * 0.8), 0.0052, ink);
            }
            x += gap * [2.2f32, 3.0, 4.2][r.below(3)];
        }
        y += gap * 8.6;
    }
    o
}

/// A page out of a book: a heading, a great first letter, and rows that are only rows from here.
pub fn prose(size: Vec2, seed: u64) -> Vec<Stroke> {
    let mut r = Rng::new(seed);
    let mut o = vec![];
    let h = size * 0.5;
    let (ink, red) = (cloth(0x85786a), cloth(0xc2402e));
    let step = size.y / 15.0;
    words(&mut o, Vec2::new(-h.x * 0.55, -h.y + step * 0.9), h.x * 1.2, step * 0.72, &mut r, ink);
    let tall = step * 2.3;
    sign(&mut o, Vec2::new(-h.x * 0.80, -h.y + step * 2.7), tall, r.below(SIGNS.len()), red);
    for i in 0..11 {
        let y = -h.y + step * (3.0 + i as f32);
        let mut x = if i < 3 { -h.x * 0.80 + tall * 0.75 } else { -h.x * 0.80 };
        let end = if i == 10 { r.range(-0.1, 0.4) } else { 0.80 } * h.x;
        while x < end {
            let w = (h.x * r.range(0.16, 0.46)).min(end - x);
            if w > h.x * 0.07 {
                line(&mut o, Vec2::new(x + step * 0.18, y), Vec2::new((x + w - step * 0.18).max(x + step * 0.2), y), step * 0.30, ink);
            }
            x += w + h.x * 0.09;
        }
    }
    o
}

/// Close print in two columns, for something one is not meant to read to the end.
pub fn terms(size: Vec2, seed: u64) -> Vec<Stroke> {
    let mut r = Rng::new(seed);
    let mut o = vec![];
    let h = size * 0.5;
    let (ink, red) = (cloth(0x8d7f6c), cloth(0xc2402e));
    let step = 0.0300;
    for col in 0..2 {
        let (x0, x1) = ([-0.92f32, 0.06][col] * h.x, [-0.06f32, 0.92][col] * h.x);
        let mut y = -h.y + 0.06;
        while y < h.y - 0.05 {
            // A clause begins with its number, in red.
            sign(&mut o, Vec2::new(x0, y - 0.012), 0.024, r.below(SIGNS.len()), red);
            for i in 0..2 + r.below(5) {
                let end = if r.chance(0.25) { lerp(x0, x1, r.range(0.4, 0.8)) } else { x1 };
                let mut x = x0 + if i == 0 { 0.036 } else { 0.0 };
                while x < end - 0.02 {
                    let w = r.range(0.030, 0.105).min(end - x);
                    line(&mut o, Vec2::new(x + 0.005, y), Vec2::new(x + w - 0.005, y), 0.0082, ink);
                    x += w + 0.014;
                }
                y += step;
            }
            y += step * 0.8;
        }
    }
    o
}

/// The inside of an envelope, so that nobody can read it against the light.
pub fn hatching(size: Vec2, gap: f32, mat: Mat) -> Vec<Stroke> {
    let h = size * 0.5;
    let n = ((size.x + size.y) / gap) as usize;
    let mut o = vec![];
    for i in 1..n {
        let c = -h.x - h.y + i as f32 * gap;
        // The line x + y = c within the page.
        let (x0, x1) = ((c - h.y).max(-h.x), (c + h.y).min(h.x));
        if x1 - x0 > gap {
            line(&mut o, Vec2::new(x0, c - x0), Vec2::new(x1, c - x1), gap * 0.30, mat);
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn print_stays_on_its_facet() {
        let mut s = Stock::plain(0xffffff, 0x8090c0, Vec2::splat(1.0));
        s.print = ledger(s.size, 1);
        let p = [Vec3::new(-0.2, 1.0, -0.1), Vec3::new(-0.1, 1.0, 0.3), Vec3::new(0.3, 1.0, 0.0)];
        let on: Vec<Vec2> = p.iter().map(|p| Vec2::new(p.x, p.z)).collect();
        let mut f = Folder::default();
        f.facet(&p, &[3, 3, 3], &on, 1.0, &s);
        assert!(f.mesh.verts.len() > 60, "nothing is written on it");
        for v in &f.mesh.verts {
            let q = Vec3::from(v.v.pos);
            assert!(q.x > -0.21 && q.x < 0.31 && q.z > -0.11 && q.z < 0.31 && (q.y - 1.0).abs() < 0.01, "{q}");
            assert_eq!(v.joints[0], 3);
        }
    }

    /// Every side of a facet looks the way it says it does.
    #[test]
    fn facets_face_outwards() {
        let mut s = Stock::plain(0xffffff, 0x8090c0, Vec2::splat(1.0));
        s.print = map(s.size, 2);
        s.lining = hatching(s.size, 0.03, cloth(0x4050a0));
        let mut f = Folder::default();
        f.stiff(&[Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.4, 0.1, 0.0), Vec3::new(0.3, 0.5, 0.1), Vec3::new(0.0, 0.4, 0.1)], 0, Vec3::X, &s);
        for t in f.mesh.idx.chunks(3) {
            let v = [0, 1, 2].map(|k| f.mesh.verts[t[k] as usize]);
            let p = v.map(|v| Vec3::from(v.v.pos));
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            assert!(n.length() < 1e-9 || n.dot(unpack_normal(v[0].v.normal)) > 0.0);
        }
    }
}
