//! Dogear, who leads the Creases: as big as a horse, a hundred pages, and one corner turned down.
//!
//! The other side of his paper is red, and what he makes of himself to strike with shows it. Only
//! what one should remember is amber: the corner of his ear, which one can hang on to, and the backs
//! of the three corners behind his head, which are turned down one by one and count his folds.

use super::creases::{about, neckwards, plates, sheet, through, v, while_, wolf, Act, Fold, Kit, Looks, Pose, Shape, COLLAR, FAN, GONE, LONG, WIDE};
use super::paper::*;
use crate::beast::{paw, Gait, Quad, Stance};
use crate::body::cloth;
use crate::math::*;
use crate::mesh::*;
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use std::sync::OnceLock;

/// The corner of the ear, the three behind the head, a star of a middle and four arms, a ball, and
/// one joint for every page.
const FLAP: usize = super::creases::JOINTS;
const CREST: usize = FLAP + 1;
const STAR: usize = CREST + 3;
const BALL: usize = STAR + 5;
const PAGE: usize = BALL + 1;
pub(super) const JOINTS: usize = PAGE + PAGES;
/// They have been counted.
pub const PAGES: usize = 100;

/// How big he is beside one of his pack.
pub const SIZE: f32 = 1.85;

pub(super) const AMBER: u32 = 0xffb03a;
const RED: u32 = 0xc23a26;
/// How much larger his head is drawn.
const HEAD: f32 = 1.46;

// ---------------------------------------------------------------- Where things are

/// The ear with the corner turned down: the two ends of the fold across it, and the tip as it
/// would stand if anybody ever put it right.
const EAR: [Vec3; 3] = [Vec3::new(-0.070, 1.390, -0.655), Vec3::new(-0.375, 1.450, -0.610), Vec3::new(-0.400, 1.800, -0.560)];
/// How far it is turned: not quite all the way.
const TURNED: f32 = 2.60;

/// One of the three corners behind the head: the two ends of its fold, and its tip.
fn corner(k: usize) -> [Vec3; 5] {
    let a = (k as f32 - 1.0) * 0.74;
    let d = v(a.sin(), a.cos(), 0.34).normalize();
    let n = v(0.0, 0.30, -1.0);
    let n = (n - d * n.dot(d)).normalize();
    let x = d.cross(n);
    let root = v(0.0, 1.130, -0.455);
    [root + d * 0.070 - x * 0.034, root + d * 0.070 + x * 0.034, root + d * 0.270 - x * 0.105, root + d * 0.270 + x * 0.105, root + d * 0.480]
}

/// Half the middle of the star, and how far its arms reach.
const CORE: f32 = 0.30;
const ARM: f32 = 1.20;

/// One of the hundred.
struct Leaf {
    /// The joint of the skeleton it hangs on, or the fan.
    parent: usize,
    at: Vec3,
    rot: Quat,
    size: f32,
    /// When it goes, among the others.
    go: f32,
}

/// A page that runs along `d` and shows its face towards `n`.
fn lying(d: Vec3, n: Vec3) -> Quat {
    let y = -d.normalize_or(Vec3::NEG_Y);
    let z = (n - y * n.dot(y)).normalize_or(y.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z))
}

fn leaves() -> &'static [Leaf] {
    static ALL: OnceLock<Vec<Leaf>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut r = Rng::new(29);
        let mut l: Vec<Leaf> = vec![];
        let mut hang = |parent: usize, at: Vec3, d: Vec3, n: Vec3, size: f32| {
            let q = lying(d, n) * Quat::from_rotation_z(r.s() * 0.10) * Quat::from_rotation_x(r.s() * 0.07);
            // The last ones to go are those round the head.
            let go = saturate(remap(at.z, 0.9, -0.60, 0.0, 0.92) + 0.08 * r.f());
            l.push(Leaf { parent, at, rot: q, size: size * (1.0 + 0.10 * r.s()), go });
        };
        // A mane: three rows round the neck, each lying over the next.
        let a = neckwards();
        let up = Vec3::X.cross(a).normalize();
        let up = if up.y < 0.0 { -up } else { up };
        for (row, (n, back, ring, tilt, size)) in [(14usize, 0.215f32, 0.165f32, 0.62f32, 1.22f32), (14, 0.115, 0.150, 0.50, 1.12), (12, 0.010, 0.135, 0.40, 0.98)].into_iter().enumerate() {
            for i in 0..n {
                let x = (i as f32 + 0.5 * (row % 2) as f32 + 0.25) / n as f32 * TAU;
                let o = up * x.cos() + Vec3::X * x.sin();
                // Longer under the chin, or there would be no beard.
                let beard = 1.0 + 0.22 * (-x.cos()).max(0.0);
                hang(FAN, COLLAR - a * back + o * ring, -a + o * tilt, o + a * tilt, size * beard);
            }
        }
        for s in [-1.0f32, 1.0] {
            // Down both sides like the pages of a book that lies on its face.
            for col in 0..5 {
                let z = lerp(-0.13, 0.47, col as f32 / 4.0);
                let b = if z < 0.02 { paw::CHEST } else if z < 0.34 { paw::SPINE } else { paw::PELVIS };
                let ridge = lerp(0.965, 0.905, col as f32 / 4.0);
                hang(b, v(s * 0.118, ridge - 0.215, z - 0.02), v(s * 0.10, -0.86, 0.50), v(s, 0.16, 0.05), 1.02);
                hang(b, v(s * 0.085, ridge - 0.095, z + 0.03), v(s * 0.34, -0.80, 0.46), v(s, 0.42, 0.05), 1.08);
                hang(b, v(s * 0.014, ridge + 0.020, z), v(s * 0.66, -0.52, 0.44), v(s * 0.62, 0.90, 0.10), 1.08);
            }
            let side = (s > 0.0) as usize;
            for (at, d, k) in [(v(0.110, 0.900, 0.400), v(0.40, -0.80, 0.30), 1.05f32), (v(0.100, 0.900, 0.520), v(0.30, -0.70, 0.62), 1.05), (v(0.185, 0.740, 0.360), v(0.10, -0.95, 0.24), 0.95), (v(0.165, 0.735, 0.520), v(0.05, -0.80, 0.58), 0.95)] {
                hang(paw::LEG[2 + side], at * v(s, 1.0, 1.0), d * v(s, 1.0, 1.0), v(s, 0.22, 0.20), k);
            }
            for (at, d, k) in [(v(0.165, 0.930, -0.400), v(0.36, -0.86, 0.26), 1.0f32), (v(0.175, 0.900, -0.230), v(0.30, -0.80, 0.46), 1.0), (v(0.222, 0.760, -0.320), v(0.04, -0.95, 0.30), 0.86)] {
                hang(paw::LEG[side], at * v(s, 1.0, 1.0), d * v(s, 1.0, 1.0), v(s, 0.22, -0.05), k);
            }
            hang(paw::LEG[side] + 1, v(s * 0.150, 0.520, -0.245), v(s * 0.10, -0.62, 0.80), v(s, 0.10, 0.0), 0.62);
            hang(paw::LEG[2 + side] + 1, v(s * 0.145, 0.360, 0.520), v(s * 0.10, -0.50, 0.90), v(s, 0.10, 0.0), 0.62);
        }
        // And a dozen for a tail.
        for i in 0..12 {
            let t = i as f32 / 11.0;
            let s = [-1.0f32, 0.0, 1.0][i % 3];
            let z = lerp(0.56, 1.02, t);
            let b = paw::COUNT + (((z - 0.52) / 0.092) as usize).min(4);
            hang(b, v(s * 0.045, 0.880 - 0.24 * t, z), v(s * 0.42, 0.10 - 0.55 * t, 1.0), v(s * 0.9, 1.0 - 0.2 * t, 0.1), lerp(1.05, 1.30, t));
        }
        l
    })
}

// ---------------------------------------------------------------- The body

pub(super) fn mesh() -> SkinMesh {
    let size = Vec2::new(WIDE, LONG) * 2.0;
    let mut s = Stock::plain(0xe6d2a4, RED, size);
    s.print = terms(size, 41);
    s.lining = hatching(size, 0.064, s.back.tint(0.80));
    let mut f = Folder::default();
    sheet(&mut f, &s, Some(0.26));
    wolf(&mut f, &s, &Looks { eye: Mat::glow(0xffc24a, 3.0), ears: [false, true], big: HEAD, heavy: 1.0 });
    let marked = Stock { print: vec![], lining: vec![], back: cloth(AMBER), ..s.clone() };
    let up = Vec3::Y;
    let front = Vec3::NEG_Z;

    // ---- The ear: printed in front, so that the corner that hangs over it is the only amber thing
    // on his head.
    let e = [v(-0.035, 1.235, -0.690), v(-0.185, 1.135, -0.640), v(-0.125, 1.180, -0.560)];
    let j = paw::EAR[0] as u8;
    let deep = (EAR[0] + EAR[1]) * 0.5 + v(0.0, -0.01, 0.055);
    let foot = (e[0] + e[1]) * 0.5 + v(0.0, 0.0, 0.040);
    f.facing(&[EAR[0], deep, foot, e[0]], j, front, up, &s);
    f.facing(&[deep, EAR[1], e[1], foot], j, front, up, &s);
    f.facing(&[e[0], e[2], deep, EAR[0]], j, -front, up, &s);
    f.facing(&[e[2], e[1], EAR[1], deep], j, -front, up, &s);
    f.facing(&EAR, FLAP as u8, front, up, &marked);
    // It has the number of the page on it, on the side one sees once it is turned.
    let red = cloth(0xb8321f);
    let n = (EAR[1] - EAR[0]).cross(EAR[2] - EAR[0]).normalize();
    let n = if n.z < 0.0 { -n } else { n };
    let mark = |f: &mut Folder, q: [Vec3; 4], n: Vec3, joint: usize| {
        let q = if (q[1] - q[0]).cross(q[2] - q[0]).dot(n) < 0.0 { [q[3], q[2], q[1], q[0]] } else { q };
        f.spot(&q, joint as u8, red);
    };
    let x = (EAR[1] - EAR[0]).normalize();
    let y = (EAR[2] - (EAR[0] + EAR[1]) * 0.5).normalize();
    let mid = (EAR[0] + EAR[1]) * 0.5 + y * 0.115 + n * 0.0042;
    for (c, w, h) in [(v(-0.046, 0.0, 0.0), 0.0095, 0.050), (v(-0.022, 0.041, 0.0), 0.033, 0.0095), (v(0.020, 0.0, 0.0), 0.0095, 0.050), (v(0.064, 0.0, 0.0), 0.0095, 0.050), (v(0.042, -0.041, 0.0), 0.031, 0.0095)] {
        let c = mid + x * c.x + y * c.y;
        let (w, h) = (x * w, y * h);
        mark(&mut f, [c - w - h, c + w - h, c + w + h, c - w + h], n, FLAP);
    }

    // ---- The three corners behind the head, each with its number on the other side
    for k in 0..3 {
        let [a0, a1, b0, b1, t] = corner(k);
        let tall = t - (b0 + b1) * 0.5;
        f.facing(&[a0, a1, b1, b0], paw::NECK as u8, front, tall, &s);
        f.facing(&[b0, b1, t], (CREST + k) as u8, front, tall, &marked);
        let n = (b1 - b0).cross(tall).normalize();
        let n = if n.z < 0.0 { -n } else { n };
        let x = (b1 - b0).normalize();
        for i in 0..=k {
            let at = (b0 + b1) * 0.5 + tall * 0.30 + n * 0.0042 + x * (i as f32 - k as f32 * 0.5) * 0.036;
            let (w, h) = (x * 0.0090, tall.normalize() * 0.046);
            mark(&mut f, [at - w - h, at + w - h, at + w + h, at - w + h], n, CREST + k);
        }
    }

    star(&mut f, &s);
    ball(&mut f, &s);

    // ---- The pages: every one at the origin, hanging down, its face to the front
    let small = Vec2::new(0.200, 0.290);
    let kinds: Vec<Stock> = [prose(small, 7), prose(small, 8), music(small, 3), prose(small, 12), ledger_leaf(small)]
        .into_iter()
        .zip([0xe9dabau32, 0xe2cfa4, 0xece1c8, 0xd9c393, 0xe6dcc4])
        .map(|(print, c)| Stock { print, back: cloth(c).tint(0.86), ..Stock::plain(c, c, small) })
        .collect();
    let (w, h) = (small.x * 0.5, small.y);
    for i in 0..PAGES {
        let j = (PAGE + i) as u8;
        let s = &kinds[[0, 2, 1, 3, 0, 4, 1, 2, 3, 1][i % 10]];
        // Folded once along the middle, as it lay in its book.
        let bow = 0.016;
        for x in [-1.0f32, 1.0] {
            let mut p = vec![v(0.0, 0.0, bow), v(0.0, -h, bow), v(x * w, -h, 0.0), v(x * w, 0.0, 0.0)];
            if x < 0.0 {
                p.reverse();
            }
            let on: Vec<Vec2> = p.iter().map(|p| Vec2::new(p.x, -p.y - h * 0.5)).collect();
            f.facet(&p, &[j; 4], &on, lerp(0.84, 1.06, hash01(i as i32, 3, 9)) - 0.035 * (x + 1.0), s);
        }
    }
    f.mesh
}

/// A small page out of an account book.
fn ledger_leaf(size: Vec2) -> Vec<Stroke> {
    let h = size * 0.5;
    let mut o = vec![];
    for i in 1..10 {
        let y = -h.y + size.y * i as f32 / 10.0;
        line(&mut o, Vec2::new(-h.x, y), Vec2::new(h.x, y), 0.0030, cloth(0xa9bcd8));
    }
    for x in [-0.55f32, 0.30, 0.66] {
        line(&mut o, Vec2::new(x * h.x, -h.y), Vec2::new(x * h.x, h.y), 0.0034, cloth(0xd9604c));
    }
    o
}

/// Lies flat, arms towards the four sides, each of them folded once along its length.
fn star(f: &mut Folder, s: &Stock) {
    let (bare, turned) = (s.blank(), s.turned());
    let top = v(0.0, 0.075, 0.0);
    for k in 0..4 {
        let q = Quat::from_rotation_y(k as f32 * PI * 0.5);
        let g = |x: f32, y: f32, z: f32| q * v(x, y, z);
        let (a, b) = (g(-CORE, 0.0, -CORE), g(CORE, 0.0, -CORE));
        f.facing(&[top, b, a], STAR as u8, Vec3::Y, a - b, s);
        f.facing(&[a, b, Vec3::ZERO], STAR as u8, Vec3::NEG_Y, a - b, &turned);
        // Each arm leans the way it will turn.
        let (tip, ridge) = (g(-0.10, 0.0, -ARM), g(-0.02, 0.085, -0.46));
        let j = (STAR + 1 + k) as u8;
        f.facing(&[a, ridge, tip], j, Vec3::Y, tip - a, s);
        f.facing(&[ridge, b, tip], j, Vec3::Y, tip - b, &turned);
        f.facing(&[a, b, ridge], j, Vec3::Y, tip - b, &bare);
        f.facing(&[b, a, tip], j, Vec3::NEG_Y, tip - a, &turned);
    }
}

/// What a sheet looks like that somebody has folded once too often.
fn ball(f: &mut Folder, s: &Stock) {
    let (dirs, tris) = icosphere(1);
    let p: Vec<Vec3> = dirs.iter().enumerate().map(|(i, d)| *d * (0.40 + 0.17 * hash01(i as i32, 5, 3))).collect();
    let turned = s.turned();
    f.heart = Some(Vec3::ZERO);
    for (i, t) in tris.iter().enumerate() {
        let q = t.map(|i| p[i as usize]);
        // Crumpled paper has more edges than a ball: every facet is dented.
        let mid = (q[0] + q[1] + q[2]) / 3.0 * lerp(0.80, 1.06, hash01(i as i32, 9, 4));
        for k in 0..3 {
            let shown = if hash01(i as i32, k as i32, 8) < 0.26 { &turned } else { s };
            f.stiff(&[q[k], q[(k + 1) % 3], mid], BALL as u8, q[k] - mid, shown);
        }
    }
    f.heart = None;
    // One ear got away.
    let (a, b, t) = (v(-0.26, 0.34, -0.20), v(-0.44, 0.14, -0.10), v(-0.72, 0.70, -0.16));
    f.facing(&[a, t, b], BALL as u8, Vec3::NEG_Z, Vec3::Y, &s.blank());
    f.facing(&[a.lerp(t, 0.42) - Vec3::Z * 0.012, b.lerp(t, 0.36) - Vec3::Z * 0.012, v(-0.70, 0.24, -0.26)], BALL as u8, Vec3::NEG_Z, Vec3::Y, &Stock { front: cloth(AMBER), ..s.blank() });
}

// ---------------------------------------------------------------- The joints

/// A page somewhere, with a turn and a size.
#[derive(Clone, Copy)]
struct Spot {
    at: Vec3,
    rot: Quat,
    size: f32,
}

impl Spot {
    fn of(m: &Mat4) -> Spot {
        let (s, rot, at) = m.to_scale_rotation_translation();
        Spot { at, rot, size: s.max_element() }
    }
    fn lerp(self, o: Spot, k: f32) -> Spot {
        Spot { at: self.at.lerp(o.at, k), rot: self.rot.slerp(o.rot, k), size: lerp(self.size, o.size, k) }
    }
    fn matrix(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(Vec3::splat(self.size.max(GONE)), self.rot, self.at)
    }
}

/// Where page `i` lies when he has made something else of himself.
fn slot(shape: Shape, i: usize, time: f32) -> Spot {
    let h = |k: i32| hash01(i as i32, k, 77);
    match shape {
        Shape::Boat => {
            // Sixty are planks, twenty stream out behind, ten are a wave at the bow, ten fly from
            // the peak.
            let s = if i % 2 == 0 { -1.0f32 } else { 1.0 };
            if i < 60 {
                let (row, col) = ((i / 2) % 3, i / 6);
                let z = lerp(-0.44, 0.52, (col as f32 + 0.5 * (row % 2) as f32) / 9.5);
                let up = 0.13 + 0.155 * row as f32;
                let lean = 0.349f32;
                let out = v(s * lean.sin(), lean.cos(), 0.0);
                let past = (z.abs() - 0.20).max(0.0);
                // Towards both ends the sides run together.
                let x = s * (up * lean.sin() * (1.0 - past / 0.36).max(0.05) + 0.014 + 0.003 * row as f32);
                let n = v(s * lean.cos(), -lean.sin(), 0.0) + Vec3::Z * z.signum() * past * 1.6;
                Spot { at: v(x, out.y * up + 0.10 * past, z - 0.10), rot: lying(Vec3::Z - Vec3::X * s * z.signum() * past * 0.9, n), size: 0.86 }
            } else if i < 80 {
                let k = (i - 60) as f32 / 19.0;
                let wave = (time * 11.0 - k * 7.0 + h(1) * 2.0).sin();
                Spot { at: v(s * (0.08 + 0.26 * k * h(2)), 0.12 + 0.30 * h(3) * (1.0 - 0.6 * k) + 0.04 * wave, 0.55 + 1.05 * k), rot: lying(v(s * 0.3, 0.16 * wave, 1.0), v(s * 0.3, 1.0, 0.2)), size: 0.9 * (1.0 - 0.35 * k) }
            } else if i < 90 {
                let k = (i - 80) as f32 / 9.0;
                Spot { at: v(s * (0.05 + 0.13 * k), 0.10 + 0.10 * k, -0.56 + 0.18 * k), rot: lying(v(s * 0.9, 0.5 + 0.2 * (time * 9.0 + k * 5.0).sin(), 0.7), v(-s * 0.2, 1.0, -0.8)), size: 0.72 }
            } else {
                let k = (i - 90) as f32 / 9.0;
                Spot { at: v(0.0, 0.62 + 0.24 * k, 0.05 + 0.05 * k), rot: lying(v(s * 0.25 * (time * 13.0 + k * 9.0).sin(), -0.12, 1.0), v(s, 0.1, 0.0)), size: 0.62 }
            }
        }
        Shape::Star => {
            // Teeth along the arms, all the same way round; the rest lie in the middle.
            if i < 72 {
                let (arm, k) = (i % 4, (i / 4) as f32 / 17.0);
                let q = Quat::from_rotation_y(arm as f32 * PI * 0.5);
                let z = -lerp(0.26, 1.02, k);
                let wide = CORE * (1.0 - (-z - CORE).max(0.0) / (ARM - CORE));
                let at = v(-wide * 0.72, 0.030 + 0.004 * (i % 3) as f32, z);
                Spot { at: q * at, rot: q * lying(v(-1.0, 0.10 * (time * 31.0 + i as f32).sin(), 0.42), Vec3::Y), size: lerp(0.95, 0.50, k) }
            } else {
                let a = i as f32 * 2.4;
                Spot { at: v(a.cos() * 0.16, 0.060 + 0.0015 * (i % 9) as f32, a.sin() * 0.16), rot: lying(v(a.sin(), 0.0, -a.cos()), Vec3::Y), size: 0.62 }
            }
        }
        Shape::Blade | Shape::Wolf => {
            // Under the sheet, in a pile that nobody has knocked straight.
            let q = Quat::from_rotation_y((h(1) - 0.5) * 0.30 + if i % 3 == 0 { PI * 0.5 } else { 0.0 });
            let at = v((h(2) - 0.5) * 2.0 * (WIDE - 0.08), -0.004 - 0.0002 * i as f32, (h(3) - 0.5) * 2.0 * (LONG - 0.08));
            Spot { at, rot: q * lying(Vec3::Z, Vec3::Y), size: 1.0 }
        }
        Shape::Ball => {
            let d = v(h(1) * 2.0 - 1.0, h(2) * 2.0 - 1.0, h(3) * 2.0 - 1.0).normalize_or(Vec3::Y);
            Spot { at: d * 0.40 + Vec3::Y * 0.46, rot: lying(d.any_orthonormal_vector() + d * 0.5, d), size: 0.60 }
        }
    }
}

/// The ear, turned at its fold.
fn ear(ear: Mat4, fold: &Fold, time: f32) -> Mat4 {
    let axis = (EAR[1] - EAR[0]).normalize();
    // Whoever hangs on it turns it all the way, and it gives a little.
    let pull = fold.hung;
    let angle = TURNED + 0.42 * pull + 0.045 * (time * 3.1).sin() * (1.0 - pull) + 0.10 * pull * (time * 13.0).sin();
    let long = Mat4::from_scale(Vec3::splat(1.0 + 0.12 * pull));
    ear * about(EAR[0], Mat4::from_quat(Quat::from_axis_angle(axis, angle)) * long)
}

/// The tip of his ear: this is what one hangs on. In the space of the body.
pub fn handle(quad: &Quad, gait: &Gait, fold: &Fold, time: f32) -> Vec3 {
    let bone = Mat4::from_rotation_translation(gait.rot[paw::EAR[0]], gait.pos[paw::EAR[0]]) * Mat4::from_translation(-quad.rest[paw::EAR[0]]);
    ear(bone, fold, time).transform_point3(EAR[0].lerp(EAR[1], 0.5).lerp(EAR[2], 0.82))
}

pub(super) fn joints(kit: &Kit, fold: &Fold) -> Vec<Mat4> {
    let time = kit.time;
    let into = saturate(fold.into);
    // First the pages go, then the wolf that is left over unfolds.
    let core = 3.0 * (1.0 - smoothstep(0.58, 1.0, fold.undone));
    let folds = match fold.shape {
        Shape::Wolf => core,
        Shape::Boat => lerp(3.0, 1.0, into),
        Shape::Blade => lerp(3.0, 0.0, into),
        Shape::Star | Shape::Ball => lerp(3.0, 1.3, smoothstep(0.0, 0.7, into)),
    };
    let mut all = kit.folded(folds, 0.0, fold.adrift);

    // Star and ball are other things than a wolf: what was there draws in, and they come out of it.
    let other = matches!(fold.shape, Shape::Star | Shape::Ball);
    let gone = if other { smoothstep(0.42, 0.72, into) } else { 0.0 };
    let set = match fold.shape {
        Shape::Boat => about(v(0.0, 0.0, 0.20), Mat4::from_rotation_x(fold.edge * 0.36)),
        Shape::Blade => Mat4::from_translation(Vec3::Y * WIDE * smoothstep(0.0, 1.0, fold.edge)) * Mat4::from_rotation_z(fold.edge * PI * 0.5),
        _ => Mat4::IDENTITY,
    };
    let shrink = about(v(0.0, 0.42, 0.0), Mat4::from_scale(Vec3::splat((1.0 - gone).max(GONE))));
    all.iter_mut().for_each(|m| *m = shrink * set * *m);

    all.push(ear(all[paw::EAR[0]], fold, time));
    for k in 0..3 {
        let [_, _, b0, b1, _] = corner(k);
        let down = smoothstep(0.0, 1.0, fold.folds - k as f32);
        let shiver = if fold.folds > 3.0 { 0.20 * (time * 37.0 + k as f32 * 2.0).sin() } else { 0.0 };
        // Forwards, so that one sees its back.
        let x = (b1 - b0).normalize();
        let x = if x.x < 0.0 { -x } else { x };
        let turn = Quat::from_axis_angle(x, -(2.80 * down + shiver));
        all.push(all[paw::NECK] * about((b0 + b1) * 0.5, Mat4::from_quat(turn)));
    }

    // The arms of the star unfold from over its middle.
    let grown = if fold.shape == Shape::Star { smoothstep(0.34, 0.70, into) } else { 0.0 };
    let flat = Mat4::from_translation(Vec3::Y * 0.30) * Mat4::from_rotation_y(fold.spin) * Mat4::from_rotation_x(0.07) * Mat4::from_scale(Vec3::splat(grown.max(GONE)));
    all.push(flat);
    for k in 0..4 {
        let q = Quat::from_rotation_y(k as f32 * PI * 0.5);
        let hinge = q * v(0.0, 0.0, -CORE);
        let shut = PI * (1.0 - smoothstep(0.45, 1.0, into));
        all.push(flat * about(hinge, Mat4::from_quat(Quat::from_axis_angle(q * Vec3::X, shut))));
    }
    let grown = if fold.shape == Shape::Ball { smoothstep(0.40, 0.80, into) } else { 0.0 };
    let shiver = 1.0 + 0.030 * (time * 23.0).sin() * grown;
    all.push(Mat4::from_translation(Vec3::Y * 0.44) * Mat4::from_rotation_z(fold.spin) * Mat4::from_rotation_x(0.10 * (time * 7.0).sin()) * Mat4::from_scale(Vec3::new(grown * shiver, grown / shiver, grown * shiver).max(Vec3::splat(GONE))));

    // ---- The pages
    let fan = kit.fan(0.0);
    let ruffled = fold.fan;
    for (i, l) in leaves().iter().enumerate() {
        let h = |k: i32| hash01(i as i32, k, 31);
        let stir = 0.050 * (time * (2.6 + h(1)) + h(2) * TAU).sin() + 0.55 * ruffled * if l.parent == FAN { 1.0 } else { 0.35 };
        let parent = match l.parent {
            FAN => fan,
            b if b < paw::COUNT => kit.bone(b),
            b => kit.tail[b - paw::COUNT],
        };
        let mut s = Spot::of(&(parent * Mat4::from_scale_rotation_translation(Vec3::splat(l.size), l.rot * Quat::from_rotation_x(stir), l.at)));
        let mid = v(0.0, 0.62, 0.0);
        if fold.shape != Shape::Wolf && into > 0.0 {
            // Not all of them at once.
            let k = smoothstep(0.0, 1.0, into * 1.45 - 0.45 * h(3));
            let there = slot(fold.shape, i, time);
            let there = match fold.shape {
                Shape::Star => Spot { at: Vec3::Y * 0.30 + Quat::from_rotation_y(fold.spin) * there.at, rot: Quat::from_rotation_y(fold.spin) * there.rot, ..there },
                Shape::Ball => Spot { at: Vec3::Y * 0.44 + Quat::from_rotation_z(fold.spin) * (there.at - Vec3::Y * 0.44), rot: Quat::from_rotation_z(fold.spin) * there.rot, ..there },
                _ => Spot::of(&(set * there.matrix())),
            };
            let air = (k * PI).sin();
            let away = (s.at - mid).normalize_or(Vec3::Y);
            s = s.lerp(there, k);
            s.at += away * 0.24 * air;
            s.rot *= Quat::from_rotation_x(1.7 * air * (h(4) - 0.3));
        }
        // One after the other they come loose, sail out, and lie down somewhere.
        let k = saturate((fold.undone - 0.52 * l.go) / 0.30);
        if k > 0.0 {
            let a = h(5) * TAU;
            let r = lerp(0.80, 2.10, h(6).sqrt());
            let goal = Spot { at: v(a.cos() * r, 0.010 + 0.004 * h(7), a.sin() * r), rot: Quat::from_rotation_y(h(8) * TAU) * lying(Vec3::Z, Vec3::Y), size: s.size * (1.0 - fold.adrift) };
            let air = (k * PI).sin();
            let from = s;
            s = s.lerp(goal, smoothstep(0.0, 1.0, k));
            s.at = from.at.lerp(goal.at, k) + Vec3::Y * air * lerp(0.35, 1.05, h(9)) + v((k * 9.0 + a).sin(), 0.0, (k * 8.0 + a).cos()) * 0.16 * air;
            s.rot *= Quat::from_rotation_x(air * lerp(1.5, 5.0, h(10))) * Quat::from_rotation_y(air * 2.0 * (h(11) - 0.5));
        }
        all.push(s.matrix());
    }
    debug_assert_eq!(all.len(), JOINTS);
    debug_assert_eq!(plates().len(), 32);
    all
}

// ---------------------------------------------------------------- What he does

/// How far the star has turned `t` seconds in: up to speed, round and round, and out.
fn whirl(t: f32) -> f32 {
    const FAST: f32 = 15.0;
    let up = saturate((t - 0.20) / 0.50);
    let on = (t - 0.70).clamp(0.0, 0.76);
    let off = saturate((t - 1.46) / 0.50);
    FAST * (0.25 * up * up + on + 0.50 * (off - 0.5 * off * off))
}

pub(super) fn act(a: Act, t: f32) -> Pose {
    let rest = Stance { jaw: 0.12, ..Default::default() };
    let gather = Stance { hips: v(0.0, -0.20, 0.16), lean: v(0.04, 0.0, 0.0), neck: v(0.34, 0.0, 0.0), head: v(-0.36, 0.0, 0.0), jaw: 0.45, ears: 0.7, tail: 0.8, paws: [v(0.0, 0.0, -0.08), v(0.0, 0.0, -0.04), v(0.0, 0.0, 0.05), v(0.0, 0.0, 0.02)], ..rest };
    let dizzy = |t: f32| Stance { hips: v(0.05 * (t * 5.0).sin(), -0.08, 0.0), lean: v(0.0, 0.0, 0.09 * (t * 5.0).sin()), neck: v(0.25, 0.25 * (t * 4.0).sin(), 0.0), head: v(0.20, 0.0, 0.35 * (t * 5.0 + 0.6).sin()), jaw: 0.5, ears: 1.0, ..rest };
    match a {
        Act::Boat => {
            let into = smoothstep(0.10, 0.46, t) * smoothstep(1.78, 1.34, t);
            let run = saturate((t - 0.72) / 0.34);
            Pose {
                stance: through(&[(0.0, rest), (0.18, gather), (1.5, gather), (1.90, rest)], t),
                fold: Fold { shape: Shape::Boat, into, folds: smoothstep(0.08, 0.30, t), edge: while_(0.44, 0.62, 0.72, 0.80, t) - 0.35 * while_(1.02, 1.10, 1.14, 1.30, t), ..Default::default() },
                lift: 0.0,
                ahead: -0.24 * while_(0.46, 0.64, 0.72, 0.80, t) + 4.3 * run + 0.30 * smoothstep(1.06, 1.30, t),
            }
        }
        Act::Star => {
            let into = smoothstep(0.06, 0.52, t) * smoothstep(1.92, 1.50, t);
            Pose {
                stance: if t < 1.0 { through(&[(0.0, rest), (0.16, gather), (1.0, gather)], t) } else { through(&[(1.0, dizzy(t)), (1.95, dizzy(t)), (2.20, rest)], t) },
                fold: Fold { shape: Shape::Star, into, spin: whirl(t), folds: 1.0 + smoothstep(0.08, 0.30, t), ..Default::default() },
                lift: 0.12 * while_(0.40, 0.62, 1.46, 1.70, t),
                ahead: 1.6 * smoothstep(0.62, 1.50, t),
            }
        }
        Act::Blade => {
            // Up as a wolf, open at the top, over on the edge, and then for a moment nothing but a
            // line in the sky.
            let rise = saturate((t - 0.34) / 0.46);
            let fall = saturate((t - 1.14) / 0.14);
            let high = 2.4 * (1.0 - (1.0 - rise) * (1.0 - rise)) * (1.0 - fall * fall);
            let fly = Stance { hips: v(0.0, 0.10, 0.0), lean: v(-0.45, 0.0, 0.0), spine: v(-0.20, 0.0, 0.0), neck: v(0.10, 0.0, 0.0), jaw: 1.1, paws: [v(0.0, 0.30, -0.30), v(0.0, 0.24, -0.26), v(0.0, 0.05, 0.36), v(0.0, 0.05, 0.32)], curl: [-0.3, -0.3, 1.1, 1.1], tail: 0.8, ..rest };
            let up = saturate((t - 4.55) / 0.70);
            let into = if t < 4.0 { smoothstep(0.50, 0.84, t) } else { 1.0 - up };
            let quake = 0.05 * (t * 90.0).sin() * while_(1.27, 1.29, 1.31, 1.46, t);
            Pose {
                stance: through(&[(0.0, rest), (0.20, gather), (0.34, gather), (0.46, fly), (2.0, gather), (5.20, gather), (5.40, rest)], t),
                fold: Fold { shape: if into > 0.0 { Shape::Blade } else { Shape::Wolf }, into, edge: smoothstep(0.84, 1.00, t) * smoothstep(1.70, 1.46, t) + quake, folds: if t < 4.0 { 2.0 + smoothstep(0.08, 0.28, t) } else { 3.0 * (1.0 - up) }, ..Default::default() },
                lift: high,
                ahead: 2.2 * smoothstep(0.34, 0.90, t),
            }
        }
        Act::Greed => {
            // He gets as far as the boat, twice.
            let tried = 0.62 * while_(0.10, 0.26, 0.30, 0.40, t) + 0.45 * while_(0.40, 0.50, 0.52, 0.60, t);
            let ball = smoothstep(0.62, 0.92, t) * smoothstep(4.72, 4.36, t);
            let (shape, into) = if t < 0.61 { (Shape::Boat, tried) } else { (Shape::Ball, ball) };
            Pose {
                stance: if t < 1.0 { through(&[(0.0, rest), (0.16, gather), (1.0, gather)], t) } else { through(&[(1.0, dizzy(t)), (4.80, dizzy(t)), (5.0, rest)], t) },
                fold: Fold { shape, into, spin: 0.9 * smoothstep(0.85, 1.6, t) + 0.10 * (t * 2.6).sin() * ball, folds: if t < 4.2 { 3.0 + smoothstep(0.05, 0.70, t) } else { 0.0 }, ..Default::default() },
                lift: 0.35 * while_(0.66, 0.76, 0.78, 0.94, t) + 0.45 * while_(4.30, 4.44, 4.48, 4.66, t),
                ahead: 0.0,
            }
        }
        Act::Hang => {
            // Dragged down by the ear on his left, and not amused.
            let w = (t * 8.5).sin();
            let k = smoothstep(0.0, 0.22, t);
            let held = Stance {
                hips: v(-0.06 + 0.03 * w, -0.06 + 0.05 * (t * 6.0).sin().abs(), 0.06),
                lean: v(-0.14 + 0.05 * w, 0.12 * w, -0.10),
                spine: v(0.05, 0.18, 0.0),
                neck: v(0.12 + 0.12 * w, 0.42 + 0.20 * w, 0.0),
                head: v(0.20 * w, 0.18, 0.62 + 0.20 * w),
                jaw: 0.75 + 0.35 * w,
                ears: 0.2,
                tail: 0.6,
                paws: [v(0.0, 0.10 * w.max(0.0), -0.10), v(0.0, 0.12 * (-w).max(0.0), 0.04), v(0.0, 0.0, 0.08), v(0.0, 0.0, -0.05)],
                ..rest
            };
            Pose { stance: rest.lerp(&held, k), fold: Fold { hung: k, undone: 0.94 * smoothstep(0.20, 2.30, t), ..Default::default() }, ..Default::default() }
        }
        _ => Pose::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hundred_pages() {
        assert_eq!(leaves().len(), PAGES);
    }

    /// The one part of him that one has to find: it hangs where somebody can jump to, and it is not
    /// inside of his head.
    #[test]
    fn the_ear_can_be_reached() {
        let q = Quad::default();
        for (stance, name) in [(Stance::default(), "standing"), (Act::Blade.at(3.0).stance, "flat")] {
            let g = q.solve(&stance);
            let p = handle(&q, &g, &Fold::default(), 0.0) * SIZE;
            assert!((1.4..2.6).contains(&p.y), "{name}: his ear hangs {:.2} m high", p.y);
            assert!(p.x < -0.45, "{name}: it hangs {:.2} m from the middle", p.x);
        }
    }
}
