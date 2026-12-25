//! The face Hal has by day.
//!
//! Halvard, the caretaker, is made in `office_others.rs`, and these are his numbers: face, hair and beard.
//! As soon as both of them are in one house this file is one too many, and `hal.rs` takes them from there.

use crate::body::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::bone::*;
use crate::sdf::*;
use crate::tailor::*;
use glam::{Quat, Vec3};

/// The face of Halvard Lindqvist. There is an enemy who wears it, five metres up, so it is made here
/// for both of them: whoever knows one of them has to know the other.
pub(crate) fn halvard_face() -> Face {
    Face {
        iris: [0x2a5470, 0x9fd0e4], line: 0x4c4540, skin: 0xe9b594, lips: 0xc07a68, jaw: 1.08, chin: 0.99, nose: 1.34, tip: -56.5, eye: [34.4, -10.5, 18.4, 9.8], tilt: -0.07, soft: 0.80, pupil: 1.18, lash: 0.36, flick: 0.10,
        brow: [17.6, 21.0, 8.4, -0.09, 0.21], mouth: [-78.5, 14.0, 0.10, 0.0], blush: 0.26, age: 2.0, ..Face::default()
    }
}
/// White, and there is still a lot of it.
pub(crate) fn halvard_hair() -> Hair {
    Hair { root: 0xb4b2b6, tip: 0xfaf8f4, body: 6.0, recede: 6.0, ..Hair::default() }
}
/// His beard, his moustache and the ends of his brows. `face` is what [`Body::face`] gave back for
/// [`halvard_face`], `len` how far the beard hangs below the chin, in millimetres: 62 by day.
///
/// It is one soft mass from ear to ear, with broad strands laid over it that run out into points.
pub(crate) fn halvard_beard(b: &mut Body, face: &Field, len: f32) {
    const COLS: usize = 32;
    const ON: usize = 5;
    const ROWS: usize = ON + 8;
    let (looks, hair) = (halvard_face(), halvard_hair());
    let (c, hs) = (b.head(), b.build.head);
    let m = looks.mouth[0];
    // Half a face, from the middle outwards: where it begins, and the edge of the jaw below;
    // millimetres to the side and up.
    let top = [(0.0f32, m - 8.0), (10.0, m - 7.5), (18.0, m - 2.0), (25.0, m + 13.0), (39.0, m + 25.0), (54.0, m + 40.0), (66.0, m + 58.0), (70.5, m + 76.0)].map(|q| v3(q.0, q.1, 0.0));
    let low = [(0.0f32, -106.0f32), (13.0, -106.0), (26.0, -102.0), (39.0, -93.0), (52.0, -79.0), (62.0, -60.0), (69.0, -38.0), (72.0, -14.0)].map(|q| v3(q.0, q.1, 0.0));
    let half: Vec<[(Vec3, Vec3); ROWS + 1]> = (0..=COLS)
        .map(|i| {
            let u = i as f32 / COLS as f32;
            let (t, l) = (curve(&top, u) * 0.001, curve(&low, u) * 0.001);
            let mut edge = (Vec3::ZERO, Vec3::NEG_Z);
            std::array::from_fn(|j| {
                if j <= ON {
                    // As thin as the skin where it begins, then quickly thick.
                    let q = j as f32 / ON as f32;
                    let p = t.lerp(l, q);
                    let (p, n) = if j < 2 { skin_at(&looks, p.x.max(1e-4), p.y) } else { let (p, n) = project(face, c + v3(p.x, p.y, -front(p.x * 1000.0, p.y * 1000.0) * 0.001) * hs); ((p - c) / hs, n) };
                    edge = (p + n * (0.0004 + smoothstep(0.0, 0.62, q) * lerp(0.0165, 0.0085, u)), n);
                    edge
                } else {
                    let s = (j - ON) as f32 / (ROWS - ON) as f32;
                    let long = len * 0.001 * lerp(1.0, 0.10, smoothstep(0.04, 0.80, u));
                    let (e, n) = edge;
                    let p = e + v3(-e.x * 0.26 * s * s, -long * s, (0.013 * s * s - 0.0070 * (s * PI).sin()) * (1.0 - u)) - n * v3(1.0, 0.0, 1.0) * 0.0120 * s.powi(3);
                    (p, (n * v3(1.0, 0.0, 1.0)).normalize_or(n))
                }
            })
        })
        .collect();
    // `x` runs from one ear (-1) to the other, `v` down from where it begins (0) to its lower edge (1).
    let at = |x: f32, v: f32| {
        let (f, g) = (x.abs().min(1.0) * COLS as f32, v.clamp(0.0, 1.0) * ROWS as f32);
        let (i, j) = ((f as usize).min(COLS - 1), (g as usize).min(ROWS - 1));
        let mix = |k: usize| { let (a, b) = (half[k][j], half[k][j + 1]); (a.0.lerp(b.0, g - j as f32), a.1.lerp(b.1, g - j as f32)) };
        let (a, b) = (mix(i), mix(i + 1));
        let (p, n) = (a.0.lerp(b.0, f - i as f32), a.1.lerp(b.1, f - i as f32).normalize_or(Vec3::NEG_Z));
        let side = v3(x.signum(), 1.0, 1.0);
        (p * side, n * side)
    };
    let mut k = Builder::new();
    k.push(glam::Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::IDENTITY, c));
    for (inner, tone) in [(false, 0.30f32), (true, 0.0)] {
        k.with(hair.mat(tone));
        k.ao = if inner { 0.5 } else { 1.0 };
        let net: Vec<Vec<Vec3>> = (if inner { ON - 1 } else { 0 }..=ROWS).map(|j| (0..=COLS * 2).map(|i| { let (p, n) = at(i as f32 / COLS as f32 - 1.0, j as f32 / ROWS as f32); if inner { p - n * 0.0105 * (1.0 - ((j - ON.min(j)) as f32 / (ROWS - ON) as f32).powi(4)) } else { p } }).collect()).collect();
        grid(&mut k, &net, &|p| { let o = (p - v3(0.0, -0.060, -0.010)) * v3(1.0, 0.3, 1.0); if inner { -o } else { o } });
    }
    k.ao = 1.0;
    // From below upwards, like tiles: each row hides where the one under it begins.
    for (row, (n, v0, v1, w)) in [(11usize, 0.34f32, 1.16f32, 9.5f32), (12, 0.20, 0.94, 10.0), (13, 0.09, 0.72, 9.0), (12, 0.02, 0.46, 7.0)].into_iter().enumerate() {
        for i in 0..n {
            let j = |q: u32| hash01(i as i32, row as i32, q) * 2.0 - 1.0;
            let x0 = ((i as f32 + 0.5 + 0.22 * j(1)) / n as f32 * 2.0 - 1.0) * 0.97;
            // They lean towards the middle on their way down.
            let x1 = x0 * lerp(0.86, 0.72, v1) + 0.030 * j(2);
            let end = v1 + 0.075 * j(3) - 0.10 * x0.abs();
            let line: Vec<Vec3> = (0..=12)
                .map(|q| {
                    let t = q as f32 / 12.0;
                    let v = lerp(v0, end, t);
                    let (p, o) = at(lerp(x0, x1, t * t), v);
                    p + o * (0.0010 + 0.0034 * (t * PI).sin()) - Vec3::Y * (v - 1.0).max(0.0) * len * 0.0009
                })
                .collect();
            let w = w * 0.001 * (1.0 + 0.16 * j(4)) * lerp(1.0, 0.70, x0.abs());
            let thick: Vec<f32> = (0..=12).map(|q| { let t = q as f32 / 12.0; w * lerp(0.30, 1.0, smoothstep(0.0, 0.34, t)) * (1.0 - t.powf(2.1)).max(0.012) }).collect();
            k.with(hair.mat(0.50 + 0.22 * j(5) + 0.10 * row as f32));
            k.tube(&line, &thick, 7, 0.40, at(x0, v0).1, false);
        }
    }
    for x in [-1.0f32, 1.0] {
        // The ends of his brows need a comb of their own.
        for (px, py, dx, dy, l) in [(47.0f32, 7.6f32, 0.92f32, -0.02f32, 11.0f32), (51.5, 5.4, 0.86, -0.36, 9.0)] {
            let (p, n) = skin_at(&looks, x * px * 0.001, py * 0.001);
            k.with(hair.mat(0.95));
            k.tuft(p + n * 0.0008, v3(x * dx, dy, -0.10), n, l * 0.001, 0.0026, 0.16);
        }
    }
    // No ring of light on it: that belongs to the head.
    k.mesh.verts.iter_mut().for_each(|v| v.uv = [0.0; 2]);
    k.pop();
    let from = b.mesh.verts.len();
    b.attach(HEAD, k);
    b.mesh.pen(from, 0.75);
    b.moustache(&hair, &looks, face, 45.0, 12.5, 24.0);
}
