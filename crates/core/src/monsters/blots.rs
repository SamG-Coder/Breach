//! Blots: drops of living ink. They hop like jelly and sulk like clerks.
//!
//! What tells one what they are up to is all in the outline. Before a jump they lie down flat and a
//! ring of ink spreads round them, which looks like fear and is the opposite. Where they land a
//! crown stands up. And where the light of a lamp begins they stop, whatever they were doing, and
//! flatten against it like water against a pane: see [`Ink::edge`] and [`pressed`].

use crate::beast::Jelly;
use crate::body::cloth;
use crate::math::*;
use crate::mesh::*;
use crate::scene::{joint, Joint};
use crate::sdf::pack_weights;
use crate::tailor::grid;
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use std::sync::OnceLock;

/// Body and core of each kind: common, red, gold. The numbers follow on those of
/// [`crate::beast::GELS`].
pub const INKS: [(u32, u32); 3] = [(0x181c30, 0x090b14), (0xc93520, 0x7c1512), (0xeeac24, 0xa8620c)];
/// The same where it is thin and the light comes through: the foot, the rim of a splash.
const THIN: [u32; 3] = [0x34509c, 0xff7452, 0xffe07a];
/// Its shine is painted on and not left to the sun.
const WET: f32 = 0.50;
const PAPER: u32 = 0xfbf4e4;
const DARK: u32 = 0x0b0d16;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

// ---------------------------------------------------------------- Joints

/// Those of a [`Jelly`] come first: base, middle, top, eyes (here the left one), mouth. Then base,
/// middle and top once more for the side that is pressed against something.
const EYE: [usize; 2] = [3, PANE + 4];
const MOUTH: usize = 4;
const FRONT: usize = 5;
const PUPIL: [usize; 2] = [8, PANE + 5];
const LID: usize = 9;
const CROWN: usize = 11;
const RING: usize = 12;
const DRIP: usize = 13;
const DRIPS: usize = 8;
/// The face one makes at a window, and where it looks.
const PANE: usize = DRIP + DRIPS;
const STARE: usize = PANE + 1;
const SPLASH: usize = PANE + 2;
/// The mouth while it is shut.
const FROWN: usize = PANE + 3;
pub const JOINTS: usize = PANE + 6;

/// How far before the middle of a Blot of size one the light begins when it is pressed against it.
pub const EDGE: f32 = 0.30;

/// What a Blot is up to, besides wobbling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ink {
    /// The ring of ink round its foot, 0 to 1. It spreads before every jump and is drawn in again
    /// just before it leaves the ground.
    pub ring: f32,
    /// The crown that stands up where it has come down: from 0, highest at a third, gone at 1.
    pub crown: f32,
    /// Pressed flat on the front, as far as it goes at 1.
    pub edge: f32,
    /// How it takes things: -1 furious, 0 sulking, 1 startled.
    pub mood: f32,
    /// Where it looks, right and up, -1 to 1.
    pub gaze: Vec2,
    /// It has burst: 0 not yet, 0.3 a splash on the ground, from there on it dries.
    pub burst: f32,
    /// So that no two do the same at the same time.
    pub seed: f32,
}

impl Default for Ink {
    fn default() -> Self {
        Ink { ring: 0.0, crown: 0.0, edge: 0.0, mood: 0.0, gaze: Vec2::ZERO, burst: 0.0, seed: 0.0 }
    }
}

/// Height of the eyes of each kind, how far apart they are, and how big.
const FACE: [(f32, f32, f32); 3] = [(0.365, 0.150, 1.0), (0.330, 0.165, 1.02), (0.330, 0.118, 0.84)];

/// Where a direction from the middle meets the skin.
fn shape(kind: usize, d: Vec3) -> Vec3 {
    let a = d.x.atan2(-d.z);
    let up = d.y.max(0.0);
    // Below it stands broad on the ground, and its foot is not quite round.
    let stand = |n: f32| (1.0 - d.y.abs().powf(n)).max(0.0).powf(1.0 / n);
    let round = (1.0 - d.y * d.y).max(0.0).sqrt();
    let toes = |k: f32| k * smoothstep(-0.45, -0.95, d.y) * (0.6 + 0.4 * (a * 7.0 + 0.6).sin()) * stand(3.4);
    let dir = v(d.x, 0.0, d.z).normalize_or_zero();
    match kind {
        0 => {
            // A drop that has settled, with a tip that has not.
            let r = if d.y < 0.0 { 0.455 * stand(3.0) } else { 0.455 * round * (1.0 - 0.17 * up * up) };
            let y = if d.y > 0.0 { 0.215 + 0.395 * d.y + 0.215 * up.powi(9) } else { 0.215 * (1.0 + d.y) };
            let tip = ((y - 0.52) / 0.30).max(0.0);
            dir * (r + toes(0.055)) + v(0.150 * tip * tip, y.max(0.004) - 0.050 * tip.powi(4), 0.040 * tip * tip)
        }
        1 => {
            // Flat on top and hollow there, as if somebody had just lifted a stamp off it.
            let r = 0.470 * stand(if d.y < 0.0 { 3.0 } else { 2.9 });
            let y = 0.285 + 0.300 * d.y;
            let dish = 0.060 * smoothstep(0.30, 0.10, r) * step01(d.y);
            dir * (r + toes(0.050)) + v(0.0, y.max(0.004) - dish, 0.0)
        }
        _ => {
            // Small, upright, and thinks something of itself.
            let r = if d.y < 0.0 { 0.350 * stand(3.0) } else { 0.350 * round * (1.0 - 0.30 * up) };
            let y = if d.y > 0.0 { 0.200 + 0.400 * d.y } else { 0.200 * (1.0 + d.y) };
            dir * (r + toes(0.042)) + v(0.0, y.max(0.004), 0.0)
        }
    }
}
fn step01(x: f32) -> f32 {
    (x > 0.0) as u8 as f32
}

/// The skin at an angle (0 is the front, right is positive) and a height: the point and the way out.
fn skin(kind: usize, a: f32, y: f32) -> (Vec3, Vec3) {
    let at = |a: f32, dy: f32| {
        let r = (1.0 - dy * dy).max(0.0).sqrt();
        shape(kind, v(a.sin() * r, dy, -a.cos() * r))
    };
    let (mut lo, mut hi) = (-1.0f32, 1.0f32);
    for _ in 0..22 {
        let m = (lo + hi) * 0.5;
        if at(a, m).y < y { lo = m } else { hi = m }
    }
    let p = at(a, lo);
    let e = 0.02;
    let n = (at(a, (lo + e).min(0.999)) - at(a, (lo - e).max(-0.999))).cross(at(a + e, lo) - at(a - e, lo)).normalize_or(v(a.sin(), 0.0, -a.cos()));
    (p, if n.dot(v(a.sin(), 0.4, -a.cos())) < 0.0 { -n } else { n })
}

/// Joints that hold a point of the body: by its height, and more by the front ones the further
/// forward it lies.
fn held(p: Vec3) -> ([u8; 4], [u8; 4]) {
    let t = (p.y / 0.66).clamp(0.0, 1.0) * 2.0;
    let k = (t as usize).min(1);
    let t = t - k as f32;
    let f = smoothstep(-0.05, -0.27, p.z);
    let w = [(k, (1.0 - t) * (1.0 - f)), (k + 1, t * (1.0 - f)), (FRONT + k, (1.0 - t) * f), (FRONT + k + 1, t * f)];
    let mut w: Vec<(u8, f32)> = w.into_iter().filter(|w| w.1 > 0.002).map(|w| (w.0 as u8, w.1)).collect();
    w.sort_by(|a, b| b.1.total_cmp(&a.1));
    pack_weights(&w)
}

/// The colour of the body at a point: deep where there is much ink, clear where it runs thin.
/// Clean borders, as if painted on a cel.
fn tone(kind: usize, p: Vec3) -> Mat {
    let (g, c, t) = (hex(INKS[kind].0), hex(INKS[kind].1), hex(THIN[kind]));
    let line = |x: f32, at: f32| smoothstep(at - 0.010, at + 0.010, x);
    let a = p.x.atan2(-p.z);
    let foot = 1.0 - line(p.y, 0.075 + 0.020 * (a * 5.0 + 0.4).sin() + 0.010 * (a * 11.0).sin());
    let sole = 1.0 - line(p.y, 0.030 + 0.008 * (a * 7.0).sin());
    let deep = 1.0 - line(v(p.x, (p.y - 0.33) * 1.10, 0.0).length(), 0.300);
    let col = g.lerp(c, 0.55 * deep).lerp(g.lerp(t, 0.55), foot).lerp(t, 0.75 * sole);
    Mat { emissive: 0.04 + 0.10 * foot, ..Mat::new(col, layer::NONE, WET) }
}

/// Something painted onto the skin round a place: an outline in metres, across and up.
struct Decal {
    kind: usize,
    a: f32,
    y: f32,
    /// How far the skin is from the upright axis there.
    r: f32,
}

impl Decal {
    fn new(kind: usize, a: f32, y: f32) -> Decal {
        let p = skin(kind, a, y).0;
        Decal { kind, a, y, r: Vec2::new(p.x, p.z).length().max(0.05) }
    }
    fn at(&self, q: Vec2, off: f32) -> Vec3 {
        let (p, n) = skin(self.kind, self.a + q.x / self.r, self.y + q.y);
        p + n * off
    }
    /// Fills an outline that can be seen from its middle.
    fn fill(&self, b: &mut Builder, mid: Vec2, line: &[Vec2], off: f32, mat: Mat) {
        b.with(mat);
        let rows: Vec<Vec<Vec3>> = [0.02f32, 0.34, 0.68, 1.0].iter().map(|k| (0..=line.len()).map(|i| self.at(mid + (line[i % line.len()] - mid) * *k, off)).collect()).collect();
        let out = v(self.a.sin(), 0.2, -self.a.cos());
        grid(b, &rows, &|_| out);
    }
}

/// An oval outline, cut off straight above `top` (1 is not at all).
fn oval(c: Vec2, r: Vec2, tilt: f32, top: f32, n: usize) -> Vec<Vec2> {
    let (s, k) = tilt.sin_cos();
    (0..n)
        .map(|i| {
            let (y, x) = (i as f32 / n as f32 * TAU).sin_cos();
            let q = Vec2::new(x * r.x, y.min(top) * r.y);
            c + Vec2::new(q.x * k - q.y * s, q.x * s + q.y * k)
        })
        .collect()
}

/// A flat splash lying on the ground: `rays` tongues of different length and some drops that
/// flew further.
fn puddle(b: &mut Builder, kind: usize, r: f32, reach: f32, rays: usize, seed: u32, drops: bool) {
    let h = |i: usize, k: i32| hash01(i as i32 % rays as i32, k, seed);
    let n = 112;
    let edge: Vec<Vec3> = (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * TAU;
            // Thin tongues, each at its own angle, with a round end; between them a wobbly rim.
            let far = (0..rays)
                .map(|k| {
                    let b = (k as f32 + 0.5 + 0.75 * (h(k, 2) - 0.5)) / rays as f32 * TAU;
                    let w = lerp(0.55, 1.05, h(k, 3)) * PI / rays as f32;
                    let t = wrap_angle(a - b).abs() / w;
                    if t < 1.0 { lerp(0.14, 1.0, h(k, 1) * h(k, 1)) * (1.0 - t * t).powf(1.4) } else { 0.0 }
                })
                .fold(0.0f32, f32::max);
            v(a.cos(), 0.0, a.sin()) * (r * (1.0 + 0.035 * (a * 5.0 + 1.0).sin() + 0.02 * (a * 9.0).sin()) + (reach - r) * far)
        })
        .collect();
    let (g, t) = (hex(INKS[kind].0), hex(THIN[kind]));
    let wet = |k: f32| Mat { emissive: 0.05 + 0.10 * k, ..Mat::new(g.lerp(t, k), layer::NONE, WET) };
    // A lens of ink: thin and light at the rim.
    for (k0, k1, y0, y1, m) in [(0.0f32, 0.80f32, 0.030f32, 0.026f32, wet(0.0)), (0.80, 0.94, 0.026, 0.017, wet(0.30)), (0.94, 1.0, 0.017, 0.0, wet(0.75))] {
        b.with(m);
        let row = |k: f32, y: f32| -> Vec<Vec3> { (0..=n).map(|i| edge[i % n] * k.max(0.01) + Vec3::Y * y).collect() };
        grid(b, &[row(k0, y0), row(k1, y1)], &|_| Vec3::Y);
    }
    // And a window reflected in it.
    b.with(Mat { emissive: 0.30, ..cloth(PAPER) });
    let shine: Vec<Vec3> = (0..=12).map(|i| { let a = lerp(3.3, 4.3, i as f32 / 12.0); v(a.cos(), 0.0, a.sin()) * r * 0.70 + Vec3::Y * 0.030 }).collect();
    b.tube(&shine, &(0..=12).map(|i| r * 0.075 * (i as f32 / 12.0 * PI).sin().max(0.02).sqrt()).collect::<Vec<_>>(), 6, 0.10, Vec3::Y, false);
    if drops {
        for i in 0..rays {
            if h(i, 5) > 0.35 {
                let a = (i as f32 + 0.5 + (h(i, 6) - 0.5) * 0.6) / rays as f32 * TAU;
                let s = lerp(0.022, 0.060, h(i, 7) * h(i, 8));
                b.with(wet(0.12));
                b.at(v(a.cos(), 0.0, a.sin()) * reach * lerp(1.04, 1.36, h(i, 9)), Quat::from_rotation_y(-a));
                b.blob(1, |d| v(d.x * s * 1.5, (d.y * s * 0.32).max(0.0) + 0.002, d.z * s));
                b.pop();
            }
        }
    }
}

/// The mesh of one of them.
pub fn blot(kind: usize) -> SkinMesh {
    let paper = Mat { emissive: 1.10, ..cloth(PAPER) };
    let dark = cloth(DARK);
    let mut b = Builder::new();
    b.blob(4, |d| shape(kind, d));
    let mut m = b.finish().rigid(0);
    for x in &mut m.verts {
        let p = Vec3::from(x.v.pos);
        let mat = tone(kind, p);
        (x.v.color, x.v.mat) = (mat.pack_color(1.0), mat.pack_mat());
        (x.joints, x.weights) = held(p);
    }
    // Everything painted on it gets no line of its own.
    let mut paint = |b: Builder, joint: Option<usize>| {
        let mut t = b.finish().rigid(joint.unwrap_or(0) as u8);
        if joint.is_none() {
            t.verts.iter_mut().for_each(|x| (x.joints, x.weights) = held(x.v.pos.into()));
        }
        let from = m.verts.len();
        m.append(t);
        for x in &mut m.verts[from..] {
            x.hull[3] = 0;
        }
    };

    // ---- Light on its skin: one shape as if cut out of paper, a dot, and a line where the ground
    // is mirrored.
    let mut b = Builder::new();
    let lamp = Mat { emissive: 0.34, ..cloth(PAPER) };
    let (hy, hs) = [(0.500f32, 0.92f32), (0.470, 0.86), (0.420, 0.66)][kind];
    let bean: Vec<Vec2> = (0..28).map(|i| { let a = i as f32 / 28.0 * TAU; let (s, c) = a.sin_cos(); Vec2::new(c * 0.032 - 0.034 * s * s, s * 0.080) * hs }).collect();
    for (ha, k) in [(-0.98f32, 1.0f32), (2.35, 0.8)] {
        let d = Decal::new(kind, ha, hy);
        d.fill(&mut b, Vec2::ZERO, &bean.iter().map(|q| *q * k).collect::<Vec<_>>(), 0.0022, lamp);
        let dot = Vec2::new(-0.052, -0.128) * hs * k;
        d.fill(&mut b, dot, &oval(dot, Vec2::new(0.015, 0.020) * hs * k, 0.0, 1.0, 14), 0.0022, lamp);
    }
    for a in [1.05f32, -2.2] {
        let low = Decal::new(kind, a, 0.150);
        let bow: Vec<Vec2> = (0..=16).map(|i| { let t = i as f32 / 8.0 - 1.0; Vec2::new(t * 0.150, 0.012 - 0.012 * t * t) }).chain((1..16).rev().map(|i| { let t = i as f32 / 8.0 - 1.0; Vec2::new(t * 0.150, -0.008 * (1.0 - t * t)) })).collect();
        low.fill(&mut b, Vec2::ZERO, &bow, 0.0020, Mat { emissive: 0.12, ..cloth(THIN[kind]) });
    }
    if kind == 1 {
        // What was on the stamp: a ring and three bars, the wrong way round of course.
        b.with(Mat { emissive: 0.20, ..cloth(0xffd8c2) });
        let top = |x: f32, z: f32| v(x, 0.5275 + 0.020 * smoothstep(0.10, 0.24, (x * x + z * z).sqrt()), z);
        let ring: Vec<Vec3> = (0..=36).map(|i| { let a = i as f32 / 36.0 * TAU; top(a.cos() * 0.150, a.sin() * 0.150) }).collect();
        b.tube(&ring, &[0.0105; 37], 6, 0.30, Vec3::Y, false);
        for (i, w) in [0.072f32, 0.104, 0.060].into_iter().enumerate() {
            let z = (i as f32 - 1.0) * 0.050;
            b.tube(&[top(-w, z), top(w * 0.7, z)], &[0.0110; 2], 6, 0.30, Vec3::Y, true);
        }
    }
    paint(b, None);

    // ---- Eyes: cut out, paper behind them. Lids of ink that can slide over them.
    let (ey, ex, es) = FACE[kind];
    let eye = Vec2::new(0.047, 0.074) * es;
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let a = s * ex / Decal::new(kind, 0.0, ey).r;
        let d = Decal::new(kind, a, ey);
        let mut b = Builder::new();
        if kind > 0 {
            d.fill(&mut b, Vec2::ZERO, &oval(Vec2::ZERO, eye * 1.16, -s * 0.10, 1.0, 26), 0.0016, cloth(INKS[kind].1));
        }
        d.fill(&mut b, Vec2::ZERO, &oval(Vec2::ZERO, eye, -s * 0.10, 1.0, 26), 0.0030, paper);
        paint(b, Some(EYE[i]));
        let mut b = Builder::new();
        d.fill(&mut b, Vec2::new(-s * 0.010, -0.006) * es, &oval(Vec2::new(-s * 0.010, -0.006) * es, Vec2::new(0.0205, 0.0300) * es, 0.0, 1.0, 18), 0.0046, dark);
        paint(b, Some(PUPIL[i]));
        let mut b = Builder::new();
        // Half way down over the eye, where it mostly is. Above it nobody can tell it from the rest.
        let (w, y1) = (eye.x * 1.42, eye.y * 1.62);
        let edge: Vec<Vec2> = (0..=10).map(|i| Vec2::new(lerp(-w, w, i as f32 / 10.0), 0.0)).chain((0..=10).rev().map(|i| { let t = i as f32 / 5.0 - 1.0; Vec2::new(t * w, y1 * (1.0 - t * t * t * t).max(0.0).sqrt()) })).collect();
        d.fill(&mut b, Vec2::new(0.0, eye.y * 0.7), &edge, 0.0068, cloth(DARK));
        for x in &mut b.mesh.verts {
            let mat = tone(kind, x.pos.into());
            (x.color, x.mat) = (mat.pack_color(1.0), mat.pack_mat());
        }
        paint(b, Some(LID + i));
    }
    // ---- A mouth that goes down at the corners, and the same wide open.
    let my = ey - 0.140 * es;
    let d = Decal::new(kind, 0.0, my);
    let mut b = Builder::new();
    d.fill(&mut b, Vec2::ZERO, &oval(Vec2::ZERO, Vec2::new(0.056, 0.058) * es, 0.0, 1.0, 24).into_iter().map(|q| Vec2::new(q.x, q.y - 2.6 * q.x * q.x)).collect::<Vec<_>>(), 0.0030, paper);
    paint(b, Some(MOUTH));
    let mut b = Builder::new();
    let bow = |t: f32, k: f32| Vec2::new(t * 0.050, 0.020 - 0.030 * t * t + k * 0.0068 * (1.0 - t * t).max(0.0).sqrt()) * es;
    let line: Vec<Vec2> = (0..=12).map(|i| bow(i as f32 / 6.0 - 1.0, 1.0)).chain((0..=12).rev().map(|i| bow(i as f32 / 6.0 - 1.0, -1.0))).collect();
    b.with(paper);
    // Too thin to be filled from its middle.
    for i in 0..12 {
        let q = [line[i], line[i + 1], line[24 - i], line[25 - i]].map(|q| d.at(q, 0.0030));
        let q = if (q[1] - q[0]).cross(q[2] - q[0]).z > 0.0 { [q[3], q[2], q[1], q[0]] } else { q };
        b.quad(q[0], q[1], q[2], q[3]);
    }
    paint(b, Some(FROWN));

    // ---- What stands up where it comes down
    let (g, t) = (hex(INKS[kind].0), hex(THIN[kind]));
    let mut b = Builder::new();
    const TIPS: usize = 11;
    let n = TIPS * 6;
    let tall = |a: f32| {
        let x = a / TAU * TIPS as f32;
        let k = x.floor() as i32 % TIPS as i32;
        let e = 1.0 - (x.fract() * 2.0 - 1.0).abs();
        0.150 + lerp(0.20, 0.40, hash01(k, 3, 61)) * e.powf(1.7)
    };
    let wall = |a: f32, u: f32, off: f32| {
        let r = 0.400 + 0.200 * u.powf(1.7) + off;
        v(a.cos() * r, tall(a) * u, a.sin() * r)
    };
    for (off, out) in [(0.010f32, 1.0f32), (-0.010, -1.0)] {
        for (u0, u1, k) in [(0.0f32, 0.62f32, 0.05f32), (0.62, 1.0, 0.55)] {
            b.with(Mat { emissive: 0.05 + 0.20 * k, ..Mat::new(g.lerp(t, k), layer::NONE, WET) });
            let rows: Vec<Vec<Vec3>> = (0..=2).map(|j| { let u = lerp(u0, u1, j as f32 / 2.0); (0..=n).map(|i| wall(i as f32 / n as f32 * TAU, u, off * (1.0 - 0.9 * u))).collect() }).collect();
            grid(&mut b, &rows, &|p| v(p.x, 0.0, p.z) * out);
        }
    }
    for k in 0..TIPS {
        let a = (k as f32 + 0.5) / TIPS as f32 * TAU;
        let far = hash01(k as i32, 4, 61);
        b.with(Mat { emissive: 0.12, ..Mat::new(g.lerp(t, 0.25), layer::NONE, WET) });
        b.at(wall(a, 1.0, 0.0) + v(a.cos(), 0.8, a.sin()) * far * 0.10, Quat::IDENTITY);
        b.blob(1, |d| d * lerp(0.026, 0.044, hash01(k as i32, 5, 61)));
        b.pop();
    }
    m.append(b.finish().rigid(CROWN as u8));
    if kind == 2 {
        // The golden one would not be parted from its crown.
        let mut b = Builder::new();
        for k in 0..5 {
            let a = k as f32 / 5.0 * TAU + 0.3;
            let o = v(a.cos(), 0.0, a.sin());
            let p = o * 0.135 + Vec3::Y * 0.545;
            b.with(tone(2, v(0.0, 0.52, -0.2)));
            b.tube(&[p, p + o * 0.030 + Vec3::Y * 0.070, p + o * 0.052 + Vec3::Y * 0.150, p + o * 0.058 + Vec3::Y * 0.200], &[0.054, 0.036, 0.018, 0.006], 10, 1.0, Vec3::X, true);
            b.with(Mat { emissive: 0.30, ..cloth(THIN[2]) });
            b.at(p + o * 0.060 + Vec3::Y * 0.222, Quat::IDENTITY);
            b.blob(1, |d| d * 0.026);
            b.pop();
        }
        m.append(b.finish().rigid(2));
    }

    // ---- The ring, and what is left in the end
    let mut b = Builder::new();
    puddle(&mut b, kind, 0.60, 0.72, 13, 21, false);
    m.append(b.finish().rigid(RING as u8));
    let mut b = Builder::new();
    puddle(&mut b, kind, 0.44, 1.05, 15, 33 + kind as u32, true);
    // Its eyes stay open a little longer than the rest of it.
    b.with(cloth(PAPER));
    for x in [-1.0f32, 1.0] {
        for s in [-1.0f32, 1.0] {
            let (c, d) = (v(x * 0.120, 0.0335, -0.05), v(0.036, 0.0, 0.036 * s));
            b.tube(&[c - d, c + d], &[0.0105; 2], 5, 0.25, Vec3::Y, true);
        }
    }
    b.tube(&[v(-0.050, 0.0335, -0.175), v(-0.015, 0.0335, -0.190), v(0.020, 0.0335, -0.172), v(0.055, 0.0335, -0.186)].map(|p| p * v(1.0, 1.0, -0.35) + v(0.0, 0.0, 0.015)), &[0.0085; 4], 5, 0.25, Vec3::Y, true);
    m.append(b.finish().rigid(SPLASH as u8));

    // ---- Drips. Seven run up its sides, which is the wrong way, and one leaves the tip.
    for i in 0..DRIPS {
        let s = lerp(1.0, 1.6, hash01(i as i32, 2, 19)) * [1.0, 0.95, 0.72][kind];
        let mut b = Builder::new();
        b.with(Mat { emissive: 0.06, ..Mat::new(g.lerp(t, 0.10), layer::NONE, WET) });
        // Round in front and drawn out behind; it stands half out of the skin.
        b.push(Mat4::from_scale(v(1.0, 1.0, 0.72) * s));
        b.spun(&[(0.0, -0.085), (0.010, -0.066), (0.022, -0.030), (0.034, 0.004), (0.026, 0.026), (0.0, 0.036)], 9);
        b.pop();
        b.with(lamp);
        b.at(v(-0.010, 0.008, 0.0225) * s, Quat::IDENTITY);
        b.blob(1, |d| v(d.x * 0.0070, d.y * 0.0110, d.z * 0.003) * s);
        b.pop();
        m.append(b.finish().rigid((DRIP + i) as u8));
    }

    // ---- The face it makes at the light: everything that was round is flat now, and wide
    let from = m.verts.len();
    let mut b = Builder::new();
    let glass = -EDGE - 0.006;
    let flat = |b: &mut Builder, line: &[Vec2], c: Vec2, off: f32, mat: Mat| {
        b.with(mat);
        let rows: Vec<Vec<Vec3>> = [0.02f32, 1.0].iter().map(|k| (0..=line.len()).map(|i| (c + (line[i % line.len()] - c) * *k).extend(glass - off)).collect()).collect();
        grid(b, &rows, &|_| Vec3::NEG_Z);
    };
    let blob = |c: Vec2, r: Vec2, wob: f32, seed: f32| -> Vec<Vec2> { let n = if r.x > 0.2 { 48 } else if r.x > 0.07 { 26 } else { 14 }; (0..n).map(|i| { let a = i as f32 / n as f32 * TAU; let w = 1.0 + wob * ((a * 3.0 + seed).sin() + 0.7 * (a * 5.0 + seed * 2.0).sin()); c + Vec2::new(a.cos() * r.x, a.sin() * r.y) * w }).collect() };
    let mid = Vec2::new(0.0, 0.345);
    let z = [1.0f32, 1.04, 0.80][kind];
    flat(&mut b, &blob(mid, Vec2::new(0.400, 0.300) * z, 0.035, 0.7), mid, 0.0, Mat { emissive: 0.14, ..Mat::new(g.lerp(t, 0.60), layer::NONE, WET) });
    flat(&mut b, &blob(mid, Vec2::new(0.378, 0.279) * z, 0.035, 0.7), mid, 0.0015, Mat { emissive: 0.06, ..Mat::new(g.lerp(t, 0.12), layer::NONE, WET) });
    // Like water on a pane it holds on with whatever it can.
    for (x, y, r) in [(-0.445f32, 0.500f32, 0.058f32), (0.455, 0.470, 0.064), (-0.420, 0.120, 0.034), (0.330, 0.045, 0.030)] {
        let c = Vec2::new(x, y) * z;
        for k in 0..3 {
            let a = lerp(0.6, 2.5, k as f32 / 2.0);
            let q = c + Vec2::new(a.cos(), a.sin()) * r * 1.15;
            flat(&mut b, &blob(q, Vec2::splat(r * 0.46), 0.02, 1.0), q, 0.0010, Mat { emissive: 0.08, ..Mat::new(g.lerp(t, 0.22), layer::NONE, WET) });
        }
        flat(&mut b, &blob(c, Vec2::new(r, r * 0.92), 0.02, 2.0), c, 0.0012, Mat { emissive: 0.08, ..Mat::new(g.lerp(t, 0.22), layer::NONE, WET) });
    }
    let eyes = [Vec2::new(-0.128, 0.418) * z, Vec2::new(0.134, 0.402) * z];
    for (i, c) in eyes.iter().enumerate() {
        let r = Vec2::new([0.098, 0.090][i], [0.118, 0.110][i]) * z;
        if kind > 0 {
            flat(&mut b, &blob(*c, r * 1.13, 0.012, 1.0 + i as f32), *c, 0.0026, cloth(INKS[kind].1));
        }
        flat(&mut b, &blob(*c, r, 0.012, 1.0 + i as f32), *c, 0.0036, paper);
    }
    // The mouth has slipped to one side.
    let c = Vec2::new(0.040, 0.205) * z;
    let lips: Vec<Vec2> = (0..=20).map(|i| { let t = i as f32 / 10.0 - 1.0; Vec2::new(t * 0.125, 0.020 * (t * 5.0).sin() + 0.030 * (1.0 - t * t)) }).chain((0..=20).rev().map(|i| { let t = i as f32 / 10.0 - 1.0; Vec2::new(t * 0.125, 0.020 * (t * 5.0).sin() - 0.024 * (1.0 - t * t)) })).map(|q| c + q * z).collect();
    flat(&mut b, &lips, c, 0.0036, paper);
    flat(&mut b, &oval(Vec2::new(-0.270, 0.560) * z, Vec2::new(0.052, 0.017) * z, 0.5, 1.0, 18), Vec2::new(-0.270, 0.560) * z, 0.0036, lamp);
    m.append(b.finish().rigid(PANE as u8));
    let mut b = Builder::new();
    for (i, c) in eyes.iter().enumerate() {
        let c = *c + Vec2::new([0.012, -0.012][i], 0.0) * z;
        flat(&mut b, &blob(c, Vec2::new(0.034, 0.041) * z, 0.0, 0.0), c, 0.0056, dark);
    }
    m.append(b.finish().rigid(STARE as u8));
    let to = m.verts.len();
    m.ink();
    m.pen(from, 0.0);
    // Paint on the skin has no line either, and that is told by its own thickness: see above.
    debug_assert!(to == m.verts.len());
    unlined(&mut m);
    m
}

/// Takes the pen away from everything that shines by itself or is painted on.
fn unlined(m: &mut SkinMesh) {
    for x in &mut m.verts {
        let j = x.joints[0] as usize;
        if EYE.contains(&j) || PUPIL.contains(&j) || matches!(j, MOUTH | LID | 10 | PANE | STARE | FROWN) || x.v.mat[3] > 20 {
            x.hull[3] = 0;
        }
    }
}

// ---------------------------------------------------------------- Movement

/// The ways of the drips up the skin of each kind: points, and the way out at each.
fn ways() -> &'static [Vec<Vec<(Vec3, Vec3)>>; 3] {
    static ALL: OnceLock<[Vec<Vec<(Vec3, Vec3)>>; 3]> = OnceLock::new();
    ALL.get_or_init(|| {
        [0, 1, 2].map(|kind| {
            let top = [0.62f32, 0.52, 0.50][kind];
            (0..DRIPS - 1)
                .map(|i| {
                    // None across the face.
                    let a = lerp(0.62, TAU - 0.62, (i as f32 + 0.5 * hash01(i as i32, 1, 23)) / (DRIPS - 1) as f32);
                    (0..=10).map(|j| skin(kind, a + 0.05 * (j as f32 * 0.9).sin(), lerp(0.035, top, j as f32 / 10.0))).collect()
                })
                .collect()
        })
    })
}

/// How far up its skin the eyes of each kind can go, and in how many steps that is written down.
const CLIMB: [f32; 3] = [0.170, 0.150, 0.120];
const STEPS: usize = 6;

/// The way of the left eye, the right eye and the mouth of each kind, from where they were painted
/// upwards: points of the skin, and the way out at each.
fn faces() -> &'static [[[(Vec3, Vec3); STEPS + 1]; 3]; 3] {
    static ALL: OnceLock<[[[(Vec3, Vec3); STEPS + 1]; 3]; 3]> = OnceLock::new();
    ALL.get_or_init(|| {
        [0, 1, 2].map(|kind| {
            let (ey, ex, es) = FACE[kind];
            let r = Decal::new(kind, 0.0, ey).r;
            [(-ex / r, ey, 1.0), (ex / r, ey, 1.0), (0.0, ey - 0.140 * es, 0.86)].map(|(a, y, k)| std::array::from_fn(|i| skin(kind, a, y + CLIMB[kind] * k * i as f32 / STEPS as f32)))
        })
    })
}

/// Right, up and out, for something that lies on a skin whose way out is `n`.
fn frame(n: Vec3) -> Mat3 {
    let up = (Vec3::Y - n * n.y).normalize_or(Vec3::Z);
    Mat3::from_cols(up.cross(n), up, n)
}

/// All joints of a Blot of this kind.
pub fn joints(kind: usize, j: &Jelly, ink: &Ink, time: f32, world: &Mat4, out: &mut Vec<Joint>) {
    const GONE: f32 = 1e-3;
    let time = time + ink.seed * 37.0;
    let edge = ink.edge.max(0.0);
    let about = |p: Vec3, s: Vec3| Mat4::from_translation(p) * Mat4::from_scale(s.max(Vec3::splat(GONE))) * Mat4::from_translation(-p);

    // It bursts: a breath in, and then it is somewhere else.
    let b = ink.burst;
    let (swell, left) = (1.0 + 0.22 * smoothstep(0.0, 0.07, b), 1.0 - smoothstep(0.07, 0.17, b));
    let body = Mat4::from_scale(v(swell * lerp(1.5, 1.0, left), (swell * left).max(GONE), swell * lerp(1.5, 1.0, left)) * if b >= 0.17 { GONE } else { 1.0 });
    // Against the light it trembles all over.
    let shake = v((time * 61.0).sin(), 0.5 * (time * 47.0).sin(), 0.0) * 0.0065 * edge.min(1.0);
    let body = *world * Mat4::from_translation(shake) * body;

    let wide = 1.0 / j.squash.max(0.2).sqrt();
    let level = |h: f32, w: f32| {
        let k = h / 0.66;
        let wide = 1.0 + (wide - 1.0) * w * lerp(1.15, 0.8, k);
        Mat4::from_translation(j.lean * k * k + Vec3::Y * h * j.squash) * Mat4::from_scale(v(wide, j.squash, wide)) * Mat4::from_translation(Vec3::NEG_Y * h)
    };
    let back = [level(0.0, 1.06), level(0.32, 1.0), level(0.66, 0.96)];
    // What would stick out into the light lies flat along its edge.
    let pane = Mat4::from_translation(Vec3::NEG_Z * EDGE) * Mat4::from_scale(v(1.0 + 0.10 * edge.min(1.2), 1.0, 0.05)) * Mat4::from_translation(Vec3::Z * EDGE);
    let front = back.map(|m| {
        let (a, b) = (m.to_cols_array(), (pane * m).to_cols_array());
        Mat4::from_cols_array(&std::array::from_fn(|i| lerp(a[i], b[i], edge.min(1.0))))
    });
    let on = |p: Vec3| {
        let t = (p.y / 0.66).clamp(0.0, 1.0) * 2.0;
        let k = (t as usize).min(1);
        (k, t - k as f32)
    };
    // Something that sits on the skin near `p` goes where the skin goes.
    let ride = |p: Vec3| {
        let (k, t) = on(p);
        let q = back[k].transform_point3(p).lerp(back[k + 1].transform_point3(p), t);
        Mat4::from_translation(q) * Mat4::from_scale(v(lerp(1.0, wide, 0.7), 1.0, lerp(1.0, wide, 0.7))) * Mat4::from_translation(-p)
    };
    let mut all = [Mat4::IDENTITY; JOINTS];
    all[..3].copy_from_slice(&back);
    all[FRONT..FRONT + 3].copy_from_slice(&front);

    // ---- The face. When it lies down flat its eyes go up, or they would look at the grass.
    let flesh = |p: Vec3| {
        let (k, t) = on(p);
        back[k].transform_point3(p).lerp(back[k + 1].transform_point3(p), t)
    };
    let es = FACE[kind].2;
    let flat = smoothstep(0.90, 0.48, j.squash);
    let seen = (1.0 - smoothstep(0.30, 0.55, edge)).max(GONE);
    // From where it was painted to where it is now, and what `inner` does to it in its own plane.
    let sit = |i: usize, inner: Mat4| {
        let way = &faces()[kind][i];
        let x = flat * STEPS as f32;
        let k = (x as usize).min(STEPS - 1);
        let (p, n) = (way[k].0.lerp(way[k + 1].0, x - k as f32), way[k].1.lerp(way[k + 1].1, x - k as f32).normalize());
        let f = frame(n);
        let q = flesh(p);
        let e = 0.03;
        let m = (flesh(p + f.x_axis * e) - flesh(p - f.x_axis * e)).cross(flesh(p + f.y_axis * e) - flesh(p - f.y_axis * e)).normalize_or(n);
        // Hidden behind the pane it is small, and further back.
        let q = q + m * 0.012 * flat + Vec3::Z * (1.0 - seen) * 0.30;
        let (from, old) = way[0];
        Mat4::from_translation(q) * Mat4::from_mat3(frame(n.lerp(m, 0.75).normalize())) * inner * Mat4::from_scale(Vec3::splat(seen)) * Mat4::from_mat3(frame(old).transpose()) * Mat4::from_translation(-from)
    };
    let open = (1.0 - j.blink).max(0.14);
    let wake = 1.0 + 0.24 * ink.mood.max(0.0);
    let cross = (-ink.mood).max(0.0);
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        all[EYE[i]] = sit(i, Mat4::from_scale(v(1.0 + 0.12 * (1.0 - open), open * wake, 1.0)));
        // Pupils go round with the skin, and shrink with fright.
        let small = lerp(1.0, 0.72, ink.mood.max(0.0));
        all[PUPIL[i]] = sit(i, Mat4::from_translation(v(0.020 * ink.gaze.x, 0.018 * ink.gaze.y, 0.0) * es) * Mat4::from_scale(v(small, small * open * if j.blink > 0.8 { GONE } else { 1.0 }, 1.0)));
        // Half shut and level is a sulk. Low on the inside is something else.
        let up = (lerp(0.012, 0.085, ink.mood.max(0.0)) - 0.006 * cross) * open + 0.018 * (1.0 - open);
        let turn = s * 0.46 * cross - s * 0.14 * (1.0 - ink.mood.abs());
        all[LID + i] = sit(i, Mat4::from_translation(Vec3::Y * up * es) * Mat4::from_rotation_z(turn * open));
    }
    let gape = smoothstep(0.10, 0.45, j.mouth) > 0.5;
    all[MOUTH] = sit(2, Mat4::from_scale(Vec3::splat(if gape { 0.55 + 0.45 * j.mouth.min(1.2) } else { GONE })));
    all[FROWN] = sit(2, Mat4::from_scale(Vec3::splat(if gape { GONE } else { 1.0 })));

    // ---- On the ground
    let c = ink.crown;
    let c = if c > 0.0 && c < 1.0 { (c.powf(0.62) * PI).sin() } else { 0.0 };
    let far = lerp(0.86, 1.42, ink.crown.clamp(0.0, 1.0));
    all[CROWN] = Mat4::from_scale(v(far * c.min(0.02) * 50.0, c * 1.25, far * c.min(0.02) * 50.0).max(Vec3::splat(GONE)));
    let ring = ink.ring;
    let lip = 1.0 + 0.020 * (time * 9.0).sin() * ring;
    all[RING] = Mat4::from_scale(v(ring * 1.62 * lip, smoothstep(0.0, 0.25, ring), ring * 1.62 / lip).max(Vec3::splat(GONE)));
    let out_ = smoothstep(0.09, 0.24, b) + 0.10 * smoothstep(0.16, 0.24, b) * smoothstep(0.36, 0.24, b);
    all[SPLASH] = Mat4::from_scale(v(out_ * 1.12, out_.min(1.0) * lerp(1.0, 0.35, smoothstep(0.35, 0.9, b)), out_ * 1.12).max(Vec3::splat(GONE)));

    // ---- Drips
    for i in 0..DRIPS {
        let h = |k: i32| hash01(i as i32, k, 41);
        let t = (time * lerp(0.16, 0.30, h(1)) + h(2)).fract();
        all[DRIP + i] = if i + 1 < DRIPS {
            let way = &ways()[kind][i];
            let x = smoothstep(0.0, 1.0, t) * 10.0;
            let k = (x as usize).min(9);
            let (p, n) = (way[k].0.lerp(way[k + 1].0, x - k as f32), way[k].1.lerp(way[k + 1].1, x - k as f32).normalize_or(Vec3::Z));
            let up = (way[k + 1].0 - way[k].0).normalize_or(Vec3::Y);
            let q = Mat3::from_cols(up.cross(n).normalize_or(Vec3::X), up, n);
            let size = smoothstep(0.0, 0.16, t) * smoothstep(1.0, 0.80, t) * (1.0 - edge.min(1.0) * 0.4);
            // They run faster than they are long.
            let long = 1.0 + 0.7 * (t * PI).sin();
            ride(p) * Mat4::from_translation(p) * Mat4::from_mat3(q) * Mat4::from_scale(v(1.0, long, 1.0) * size.max(GONE))
        } else {
            // The tip lets a drop go. It falls up, thinks better of it, and comes back.
            let tip = back[2].transform_point3([v(0.150, 0.770, 0.040), v(0.0, 0.53, 0.0), v(0.0, 0.600, 0.0)][kind]);
            let fly = smoothstep(0.45, 0.72, t) * smoothstep(1.0, 0.80, t);
            let size = if kind == 0 { smoothstep(0.10, 0.45, t) * smoothstep(1.0, 0.95, t) * 0.95 } else { 0.0 };
            Mat4::from_translation(tip + v(0.02, 0.155, 0.0) * fly) * Mat4::from_scale(Vec3::splat(size.max(GONE)))
        };
    }

    // ---- At the window
    let k = smoothstep(0.38, 0.72, edge);
    let c = v(0.0, 0.345, -EDGE);
    let squeeze = 1.0 + 0.10 * (edge - 1.0).max(0.0) + 0.018 * (time * 3.3).sin();
    let pane = Mat4::from_translation(v(j.lean.x * 0.25, (j.squash - 1.0) * 0.30, 0.0)) * about(c, v(k * squeeze, k * (2.0 - squeeze), 1.0));
    all[PANE] = pane;
    all[STARE] = pane * Mat4::from_translation(v(0.030 * ink.gaze.x, 0.032 * ink.gaze.y, 0.0) * k);

    let ground = [CROWN, RING, SPLASH];
    out.extend(all.iter().enumerate().map(|(i, m)| joint(&(if ground.contains(&i) { *world } else { body } * *m))));
}

/// What a Blot does at one moment: the height it wants to be (1 is at rest), eyelids, mouth, where
/// its top leans, how high it is in the air as a part of the jump, and the rest.
#[derive(Clone, Copy, Debug)]
pub struct Act {
    pub rest: f32,
    pub blink: f32,
    pub mouth: f32,
    pub lean: Vec3,
    pub lift: f32,
    pub ink: Ink,
}

impl Default for Act {
    fn default() -> Self {
        Act { rest: 1.0, blink: 0.0, mouth: 0.0, lean: Vec3::ZERO, lift: 0.0, ink: Ink::default() }
    }
}

/// The jump, in seconds: when it leaves the ground, from when to when it hurts, until when it sits
/// there and does not know where it is, and the end.
pub const JUMP: (f32, (f32, f32), f32, f32) = (0.66, (1.10, 1.18), 1.75, 1.95);
/// How far the splash reaches from its middle, for one of size one.
pub const REACH: f32 = 0.95;

/// The jump, `t` seconds in.
pub fn jump(t: f32) -> Act {
    let (off, (down, _), open, len) = JUMP;
    let k = saturate((t - off) / (down - off));
    let after = t - down;
    let flat = smoothstep(0.10, 0.42, t);
    let rest = if t < off {
        lerp(1.12, 0.40, flat) - 0.05 * smoothstep(0.50, 0.62, t)
    } else if t < down {
        lerp(1.46, 1.06, smoothstep(0.0, 0.7, k)) + 0.16 * smoothstep(0.75, 1.0, k)
    } else {
        lerp(0.40, 1.0, smoothstep(0.02, 0.22, after))
    };
    Act {
        rest,
        blink: if after > 0.10 && t < open { 0.90 } else { 0.0 },
        mouth: if t < off { 0.0 } else if t < down { 1.0 } else { 0.35 * smoothstep(0.8, 0.2, after) },
        lean: if t < off { v((t * 74.0).sin() * 0.030 * flat, 0.0, 0.05 * flat) } else { v(0.0, 0.0, -0.10 * (1.0 - k)) + v((after * 9.0).sin(), 0.0, (after * 7.0).cos() - 1.0) * 0.10 * smoothstep(0.0, 0.1, after) * smoothstep(0.65, 0.3, after) },
        lift: 4.0 * k * (1.0 - k),
        ink: Ink {
            // Out, and in again: it takes a run-up with everything it has.
            ring: smoothstep(0.10, 0.50, t) * smoothstep(off, off - 0.10, t) + 0.55 * smoothstep(0.0, 0.05, after) * smoothstep(0.34, 0.08, after),
            crown: saturate(after / 0.42),
            mood: if t < 0.10 { 1.0 } else if t < down { -1.0 } else { lerp(0.6, 0.0, saturate(after / 0.7)) } * smoothstep(len, open, t).max(0.0),
            ..Default::default()
        },
    }
}

/// Seconds from one hop to the next when it runs after somebody.
pub fn beat(seed: f32) -> f32 {
    lerp(0.42, 0.56, hash01((seed * 1000.0) as i32, 7, 13))
}

/// After somebody, in short hops: down, off, stretched out, down. `lift` is a part of the height of a
/// hop, and it only gets on while that is above nothing.
pub fn chase(time: f32, seed: f32) -> Act {
    let t = (time / beat(seed) + seed * 7.0).fract();
    let k = saturate((t - 0.24) / 0.68);
    let ground = if t < 0.24 { (t / 0.24 * PI).sin() } else { 0.0 };
    Act {
        rest: if t < 0.24 { 1.0 - 0.46 * ground } else { lerp(1.34, 0.98, k) },
        mouth: if t < 0.24 { 0.0 } else { 0.9 },
        lean: v(0.05 * (time * 5.0 + seed * 9.0).sin(), 0.0, -0.16),
        lift: 4.0 * k * (1.0 - k),
        ink: Ink { ring: 0.45 * smoothstep(0.0, 0.06, t) * smoothstep(0.24, 0.10, t), crown: if t < 0.36 { saturate(t / 0.36) } else { 0.0 }, mood: -0.8, seed, ..Default::default() },
        ..Default::default()
    }
}

/// Nothing to do, and sorry about it.
pub fn sulk(time: f32, seed: f32) -> Act {
    let t = time + seed * 40.0;
    let sigh = (t * 0.31).fract();
    let b = (t * 0.27 + seed).fract();
    let look = ((t * 0.17 + seed * 3.0).floor() as i32, seed.to_bits() as i32);
    Act {
        rest: 0.98 + 0.020 * (t * 1.9).sin() + 0.10 * smoothstep(0.70, 0.80, sigh) * smoothstep(0.90, 0.82, sigh) - 0.10 * smoothstep(0.84, 0.92, sigh) * smoothstep(1.0, 0.95, sigh),
        blink: smoothstep(0.0, 0.014, b) * smoothstep(0.050, 0.030, b),
        mouth: 0.25 * smoothstep(0.82, 0.86, sigh) * smoothstep(0.98, 0.90, sigh),
        ink: Ink { gaze: Vec2::new(hash01(look.0, look.1, 3) * 2.0 - 1.0, -0.5 * hash01(look.0, look.1, 4)), seed, ..Default::default() },
        ..Default::default()
    }
}

/// Beaten, `t` seconds ago. After a second and a half only a stain is left; let it fade from there.
pub fn beaten(t: f32) -> Act {
    Act { rest: 1.0, blink: 1.0, mouth: 0.6, ink: Ink { burst: if t < 0.5 { t * 0.8 } else { 0.4 + (t - 0.5) * 0.6 }.min(1.0), crown: saturate((t - 0.10) / 0.45), mood: 1.0, ..Default::default() }, ..Default::default() }
}

/// Stopped by the edge of the light `t` seconds ago: it arrives at a run, spreads, slides, and stays
/// there shivering with its eyes on whoever stands on the other side (`gaze` as in [`Ink`]).
pub fn pressed(t: f32, seed: f32, gaze: Vec2) -> Act {
    let h = |k: i32| hash01((seed * 1000.0) as i32, k, 13);
    if t < 0.0 {
        return Act { rest: 1.20, mouth: 0.7, lift: 0.15, ink: Ink { mood: -1.0, seed, ..Default::default() }, ..Default::default() };
    }
    // The first moment is the best.
    let hit = (-t * 9.0).exp();
    let late = t + h(1) * 9.0;
    // Now and then one of them tries again, a little higher up.
    let again = (late * lerp(0.16, 0.28, h(2))).fract();
    let push = smoothstep(0.86, 0.90, again) * smoothstep(1.0, 0.94, again);
    let slip = smoothstep(0.0, 0.86, again);
    Act {
        rest: 1.16 + 0.30 * hit * (t * 24.0).cos() + 0.14 * push - 0.12 * slip + 0.010 * (late * 31.0).sin(),
        blink: if t < 0.5 { 0.0 } else { let b = (late * 0.41).fract(); smoothstep(0.0, 0.02, b) * smoothstep(0.07, 0.04, b) },
        mouth: 0.4,
        lean: v(0.05 * (late * 1.7).sin(), 0.0, -0.10 - 0.05 * push),
        lift: 0.0,
        ink: Ink { edge: smoothstep(0.0, 0.07, t) * (1.0 + 0.35 * hit + 0.12 * push), mood: 1.0 - 0.6 * saturate(t / 2.0), gaze: gaze + Vec2::new(0.10 * (late * 2.1).sin(), 0.06 * (late * 1.3).sin()), seed, ..Default::default() },
    }
}

/// Where one of a crowd stops at the edge of the light: along it, up, and back from it; how big it
/// is; and how many seconds after the first one it gets there.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub along: f32,
    pub up: f32,
    pub back: f32,
    pub size: f32,
    pub late: f32,
    pub kind: usize,
}

/// Number `i` of `n` that have been running after somebody. The first ones stand shoulder to
/// shoulder, the next climb on them, and the small ones look for a gap at the bottom.
pub fn crowd(i: usize, n: usize) -> Place {
    let h = |k: i32| hash01(i as i32, k, 97);
    let first = (n * 11 / 20).max(1);
    let gap = 0.70;
    let kind = if i % 17 == 9 { 2 } else if i % 6 == 4 { 1 } else { 0 };
    if i < first {
        let x = (i as f32 - (first - 1) as f32 * 0.5) * gap + (h(1) - 0.5) * 0.22;
        Place { along: x, up: 0.0, back: 0.0, size: lerp(0.86, 1.14, h(2)), late: 0.05 * x.abs() + 0.35 * h(3), kind }
    } else {
        // Thickest in the middle.
        let k = i - first;
        let m = n - first;
        let x = ((k as f32 + 0.5) / m as f32 * 2.0 - 1.0) * first as f32 * gap * 0.40 + (h(1) - 0.5) * 0.30;
        let small = k % 4 == 3;
        let high = if small { 0.0 } else { 0.58 + 0.30 * h(4) * (1.0 - (x / (first as f32 * gap * 0.42)).powi(2)).max(0.0) };
        Place { along: x, up: high, back: if small { 0.02 } else { 0.05 + 0.10 * h(5) }, size: if small { 0.46 } else { lerp(0.66, 0.88, h(2)) }, late: 0.5 + 0.9 * h(3), kind }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blot_keeps_its_joints() {
        for kind in 0..3 {
            let m = blot(kind);
            println!("{kind}: {} triangles", m.tris());
            // Forty of them stand at the edge of the light.
            assert!(m.tris() < 13_000);
            assert!(m.verts.iter().flat_map(|v| v.joints).all(|j| (j as usize) < JOINTS));
            for act in (0..40).map(|i| jump(i as f32 * 0.05)).chain((0..40).map(|i| chase(i as f32 * 0.05, 0.4))).chain((0..40).map(|i| pressed(i as f32 * 0.1 - 0.5, 0.3, Vec2::ZERO))).chain((0..30).map(|i| beaten(i as f32 * 0.05))) {
                let mut out = vec![];
                joints(kind, &Jelly { squash: act.rest, lean: act.lean, blink: act.blink, mouth: act.mouth }, &act.ink, 1.3, &Mat4::IDENTITY, &mut out);
                assert_eq!(out.len(), JOINTS);
                assert!(out.iter().flatten().flatten().all(|x| x.is_finite() && x.abs() < 9.0));
            }
        }
    }

    /// Not one drop over the line.
    #[test]
    fn nothing_crosses_the_edge_of_the_light() {
        for kind in 0..3 {
            let m = blot(kind);
            for i in 0..60 {
                let act = pressed(0.12 + i as f32 * 0.17, 0.37, Vec2::ZERO);
                let mut out = vec![];
                joints(kind, &Jelly { squash: act.rest, lean: act.lean, blink: act.blink, mouth: act.mouth }, &act.ink, i as f32 * 0.17, &Mat4::IDENTITY, &mut out);
                for x in &m.verts {
                    let p = Vec3::from(x.v.pos).extend(1.0);
                    let z: f32 = (0..4).map(|k| x.weights[k] as f32 / 255.0 * glam::Vec4::from(out[x.joints[k] as usize][2]).dot(p)).sum();
                    assert!(z > -EDGE - 0.035, "kind {kind}, joint {}: {z}", x.joints[0]);
                }
            }
        }
    }
}
