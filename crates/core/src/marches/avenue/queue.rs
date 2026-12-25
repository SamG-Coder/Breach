//! By day people stand in line before the kerb, to be knocked down one after the other. It is very well
//! organised: a rope, chairs one brings oneself, soup, and a board that says whose turn it is.
//!
//! Fronts look along +Z. The ropes are laid out like the queue itself: x runs along the Avenue, z across it,
//! and 0 is the head of the Avenue.

use super::lamps::{brass, iron};
use super::{bare, cloth, paint, plank, turn, v2, v3, wood};
use crate::math::*;
use crate::mesh::*;
use glam::{Quat, Vec2, Vec3};

/// Where the ropes run: from post to post.
const ROPES: [&[(f32, f32)]; 5] = [
    // In front, with a gap for whoever is next.
    &[(-2.9, -3.7), (-2.9, -1.5), (-2.9, 0.75), (-2.9, 3.0), (-2.9, 5.3)],
    &[(-2.9, 5.3), (-5.1, 5.3), (-7.3, 5.3)],
    &[(-5.1, -5.95), (-5.1, -3.6), (-5.1, -1.25), (-5.1, 1.1), (-5.1, 3.4)],
    &[(-7.3, 5.3), (-7.3, 3.0), (-7.3, 0.6), (-7.3, -1.75), (-7.3, -4.1)],
    &[(-5.1, -5.95), (-7.3, -5.95), (-9.5, -5.95), (-9.5, -3.6), (-9.5, -1.25), (-9.5, 1.1), (-9.5, 3.4)],
];

/// Posts and ropes, all in one.
pub fn ropes() -> Mesh {
    let mut b = Builder::new();
    let mut there: Vec<Vec2> = vec![];
    for run in ROPES {
        for p in run.iter().map(|p| v2(p.0, p.1)) {
            if there.iter().any(|q| q.distance(p) < 0.1) {
                continue;
            }
            there.push(p);
            b.at(v3(p.x, 0.0, p.y), Quat::from_rotation_x((p.x * 3.1 + p.y).sin() * 0.03) * Quat::from_rotation_z((p.y * 2.3).cos() * 0.03));
            b.with(bare(0xa9a096));
            b.lathe(&[(0.0, 0.0), (0.17, 0.0), (0.17, 0.045), (0.12, 0.075), (0.0, 0.080)], 10, true);
            b.with(wood(0x6f5a48));
            b.cylinder(v3(0.0, 0.06, 0.0), v3(0.0, 0.94, 0.0), 0.030, 0.026, 7, false);
            b.with(brass(1.1));
            b.lathe(&[(0.030, 0.90), (0.042, 0.925), (0.034, 0.955), (0.046, 0.985), (0.034, 1.020), (0.0, 1.030)], 8, false);
            b.pop();
        }
        for w in run.windows(2) {
            let (a, c) = (v3(w[0].0, 0.92, w[0].1), v3(w[1].0, 0.92, w[1].1));
            b.with(cloth(0xb5473a));
            let sag = 0.20 * a.distance(c) / 2.3;
            let pts: Vec<Vec3> = (0..=8).map(|i| i as f32 / 8.0).map(|t| a.lerp(c, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t)).collect();
            b.tube(&pts, &[0.0165; 9], 6, 1.0, Vec3::Y, false);
        }
    }
    b.finish()
}

/// Where the figures go on the board, from the front, and how high they are.
pub const CARDS: [f32; 4] = [-0.63, -0.21, 0.21, 0.63];
pub const CARD_Y: f32 = 1.63;
pub const FIGURE: f32 = 0.31;

/// NOW SERVING. The figures hang on it by themselves, see [`super::serving`].
pub fn board() -> Mesh {
    let mut b = Builder::new();
    b.with(wood(0x6d5442));
    for x in [-0.98f32, 0.98] {
        b.timber(v3(x, -0.3, 0.0), v3(x, 2.62, 0.0), 0.105);
        b.beam(v3(x, 0.55, -0.05), v3(x, 0.0, -0.62), 0.07, 0.07, Vec3::X, 0.008);
    }
    b.cube(v3(0.0, 2.40, 0.0), v3(1.02, 0.052, 0.058), 0.010);
    b.cube(v3(0.0, 1.17, 0.0), v3(1.02, 0.052, 0.058), 0.010);
    b.with(plank(0x2c3a4e));
    b.cube(v3(0.0, 1.78, 0.0), v3(0.94, 0.60, 0.026), 0.004);
    // A little roof, because the figures are made of card.
    b.with(plank(0x8a6a4c));
    for (z, a) in [(0.17f32, 0.42f32), (-0.17, -0.42)] {
        b.at(v3(0.0, 2.63, z), Quat::from_rotation_x(a));
        b.cube(Vec3::ZERO, v3(1.16, 0.016, 0.205), 0.004);
        b.pop();
    }
    let cream = paint(0xf3e9d4);
    b.with(cream);
    b.at(v3(0.0, 2.155, 0.027), Quat::IDENTITY);
    b.write("NOW SERVING", 0.165, 0.028, true);
    b.pop();
    for x in CARDS {
        b.with(cream);
        b.cube(v3(x, CARD_Y, 0.034), v3(0.178, 0.225, 0.008), 0.006);
        b.with(paint(0x8f8674));
        b.cube(v3(x, CARD_Y, 0.0425), v3(0.178, 0.0028, 0.0008), 0.0);
        b.with(brass(1.2));
        for s in [-1.0f32, 1.0] {
            b.cube(v3(x + s * 0.10, CARD_Y + 0.225, 0.040), v3(0.014, 0.020, 0.012), 0.004);
        }
    }
    b.with(paint(0xd8c9a8));
    b.at(v3(0.0, 1.315, 0.027), Quat::IDENTITY);
    b.write("ONE BLOW EACH. PLEASE HAVE YOUR WEAPON READY.", 0.040, 0.0075, false);
    b.pop();
    // A bell for when it changes, and a nail with everybody who has been.
    b.with(brass(1.2));
    b.at(v3(1.17, 2.02, 0.02), Quat::IDENTITY);
    b.lathe(&[(0.092, 0.0), (0.078, 0.030), (0.060, 0.095), (0.034, 0.130), (0.0, 0.138)], 14, false);
    b.lathe(&[(0.0, 0.012), (0.080, 0.012), (0.092, 0.0)], 14, false);
    b.pop();
    b.with(iron(1.4));
    b.tube(&[v3(1.03, 2.22, 0.02), v3(1.17, 2.24, 0.02), v3(1.17, 2.15, 0.02)], &[0.011; 3], 5, 1.0, Vec3::Z, false);
    let mut r = Rng::new(61);
    for i in 0..24 {
        b.with(paint(*r.pick(&[0xe6d9b8, 0xd9b0a0, 0xf0e8d4])));
        b.at(v3(-1.065, 1.52 - i as f32 * 0.006, 0.02 + r.s() * 0.012), turn(r.s() * 0.5 + 1.57) * Quat::from_rotation_z(r.s() * 0.16));
        b.cube(v3(0.0, -0.05, 0.0), v3(0.034, 0.052, 0.0015), 0.0);
        b.pop();
    }
    b.finish()
}

/// A folding chair with a seat of canvas, and on some of them a rug.
pub fn seat(kind: usize) -> Mesh {
    let mut b = Builder::new();
    let (canvas, stripe) = [(0xe9dcc0, 0x3f5578), (0xb9543f, 0xe9dcc0), (0x5f7f78, 0xe9dcc0)][kind % 3];
    b.with(wood(0xb48a58));
    for s in [-1.0f32, 1.0] {
        let x = s * 0.235;
        b.beam(v3(x, 0.0, 0.225), v3(x, 0.90, -0.235), 0.026, 0.042, Vec3::X, 0.004);
        b.beam(v3(x - s * 0.034, 0.0, -0.215), v3(x - s * 0.034, 0.445, 0.205), 0.024, 0.040, Vec3::X, 0.004);
    }
    for (y, z) in [(0.445f32, 0.205f32), (0.455, -0.012), (0.10, 0.175), (0.10, -0.120)] {
        b.beam(v3(-0.235, y, z), v3(0.235, y, z), 0.026, 0.026, Vec3::Y, 0.004);
    }
    let sheet = |b: &mut Builder, p: &dyn Fn(f32, f32) -> Vec3, n: usize| {
        for i in 0..6 {
            b.with(cloth(if i % 2 == 0 { canvas } else { stripe }));
            for j in 0..n {
                let (u0, u1) = (i as f32 / 6.0, (i + 1) as f32 / 6.0);
                let (v0, v1) = (j as f32 / n as f32, (j + 1) as f32 / n as f32);
                let q = [p(u0, v0), p(u1, v0), p(u1, v1), p(u0, v1)];
                b.quad(q[0], q[1], q[2], q[3]);
                b.quad(q[3], q[2], q[1], q[0]);
            }
        }
    };
    sheet(&mut b, &|u, v| v3(-0.222 + 0.444 * u, 0.452 - 0.050 * (v * PI).sin(), 0.205 - 0.215 * v * 1.02), 4);
    sheet(&mut b, &|u, v| v3(-0.222 + 0.444 * u, 0.66 + 0.21 * v, -0.112 - 0.108 * v - 0.020 * (u * PI).sin()), 2);
    if kind == 1 || kind == 4 {
        // Folded over the back for the night.
        b.with(cloth(if kind == 1 { 0x7d5a78 } else { 0x4f6d8a }));
        b.at(v3(0.0, 0.83, -0.215), Quat::from_rotation_x(-0.47));
        b.cube(v3(0.02, -0.10, 0.028), v3(0.19, 0.145, 0.011), 0.008);
        b.cube(v3(0.02, -0.07, -0.028), v3(0.19, 0.115, 0.011), 0.008);
        b.cube(v3(0.02, 0.042, 0.0), v3(0.19, 0.012, 0.038), 0.010);
        b.pop();
    }
    b.finish()
}

/// The soup: a cart that has not gone anywhere for a while, a pot, a stack of bowls, an awning.
pub fn soup() -> Mesh {
    let mut b = Builder::new();
    // Counter.
    b.with(plank(0x9a7450));
    b.cube(v3(0.0, 0.92, 0.12), v3(1.24, 0.030, 0.36), 0.008);
    b.cube(v3(0.0, 0.55, 0.40), v3(1.16, 0.33, 0.020), 0.004);
    b.with(wood(0x6d5442));
    for x in [-1.14f32, 1.14] {
        for z in [-0.18f32, 0.40] {
            b.timber(v3(x, 0.0, z), v3(x, 0.90, z), 0.07);
        }
        // Poles for the awning.
        b.timber(v3(x, 0.0, 0.52), v3(x, 2.18, 0.60), 0.055);
        b.timber(v3(x, 0.0, -0.74), v3(x, 2.52, -0.74), 0.055);
    }
    for x in [-1.06f32, 1.06] {
        b.at(v3(x * 1.24, 0.36, 0.05), Quat::from_rotation_z(PI * 0.5));
        b.with(wood(0x7d5f44));
        let hoop: Vec<Vec3> = (0..=16).map(|i| i as f32 / 16.0 * TAU).map(|a| v3(a.sin() * 0.33, 0.0, a.cos() * 0.33)).collect();
        b.tube(&hoop, &[0.034; 17], 5, 1.0, Vec3::Y, false);
        for k in 0..4 {
            let a = k as f32 / 4.0 * PI;
            b.beam(v3(a.sin() * 0.33, 0.0, a.cos() * 0.33), v3(-a.sin() * 0.33, 0.0, -a.cos() * 0.33), 0.034, 0.028, Vec3::Y, 0.0);
        }
        b.with(iron(1.3));
        b.lathe(&[(0.0, -0.06), (0.06, -0.06), (0.06, 0.06), (0.0, 0.06)], 8, true);
        b.pop();
    }
    // Awning in broad stripes, with a scalloped edge.
    let n = 9;
    for i in 0..n {
        let x = |k: usize| lerp(-1.30, 1.30, k as f32 / n as f32);
        b.with(cloth(if i % 2 == 0 { 0xefe4cc } else { 0x3f5578 }));
        let sag = |t: f32| 0.045 * (t * PI).sin();
        for k in 0..4 {
            let (t0, t1) = (k as f32 / 4.0, (k + 1) as f32 / 4.0);
            let p = |x: f32, t: f32| v3(x, lerp(2.56, 2.17, t) - sag(t), lerp(-0.80, 0.86, t));
            let q = [p(x(i), t1), p(x(i + 1), t1), p(x(i + 1), t0), p(x(i), t0)];
            b.quad(q[0], q[1], q[2], q[3]);
            b.quad(q[3], q[2], q[1], q[0]);
        }
        let m = (x(i) + x(i + 1)) * 0.5;
        let w = (x(1) - x(0)) * 0.5;
        let flap = [v3(m - w, 2.17, 0.862), v3(m - w, 2.04, 0.866), v3(m - w * 0.5, 1.985, 0.868), v3(m + w * 0.5, 1.985, 0.868), v3(m + w, 2.04, 0.866), v3(m + w, 2.17, 0.862)];
        b.facet(&flap, Vec3::Z);
        b.facet(&flap.iter().rev().copied().collect::<Vec<_>>(), Vec3::NEG_Z);
    }
    // The pot on its fire, a ladle, a lid that somebody has only just put down.
    b.at(v3(0.46, 0.95, 0.08), Quat::IDENTITY);
    b.with(iron(1.1));
    b.lathe(&[(0.0, 0.0), (0.19, 0.005), (0.275, 0.09), (0.290, 0.22), (0.262, 0.34), (0.285, 0.365), (0.262, 0.375), (0.240, 0.34)], 18, false);
    b.with(paint(0xc9822e));
    b.disc(0.315, 0.246, 18, true);
    for (x, z, c) in [(0.08f32, 0.05f32, 0xe0a04c), (-0.10, 0.02, 0x7f9a44), (0.02, -0.12, 0xd9632f), (-0.05, 0.13, 0xe9c27a)] {
        b.with(paint(c));
        b.cube(v3(x, 0.318, z), v3(0.026, 0.006, 0.020), 0.003);
    }
    b.with(brass(1.0));
    b.tube(&[v3(0.10, 0.32, 0.06), v3(0.20, 0.50, 0.12), v3(0.26, 0.66, 0.16), v3(0.29, 0.66, 0.18)], &[0.010, 0.009, 0.009, 0.008], 6, 1.0, Vec3::X, true);
    b.pop();
    // Bowls, a loaf, spoons in a jar.
    for (x, z, n) in [(-0.86f32, 0.10f32, 7usize), (-0.60, 0.22, 4)] {
        for i in 0..n {
            b.with(Mat::hex([0xf1e8d6u32, 0xdfe4e2, 0xe8d2b8][i % 3], layer::NONE, 0.4));
            b.at(v3(x + (i as f32 * 1.7).sin() * 0.006, 0.952 + i as f32 * 0.030, z), Quat::IDENTITY);
            b.lathe(&[(0.0, 0.0), (0.045, 0.0), (0.085, 0.040), (0.098, 0.062), (0.092, 0.062), (0.0, 0.022)], 14, false);
            b.pop();
        }
    }
    b.with(paint(0xc58a4a));
    b.blob(2, |d| v3(-0.22, 1.00, 0.18) + d * v3(0.17, 0.060, 0.080));
    b.with(paint(0xe6bb78));
    for i in 0..3 {
        b.at(v3(-0.30 + 0.08 * i as f32, 1.052 - 0.004 * (i as f32 - 1.0).abs(), 0.18), turn(0.5));
        b.cube(Vec3::ZERO, v3(0.008, 0.005, 0.052), 0.002);
        b.pop();
    }
    b.with(Mat::hex(0x8fb0b5, layer::NONE, 0.3));
    b.at(v3(0.94, 0.95, 0.20), Quat::IDENTITY);
    b.lathe(&[(0.0, 0.0), (0.050, 0.0), (0.054, 0.12), (0.048, 0.12), (0.0, 0.03)], 10, false);
    b.with(brass(1.3));
    for i in 0..5 {
        let a = i as f32 * 1.26;
        b.beam(v3(0.0, 0.03, 0.0), v3(a.sin() * 0.055, 0.21, a.cos() * 0.055), 0.008, 0.005, Vec3::X, 0.0);
    }
    b.pop();
    // SOUP. There is only the one.
    b.with(iron(1.3));
    for x in [-0.34f32, 0.34] {
        b.beam(v3(x, 2.00, 0.89), v3(x, 1.86, 0.89), 0.008, 0.008, Vec3::X, 0.0);
    }
    b.with(plank(0x8a6a4c));
    b.cube(v3(0.0, 1.70, 0.89), v3(0.46, 0.165, 0.016), 0.008);
    b.with(paint(0xf6ead0));
    b.at(v3(0.0, 1.70, 0.907), Quat::IDENTITY);
    b.write("SOUP", 0.20, 0.036, true);
    b.pop();
    b.finish()
}

/// Where one gets a number: a small table, a roll of tickets as long as the Avenue, and a stool.
pub fn desk() -> Mesh {
    let mut b = Builder::new();
    b.with(plank(0xa07a52));
    b.cube(v3(0.0, 0.76, 0.0), v3(0.52, 0.022, 0.30), 0.006);
    b.with(wood(0x6d5442));
    for (x, z) in [(-0.45f32, -0.24f32), (0.45, -0.24), (-0.45, 0.24), (0.45, 0.24)] {
        b.timber(v3(x, 0.0, z), v3(x, 0.74, z), 0.050);
    }
    // The roll, on its side.
    b.at(v3(-0.14, 0.93, 0.0), Quat::from_rotation_z(PI * 0.5));
    b.with(paint(0xe8cfa0));
    b.lathe(&[(0.028, -0.052), (0.140, -0.052), (0.140, 0.052), (0.028, 0.052)], 22, true);
    b.with(paint(0xcfae78));
    for r in [0.060f32, 0.086, 0.112] {
        b.lathe(&[(r, 0.0525), (r - 0.004, 0.0525)], 22, true);
        b.lathe(&[(r - 0.004, -0.0525), (r, -0.0525)], 22, true);
    }
    b.pop();
    b.with(brass(1.0));
    b.cylinder(v3(-0.24, 0.93, 0.0), v3(-0.04, 0.93, 0.0), 0.014, 0.014, 8, true);
    for x in [-0.23f32, -0.05] {
        b.beam(v3(x, 0.78, 0.0), v3(x, 0.94, 0.0), 0.014, 0.030, Vec3::Z, 0.0);
    }
    // Its end hangs over the edge and goes on for a bit.
    b.with(paint(0xf0dcb0));
    let strip: Vec<Vec3> = [(1.040f32, 0.080f32), (0.920, 0.145), (0.800, 0.230), (0.788, 0.312), (0.60, 0.318), (0.34, 0.330), (0.08, 0.340), (0.012, 0.420), (0.012, 0.62)].iter().map(|p| v3(-0.14, p.0, p.1)).collect();
    for w in strip.windows(2) {
        b.beam(w[0], w[1], 0.090, 0.003, (w[1] - w[0]).cross(Vec3::X), 0.0);
    }
    b.with(paint(0x2c3a4e));
    b.cube(v3(0.24, 0.800, 0.03), v3(0.085, 0.020, 0.060), 0.006);
    b.with(wood(0xa8793f));
    b.at(v3(0.24, 0.82, 0.03), Quat::from_rotation_z(0.10));
    b.lathe(&[(0.034, 0.0), (0.030, 0.022), (0.013, 0.050), (0.017, 0.085), (0.024, 0.100), (0.0, 0.116)], 10, false);
    b.pop();
    // A stool behind it.
    b.with(plank(0xb08a5c));
    b.at(v3(0.05, 0.0, -0.62), Quat::IDENTITY);
    b.lathe(&[(0.0, 0.455), (0.165, 0.455), (0.170, 0.475), (0.165, 0.492), (0.0, 0.492)], 14, true);
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU + 0.3;
        b.cylinder(v3(a.sin() * 0.175, 0.0, a.cos() * 0.175), v3(a.sin() * 0.105, 0.46, a.cos() * 0.105), 0.017, 0.020, 6, false);
    }
    b.pop();
    b.finish()
}

/// Whoever queues for days brings a few things: a basket, a kettle, boots, a roll of bedding.
pub fn camp(kind: usize) -> Mesh {
    let mut b = Builder::new();
    match kind {
        0 => {
            b.with(cloth(0x6f7f5c));
            b.at(v3(0.0, 0.145, 0.0), Quat::from_rotation_z(PI * 0.5));
            b.lathe(&[(0.0, -0.36), (0.13, -0.36), (0.145, -0.30), (0.145, 0.30), (0.13, 0.36), (0.0, 0.36)], 14, false);
            b.with(paint(0x5a4030));
            for y in [-0.20f32, 0.20] {
                b.lathe(&[(0.144, y - 0.018), (0.151, y - 0.014), (0.151, y + 0.014), (0.144, y + 0.018)], 14, true);
            }
            b.pop();
            b.with(iron(1.5));
            b.at(v3(0.55, 0.0, 0.10), turn(0.6));
            b.lathe(&[(0.0, 0.0), (0.105, 0.0), (0.115, 0.05), (0.090, 0.13), (0.050, 0.150), (0.0, 0.165)], 14, false);
            b.tube(&[v3(0.10, 0.06, 0.0), v3(0.16, 0.10, 0.0), v3(0.18, 0.15, 0.0)], &[0.017, 0.012, 0.010], 6, 1.0, Vec3::Z, true);
            let bail: Vec<Vec3> = (0..=8).map(|i| i as f32 / 8.0 * PI).map(|a| v3(a.cos() * 0.095, 0.12 + a.sin() * 0.12, 0.0)).collect();
            b.tube(&bail, &[0.007; 9], 5, 1.0, Vec3::Z, false);
            b.pop();
        }
        1 => {
            // A basket, with what one eats on the third day.
            b.with(Mat::hex(0xb98a4e, layer::CLOTH, 0.95).tint(1.15));
            b.lathe(&[(0.0, 0.01), (0.150, 0.0), (0.185, 0.10), (0.200, 0.20), (0.190, 0.205), (0.0, 0.12)], 14, false);
            let bail: Vec<Vec3> = (0..=8).map(|i| i as f32 / 8.0 * PI).map(|a| v3(a.cos() * 0.19, 0.20 + a.sin() * 0.19, 0.0)).collect();
            b.tube(&bail, &[0.012; 9], 5, 1.0, Vec3::Z, false);
            b.with(cloth(0xe9e0cc));
            b.blob(1, |d| v3(0.03, 0.18, 0.03) + d * v3(0.13, 0.045, 0.12));
            for (x, z, c) in [(-0.09f32, -0.05f32, 0xc9483a), (-0.04, -0.11, 0xb3a13c)] {
                b.with(paint(c));
                b.blob(1, |d| v3(x, 0.205, z) + d * 0.044);
            }
        }
        _ => {
            // A crate that has become a table, a candle in a bottle, a game nobody is winning.
            b.with(plank(0x9a7a54));
            b.cube(v3(0.0, 0.21, 0.0), v3(0.27, 0.21, 0.21), 0.008);
            b.with(paint(0x3f5a4a));
            b.at(v3(-0.10, 0.42, 0.04), Quat::IDENTITY);
            b.lathe(&[(0.0, 0.0), (0.036, 0.0), (0.038, 0.10), (0.014, 0.145), (0.014, 0.185)], 9, false);
            b.with(paint(0xf1e6cf));
            b.cylinder(v3(0.0, 0.18, 0.0), v3(0.0, 0.26, 0.0), 0.012, 0.011, 7, true);
            b.pop();
            for (i, (x, z, a)) in [(0.05f32, 0.06f32, 0.2f32), (0.10, -0.03, 1.1), (0.16, 0.08, -0.4), (0.03, -0.10, 0.7), (0.19, -0.08, 2.0)].into_iter().enumerate() {
                b.with(paint(if i % 2 == 0 { 0xf4ecda } else { 0xb5473a }));
                b.at(v3(x, 0.4225 + i as f32 * 0.0012, z), turn(a));
                b.cube(Vec3::ZERO, v3(0.030, 0.0010, 0.044), 0.0);
                b.pop();
            }
        }
    }
    b.finish()
}
