//! Nine desks, and who sits at them.
//!
//! A desk is built around whoever sits at it: they are the origin and look along -Z, their right hand
//! is +X, the edge of the desk is a forearm away and its top 0.74 high. What lies on it is the whole
//! character of its owner, and three things on each can be read.

use super::office_bits::*;
use crate::kit::brass;
use crate::math::*;
use crate::mesh::*;
use glam::{Mat4, Quat, Vec2, Vec3};

/// Height of the top, and where it begins and ends going away from the sitter.
pub(super) const HIGH: f32 = 0.74;
pub(super) const NEAR: f32 = -0.32;
pub(super) const FAR: f32 = -1.12;
const HALF: f32 = 0.79;
/// How much shorter one leg of yours is. It is also how fat a certain folder is.
pub(super) const SHORT: f32 = 0.046;
/// The foot of that leg, as you sit.
pub(super) const LEG: Vec2 = Vec2::new(HALF - 0.045, NEAR - 0.05);

/// A place on top of the desk.
fn on(x: f32, z: f32) -> Vec3 {
    v(x, HIGH, z)
}

/// The desk itself. `drawers`: on which side they are, and their colour. `short`: one leg is.
pub(super) fn desk(b: &mut Builder, top: u32, drawers: Option<(f32, u32)>, short: bool) {
    b.with(wood(top));
    block(b, (-HALF, HALF), (HIGH - 0.032, HIGH), (FAR + 0.005, NEAR), 0.007);
    grain(b, (-HALF, HALF), (FAR + 0.02, NEAR - 0.02), HIGH, top);
    b.with(paint(0x9fabac));
    for z in [FAR + 0.05, NEAR - 0.05] {
        block(b, (-HALF + 0.05, HALF - 0.05), (HIGH - 0.075, HIGH - 0.032), (z - 0.014, z + 0.014), 0.0);
    }
    for (x, z) in [(-1.0f32, FAR + 0.05), (1.0, FAR + 0.05), (-1.0, NEAR - 0.05), (1.0, NEAR - 0.05)] {
        let cut = if short && x > 0.0 && z > -0.6 { SHORT } else { 0.0 };
        let x = x * (HALF - 0.045);
        block(b, (x - 0.021, x + 0.021), (0.012 + cut, HIGH - 0.032), (z - 0.021, z + 0.021), 0.004);
        b.cylinder(v(x, cut, z), v(x, 0.016 + cut, z), 0.030, 0.030, 10, true);
    }
    b.with(paint(0x8fb0ac));
    block(b, (-HALF + 0.07, HALF - 0.07), (0.30, HIGH - 0.08), (FAR + 0.030, FAR + 0.044), 0.0);
    if let Some((s, c)) = drawers {
        let x = (s * 0.545 - 0.20, s * 0.545 + 0.20);
        b.with(paint(c));
        block(b, x, (0.06, 0.635), (-0.96, -0.40), 0.006);
        for (y0, y1) in [(0.075f32, 0.330f32), (0.340, 0.475), (0.485, 0.622)] {
            b.with(paint(c).tint(1.10));
            block(b, (x.0 + 0.012, x.1 - 0.012), (y0, y1), (-0.40, -0.388), 0.004);
            b.with(steel(0xaab4b6));
            let y = y1 - 0.040;
            b.cube(v(s * 0.545, y, -0.378), v(0.060, 0.006, 0.010), 0.003);
        }
        b.with(paint(DARK));
        for (dx, z) in [(-0.16f32, -0.45f32), (0.16, -0.45), (-0.16, -0.91), (0.16, -0.91)] {
            b.cylinder(v(s * 0.545 + dx - 0.012, 0.030, z), v(s * 0.545 + dx + 0.012, 0.030, z), 0.030, 0.030, 8, true);
        }
    }
}

/// Cables behind a desk, which somebody once meant to tidy.
fn cables(b: &mut Builder, r: &mut Rng) {
    for k in 0..3 {
        let x = r.range(-0.3, 0.3);
        b.with(paint([DARK, 0xd9d4c6, 0x6f8a8c][k]));
        let y = 0.008;
        let p = [v(x, 0.70, FAR + 0.09), v(x + r.s() * 0.05, 0.36, FAR + 0.12), v(x + r.s() * 0.12, 0.05, FAR + 0.13), v(x + r.s() * 0.24, y, FAR + 0.22), v(x + r.s() * 0.40, y, FAR + 0.16)];
        let pts: Vec<Vec3> = (0..=14).map(|i| curve(&p, i as f32 / 14.0)).map(|q| q.with_y(q.y.max(y))).collect();
        b.tube(&pts, &[0.0052; 15], 5, 1.0, Vec3::X, true);
    }
}

/// Felt between two who sit face to face. It runs along X, and stands on the desks.
pub(super) fn felt(b: &mut Builder, x0: f32, x1: f32, c: u32) {
    b.with(cloth(c));
    block(b, (x0, x1), (HIGH - 0.05, HIGH + 0.36), (-0.014, 0.014), 0.006);
    b.with(paint(0xb9c1bf));
    block(b, (x0, x1), (HIGH + 0.358, HIGH + 0.370), (-0.017, 0.017), 0.0);
}

// ---------------------------------------------------------------- What a screen shows

#[derive(Clone, Copy)]
pub(super) enum Shown {
    /// A contract, with the clause everybody is arguing about.
    Text,
    Table,
    Chart,
    /// One line, a cursor, and no idea what to write.
    Letter,
    /// Somebody has to log in first.
    Door,
    Map,
}
/// Draws it on the glass, which is the local XY plane, `w` wide. Goes with the things that need power.
pub(super) fn shown(b: &mut Builder, w: f32, what: Shown, seed: u64) {
    let h = w * 0.62;
    let mut r = Rng::new(seed);
    let bar = |b: &mut Builder, c: u32, k: f32, x: f32, y: f32, bw: f32, bh: f32, z: f32| {
        b.with(Mat::glow(c, k));
        card(b, v(x * w, y * h, z), bw * w, bh * h);
    };
    let (paper, ink) = (0xeef4ee, 0x7d95a0);
    bar(b, 0xc9dcd8, 0.62, 0.0, 0.0, 1.0, 1.0, 0.0);
    bar(b, 0x5f918f, 0.62, 0.0, 0.47, 1.0, 0.06, 0.0006);
    match what {
        Shown::Text | Shown::Letter => {
            bar(b, paper, 0.80, 0.06, -0.03, 0.66, 0.88, 0.0006);
            bar(b, 0xa9c4c0, 0.60, -0.40, -0.03, 0.14, 0.88, 0.0006);
            bar(b, 0x46606a, 0.55, 0.0, 0.32, 0.34, 0.035, 0.0012);
            let n = if let Shown::Letter = what { 2 } else { 11 };
            for i in 0..n {
                let k = r.range(0.62, 1.0);
                if i == 6 {
                    bar(b, 0xffd98a, 0.85, 0.06, 0.22 - 0.056 * i as f32, 0.56, 0.050, 0.0012);
                }
                bar(b, ink, 0.55, 0.06 - 0.27 * (1.0 - k), 0.22 - 0.056 * i as f32, 0.54 * k, 0.020, 0.0018);
            }
        }
        Shown::Table => {
            bar(b, paper, 0.80, 0.0, -0.03, 0.94, 0.88, 0.0006);
            for i in 0..11 {
                if i % 2 == 0 {
                    bar(b, 0xd3e4df, 0.75, 0.0, 0.34 - 0.074 * i as f32, 0.94, 0.074, 0.0012);
                }
                for k in 0..6 {
                    let c = if r.chance(0.08) { 0xe07a5f } else { ink };
                    let q = r.range(0.05, 0.12);
                    bar(b, c, 0.55, -0.38 + 0.152 * k as f32, 0.34 - 0.074 * i as f32, q, 0.026, 0.0018);
                }
            }
        }
        Shown::Chart => {
            bar(b, paper, 0.80, 0.0, -0.03, 0.94, 0.88, 0.0006);
            for i in 0..9 {
                let q = 0.10 + 0.055 * i as f32 + r.range(0.0, 0.10);
                let c = [0x6fa7a2, 0xe3b15e, 0x6fa7a2, 0xe07a5f][i % 4];
                bar(b, c, 0.75, -0.36 + 0.09 * i as f32, -0.38 + q * 0.5, 0.058, q, 0.0012);
            }
            bar(b, ink, 0.55, 0.0, -0.385, 0.84, 0.012, 0.0018);
        }
        Shown::Door => {
            bar(b, 0x8fb7b1, 0.62, 0.0, -0.03, 1.0, 0.94, 0.0006);
            bar(b, paper, 0.85, 0.0, -0.02, 0.36, 0.34, 0.0012);
            bar(b, 0xc9d6d2, 0.7, 0.0, 0.03, 0.28, 0.055, 0.0018);
            bar(b, 0xc9d6d2, 0.7, 0.0, -0.05, 0.28, 0.055, 0.0018);
            bar(b, 0xe3b15e, 0.8, 0.0, -0.13, 0.14, 0.055, 0.0018);
        }
        Shown::Map => {
            bar(b, 0x9cc3c4, 0.7, 0.0, -0.03, 0.94, 0.88, 0.0006);
            for i in 0..14 {
                let (x, y) = (r.range(-0.40, 0.05), r.range(-0.40, 0.34));
                bar(b, if i % 4 == 0 { 0xb9d6a0 } else { 0xf0e6cf }, 0.8, x, y, r.range(0.05, 0.13), r.range(0.05, 0.12), 0.0012 + 0.0001 * i as f32);
            }
            bar(b, 0xe0503a, 1.0, -0.10, 0.05, 0.030, 0.048, 0.0040);
        }
    }
}

/// A screen on a desk, and what is on it.
fn terminal(b: &mut Builder, lit: &mut Builder, at: Vec3, yaw: f32, w: f32, what: Shown, seed: u64) {
    monitor(b, at, yaw, w, 0x5d6b72);
    lit.push(b.xf);
    on_screen(lit, at, yaw, w);
    shown(lit, w, what, seed);
    lit.pop();
    lit.pop();
}
/// The light in the shade of a lamp: a small disc that looks down.
fn bulb(lit: &mut Builder, xf: Mat4, at: Vec3, yaw: f32) {
    lit.push(xf);
    lit.at(at, Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.42));
    lit.with(Mat::glow(0xffd596, 3.0));
    lit.disc(0.004, 0.062, 14, false);
    lit.pop();
    lit.pop();
}

/// A picture in a frame that stands by itself, looking along +Z.
fn frame(b: &mut Builder, at: Vec3, yaw: f32, w: f32, h: f32, c: u32) {
    b.at(at, Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.16));
    b.with(paint(c));
    block(b, (-w * 0.5, w * 0.5), (0.0, h), (-0.012, 0.0), 0.003);
    b.with(paint(PAPER));
    card(b, v(0.0, h * 0.5, 0.0008), w - 0.022, h - 0.022);
    b.pop();
}
/// Things pinned to something upright: which picture is on it is up to `f`.
fn pinned(b: &mut Builder, at: Vec3, turn: f32, w: f32, h: f32, c: u32, f: impl FnOnce(&mut Builder)) {
    b.at(at, Quat::from_rotation_z(turn));
    b.with(paint(c));
    card(b, v(0.0, 0.0, 0.0), w, h);
    b.at(v(0.0, 0.0, 0.0012), Quat::IDENTITY);
    f(b);
    b.pop();
    b.with(paint(0xe0503a));
    b.cube(v(0.0, h * 0.5 - 0.010, 0.004), v(0.005, 0.005, 0.004), 0.002);
    b.pop();
}

// ---------------------------------------------------------------- Yours

/// What stands on your desk, each by itself, because on Friday it all goes different ways: where it
/// stands, where it ends up on the floor, and how it lies there (turned about Y, then X, then Z).
pub(super) const LOADS: [(Vec3, Vec3, [f32; 3]); 8] = [
    (Vec3::new(-0.46, HIGH, -0.90), Vec3::new(0.05, 0.02, -0.75), [0.5, PI * 0.5, 0.0]),
    (Vec3::new(-0.42, HIGH, -0.585), Vec3::new(0.42, 0.01, 0.10), [0.9, 0.0, 0.10]),
    (Vec3::new(0.16, HIGH, -0.565), Vec3::new(0.95, 0.004, -0.10), [-0.7, 0.0, 0.0]),
    (Vec3::new(0.565, HIGH, -0.475), Vec3::new(1.08, 0.02, 0.22), [0.0, 0.0, 1.4]),
    (Vec3::new(0.595, HIGH, -0.925), Vec3::new(1.02, 0.13, -0.86), [0.0, 0.0, -PI * 0.5]),
    (Vec3::new(-0.135, HIGH, -0.445), Vec3::new(0.66, 0.042, 0.42), [0.0, 0.0, -1.5]),
    (Vec3::new(0.33, HIGH, -1.02), Vec3::new(0.62, 0.05, -1.05), [0.0, 0.0, -1.45]),
    (Vec3::new(0.13, HIGH, -1.04), Vec3::new(0.48, 0.02, -0.62), [0.0, -1.5, 0.0]),
];

/// The desk by the window. The things on it are made with their foot on the origin.
/// They come in the order of [`LOADS`].
pub(super) fn yours(lit: &mut Builder) -> Vec<Mesh> {
    let mut all = vec![];
    let mut add = |f: &mut dyn FnMut(&mut Builder)| {
        let mut b = Builder::new();
        f(&mut b);
        all.push(b.finish());
    };
    // A screen, on the left, where it does not stand in the view.
    add(&mut |b| {
        monitor(b, Vec3::ZERO, 0.42, 0.44, 0x5d6b72);
        // A colleague says good morning.
        b.at(Quat::from_rotation_y(0.42) * v(0.17, 0.140, 0.017), Quat::from_rotation_y(0.42));
        note_with(b, Vec3::ZERO, 0.070, 0xffe08a, &["MORNING", "NELL"]);
        b.pop();
    });
    lit.at(LOADS[0].0, Quat::IDENTITY);
    on_screen(lit, Vec3::ZERO, 0.42, 0.44);
    shown(lit, 0.44, Shown::Text, 7);
    lit.pop();
    lit.pop();
    add(&mut |b| {
        keyboard(b, Vec3::ZERO, 0.18, 0xe9e2d2);
        mouse(b, v(0.27, 0.0, 0.0), 0.1, 0xe9e2d2);
    });
    // Two papers side by side on a green blotter: the promise, and what became of it.
    add(&mut |b| {
        b.with(paint(0x9db9a6));
        block(b, (-0.30, 0.30), (0.0, 0.004), (-0.215, 0.215), 0.0);
        b.with(wood(0xb48a5e));
        for x in [-0.30f32, 0.30] {
            block(b, (x - 0.018, x + 0.018), (0.0, 0.007), (-0.215, 0.215), 0.0);
        }
        sheet(b, v(-0.125, 0.0055, 0.0), 0.02, 0.21, 0.297, PAPER, 9);
        sheet(b, v(0.120, 0.0055, 0.012), -0.03, 0.205, 0.29, 0xfaf4e2, 7);
        b.with(paint(INK));
        b.cylinder(v(0.02, 0.012, 0.06), v(0.055, 0.012, 0.19), 0.0045, 0.0045, 6, true);
    });
    // The stamp, on its pad.
    add(&mut |b| {
        b.with(paint(DARK)).cube(v(0.0, 0.009, 0.0), v(0.058, 0.009, 0.042), 0.004);
        b.with(paint(RED)).cube(v(0.0, 0.0185, 0.0), v(0.050, 0.002, 0.034), 0.0);
        b.with(wood(0x9c6b46)).cube(v(0.0, 0.032, 0.0), v(0.040, 0.011, 0.018), 0.004);
        b.with(gloss(0xb5493a));
        b.lathe(&[(0.0, 0.040), (0.010, 0.042), (0.009, 0.066), (0.019, 0.084), (0.020, 0.098), (0.012, 0.108), (0.0, 0.110)], 12, false);
    });
    add(&mut |b| trays(b, Vec3::ZERO, 0.0, 0x7ba5a1, &mut Rng::new(5)));
    add(&mut |b| {
        mug(b, v(0.0, 0.004, 0.0), 0.5, 0x5f8fa8, Some(0x8a5f43));
        b.with(cloth(0xd9a05a)).cylinder(Vec3::ZERO, v(0.0, 0.004, 0.0), 0.052, 0.052, 14, true);
    });
    // A cactus, which has been here longer than you, and Memo in a frame.
    add(&mut |b| plant(b, Green::Cactus, 0.17, 0xd98c64, 3));
    add(&mut |b| {
        frame(b, Vec3::ZERO, 0.0, 0.125, 0.155, 0xc99a5c);
        // Two ears, whiskers, contempt.
        b.at(v(0.0, 0.0, 0.0), Quat::from_rotation_x(-0.16));
        b.with(paint(0x8fb7b1));
        card(b, v(0.0, 0.078, 0.0014), 0.100, 0.130);
        b.with(paint(0x6b6f7d));
        spot(b, v(0.0, 0.062, 0.0020), 0.033, 16);
        for s in [-1.0f32, 1.0] {
            b.tri3(v(s * 0.010 - 0.012, 0.086, 0.0020), v(s * 0.010 + 0.012, 0.086, 0.0020), v(s * 0.026, 0.114, 0.0020));
            b.with(paint(0xe8d36a));
            spot(b, v(s * 0.013, 0.066, 0.0026), 0.0065, 8);
            b.with(paint(0x6b6f7d));
        }
        b.pop();
    });
    all
}

/// The folder. It lies with its long side towards the window, and its name on top, and under your
/// desk it is just thick enough. Its middle is the origin.
pub(super) fn folder() -> Mesh {
    let mut b = Builder::new();
    let (w, d, t) = (0.188f32, 0.130f32, SHORT);
    // Sixty sheets that want to get out, a cover that does not let them.
    for i in 0..5 {
        b.with(paint([0xeadfbe, 0xe3d6b2, 0xefe6cb][i % 3]));
        let y = 0.006 + (t - 0.012) * (i as f32 + 0.5) / 5.0;
        let o = [0.004f32, -0.003, 0.006, -0.001, 0.003][i];
        b.cube(v(o, y, 0.002 - o), v(w - 0.008, (t - 0.012) * 0.1, d - 0.005), 0.0);
    }
    let old = 0xdcc07c;
    b.with(paint(old));
    b.cube(v(0.0, 0.003, 0.0), v(w, 0.003, d), 0.0);
    b.cube(v(0.0, t - 0.0025, 0.0), v(w, 0.0025, d), 0.0);
    b.cube(v(0.0, t * 0.5, -d + 0.002), v(w, t * 0.5, 0.002), 0.0);
    // Where the leg stood, for three years.
    b.with(paint(old).tint(0.80));
    b.at(v(-w + 0.045, t + 0.0004, 0.030), Quat::IDENTITY);
    b.disc(0.0, 0.031, 14, true);
    b.with(paint(old).tint(0.90));
    b.disc(0.0004, 0.023, 14, true);
    b.pop();
    // A label that was white once, and a name in capitals.
    b.at(v(0.0, t + 0.0003, 0.030), Quat::from_rotation_x(-PI * 0.5));
    b.with(paint(0xf3e8c6));
    card(&mut b, v(0.0, 0.0, 0.0002), w * 2.0 - 0.020, 0.060);
    b.with(paint(0x9c4a36));
    card(&mut b, v(0.0, 0.026, 0.0004), w * 2.0 - 0.030, 0.0022);
    card(&mut b, v(0.0, -0.026, 0.0004), w * 2.0 - 0.030, 0.0022);
    b.with(paint(INK));
    write_at(&mut b, v(0.0, -0.001, 0.0007), TITLE, 0.0225, 0.17);
    b.with(paint(0xa98f55));
    write_at(&mut b, v(0.10, 0.066, 0.0004), NUMBER, 0.020, 0.13);
    b.pop();
    // On the side one sees from the window: the number again.
    b.with(paint(0xf3e8c6));
    card(&mut b, v(0.085, t * 0.5, d - 0.0025), 0.11, t * 0.62);
    b.with(paint(INK));
    write_at(&mut b, v(0.085, t * 0.5, d - 0.0018), NUMBER, 0.020, 0.15);
    // A ribbon round it, tied by somebody who meant it.
    b.with(cloth(0xc2584a));
    b.cube(v(0.125, t * 0.5, 0.0), v(0.0045, t * 0.5 + 0.0012, d + 0.0012), 0.0);
    b.finish()
}
pub const TITLE: &str = "LINDQVIST V. TALLOWGATE";
pub const NUMBER: &str = "BN 2214";

// ---------------------------------------------------------------- The others

/// Nell: she says it with paper, and keeps time.
pub(super) fn nell(b: &mut Builder, lit: &mut Builder) {
    let mut r = Rng::new(2);
    desk(b, BIRCH, Some((-1.0, MANILA)), false);
    cables(b, &mut r);
    let (at, w) = (on(-0.10, -0.90), 0.48);
    terminal(b, lit, at, 0.06, w, Shown::Text, 21);
    // Notes all round the screen, like petals.
    on_screen(b, at, 0.06, w);
    const PETALS: [u32; 4] = [0xffe08a, 0xffc3a0, 0xa9dccd, 0xffe9a8];
    let (hw, hh) = (w * 0.5, w * 0.31);
    for i in 0..5 {
        note(b, v(-hw + 0.060 + 0.105 * i as f32, hh + 0.030, 0.002), 0.074, PETALS[i % 4], &mut r);
    }
    for i in 0..3 {
        note(b, v(-hw - 0.022, hh - 0.060 - 0.095 * i as f32, 0.003), 0.074, PETALS[(i + 2) % 4], &mut r);
    }
    note(b, v(hw + 0.022, hh - 0.165, 0.003), 0.074, PETALS[2], &mut r);
    note_with(b, v(hw + 0.020, hh - 0.060, 0.004), 0.082, 0xffe08a, &["21:00"]);
    note(b, v(-hw + 0.10, -hh - 0.020, 0.003), 0.074, PETALS[1], &mut r);
    b.pop();
    keyboard(b, on(-0.10, -0.565), 0.0, 0xdfe4df);
    mouse(b, on(0.17, -0.575), 0.0, 0xdfe4df);
    // The metronome. It is never wound up when anybody is looking.
    b.at(on(0.60, -0.93), Quat::from_rotation_y(-0.30));
    b.with(wood(0x9c6b46));
    b.at(v(0.0, 0.0, 0.0), Quat::from_rotation_y(PI * 0.25));
    b.lathe(&[(0.0, 0.0), (0.090, 0.0), (0.090, 0.022), (0.082, 0.026), (0.032, 0.205), (0.022, 0.222), (0.0, 0.232)], 4, true);
    b.pop();
    b.with(paint(0xf0e3c4));
    b.quad(v(-0.036, 0.034, 0.0585), v(0.036, 0.034, 0.0585), v(0.018, 0.180, 0.0300), v(-0.018, 0.180, 0.0300));
    b.with(steel(0xd9d9cf));
    b.beam(v(0.0, 0.040, 0.063), v(0.036, 0.212, 0.036), 0.005, 0.003, Vec3::Z, 0.0);
    b.with(brass()).cube(v(0.022, 0.146, 0.0475), v(0.011, 0.009, 0.005), 0.002);
    b.pop();
    // A key to somebody's front door, on a brass tag with its number.
    b.at(on(0.42, -0.50), Quat::from_rotation_y(0.35));
    b.with(brass());
    b.at(v(0.0, 0.004, 0.0), Quat::from_rotation_x(-PI * 0.5));
    let ring: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; v(0.036 + 0.021 * a.cos(), 0.021 * a.sin(), 0.0) }).collect();
    b.tube(&ring, &[0.0034; 17], 5, 1.0, Vec3::Z, false);
    b.beam(v(-0.062, 0.0, 0.0), v(0.016, 0.0, 0.0), 0.008, 0.007, Vec3::Z, 0.0);
    b.beam(v(-0.052, 0.0, 0.0), v(-0.052, -0.026, 0.0), 0.010, 0.006, Vec3::Z, 0.0);
    b.beam(v(-0.034, 0.0, 0.0), v(-0.034, -0.018, 0.0), 0.008, 0.006, Vec3::Z, 0.0);
    b.pop();
    b.with(brass()).cylinder(v(0.098, 0.0, 0.004), v(0.098, 0.005, 0.004), 0.034, 0.034, 18, true);
    b.with(paint(0x6b4a2a));
    b.at(v(0.098, 0.0058, 0.004), Quat::from_rotation_x(-PI * 0.5));
    write(b, "14", 0.036, 0.17, 0.0);
    b.pop();
    b.pop();
    // A pad, and a pencil whose end has seen meetings.
    sheet(b, on(0.44, -0.72) + Vec3::Y * 0.004, 0.10, 0.15, 0.21, 0xfaf4e2, 5);
    b.at(on(0.255, -0.60) + Vec3::Y * 0.006, Quat::from_rotation_y(0.25));
    b.with(paint(0xe8b23f)).cylinder(v(0.0, 0.0, -0.075), v(0.0, 0.0, 0.070), 0.0056, 0.0056, 6, false);
    b.with(paint(0xecd2a8)).cylinder(v(0.0, 0.0, -0.075), v(0.0, 0.0, -0.092), 0.0056, 0.0012, 6, true);
    b.with(paint(0xc9a06a));
    for (i, k) in [0.0046f32, 0.0036, 0.0050, 0.0034, 0.0044].into_iter().enumerate() {
        let z = 0.070 + 0.006 * i as f32;
        b.cylinder(v(0.0, 0.0, z), v(0.0, 0.0, z + 0.006), k, [0.0036, 0.0050, 0.0034, 0.0044, 0.0030][i], 6, i == 4);
    }
    b.pop();
    // Tea with a lid on, because she forgets it, and two plants that are doing well.
    mug(b, on(-0.46, -0.50), 2.4, 0xe9c9a0, None);
    b.with(cloth(0x7fae9a)).cylinder(on(-0.46, -0.50) + Vec3::Y * 0.094, on(-0.46, -0.50) + Vec3::Y * 0.104, 0.046, 0.044, 12, true);
    b.with(paint(0xd98c64));
    cushion(b, on(-0.46, -0.50) + Vec3::Y * 0.112, Vec3::splat(0.010), 2.0, 1);
    b.at(on(-0.62, -0.97), Quat::IDENTITY);
    plant(b, Green::Spider, 0.30, 0xe3dccb, 5);
    b.pop();
    b.at(on(0.38, -1.00), Quat::IDENTITY);
    plant(b, Green::Snake, 0.27, 0x7fa9a4, 6);
    b.pop();
}

/// Tam: pins, notebooks, and a map that nobody asked for.
pub(super) fn tam(b: &mut Builder, lit: &mut Builder) {
    let mut r = Rng::new(3);
    desk(b, BIRCH, Some((1.0, 0x8fb0ac)), false);
    cables(b, &mut r);
    let (at, w) = (on(0.40, -0.88), 0.44);
    terminal(b, lit, at, -0.30, w, Shown::Map, 31);
    // Little lights round the screen, left over from three winters ago.
    lit.push(b.xf);
    on_screen(lit, at, -0.30, w);
    for i in 0..22 {
        let t = i as f32 / 22.0;
        let (hw, hh) = (w * 0.5 + 0.012, w * 0.31 + 0.012);
        let p = match (t * 4.0) as i32 { 0 => v(lerp(-hw, hw, t * 4.0), hh, 0.0), 1 => v(hw, lerp(hh, -hh, t * 4.0 - 1.0), 0.0), 2 => v(lerp(hw, -hw, t * 4.0 - 2.0), -hh, 0.0), _ => v(-hw, lerp(-hh, hh, t * 4.0 - 3.0), 0.0) };
        lit.with(Mat::glow([0xffb648, 0xff7a5c, 0x7fe0d0, 0xffe08a][i % 4], 1.8));
        lit.cube(p, v(0.0065, 0.0065, 0.0065), 0.0);
    }
    lit.pop();
    lit.pop();
    keyboard(b, on(0.30, -0.56), -0.12, 0xf0d9c0);
    mouse(b, on(0.60, -0.55), -0.1, 0xf0d9c0);
    // On the felt: nine thousand footprints on squared paper. Along one side they stop dead.
    let back = FAR + 0.018;
    pinned(b, v(-0.34, HIGH + 0.205, back), 0.0, 0.46, 0.29, 0xfaf2da, |b| {
        b.with(paint(0xdfe6dc));
        for i in 0..11 {
            card(b, v(-0.21 + 0.042 * i as f32, 0.0, 0.0002), 0.0012, 0.27);
        }
        for i in 0..7 {
            card(b, v(0.0, -0.126 + 0.042 * i as f32, 0.0002), 0.44, 0.0012);
        }
        let mut r = Rng::new(9000);
        b.with(paint(0x4f6f8c));
        for _ in 0..420 {
            // More of them near the kerb: he goes as far as he may.
            let k = r.f();
            let y = -0.062 + 0.185 * k * k;
            let x = r.range(-0.215, 0.215);
            card(b, v(x, y + 0.004 * r.s(), 0.0006), 0.0052, 0.0034);
        }
        b.with(paint(0xe0503a));
        card(b, v(0.0, -0.071, 0.0008), 0.44, 0.0036);
        write_at(b, v(0.150, -0.106, 0.0008), "WHY?", 0.036, 0.17);
        b.with(paint(INK));
        write_at(b, v(-0.095, -0.106, 0.0008), "9000 STEPS", 0.022, 0.15);
    });
    // Pins, more than a lanyard can carry.
    const PINS: [u32; 7] = [0xffb648, 0xe0503a, 0x5f918f, 0xf4ede0, 0x8a6fb0, 0x7fb56a, 0x5f8fa8];
    for i in 0..17 {
        let (x, y) = (0.02 + 0.075 * (i % 9) as f32 + 0.03 * (i / 9) as f32, HIGH + 0.31 - 0.070 * (i / 9) as f32);
        b.with(gloss(PINS[(i * 3) % 7]));
        b.cylinder(v(x, y, back), v(x, y, back + 0.006), 0.021, 0.019, 12, true);
        b.with(paint(PINS[(i * 5 + 1) % 7]));
        match i % 4 {
            0 => { spot(b, v(x, y, back + 0.0066), 0.009, 6); }
            1 => { card(b, v(x, y, back + 0.0066), 0.016, 0.008); }
            2 => { b.tri3(v(x - 0.010, y - 0.008, back + 0.0066), v(x + 0.010, y - 0.008, back + 0.0066), v(x, y + 0.011, back + 0.0066)); }
            _ => { spot(b, v(x, y, back + 0.0066), 0.012, 10); }
        }
    }
    // The notebooks of a wiki, each with its tabs, and what is left of a candle.
    let mut y = 0.0;
    for i in 0..7 {
        let t = [0.016f32, 0.022, 0.014, 0.020, 0.018, 0.012, 0.016][i];
        let c = [0x5f8fa8, 0xd98c64, 0x7fa06f, 0xe0b45e, 0x8a7fa8, 0xc4665a, 0x5f918f][i];
        b.at(on(-0.62, -0.62) + v(r.s() * 0.010, y + t * 0.5, r.s() * 0.010), Quat::from_rotation_y(r.s() * 0.08));
        b.with(paint(c)).cube(Vec3::ZERO, v(0.080, t * 0.5, 0.108), 0.002);
        b.with(paint(PAPER)).cube(v(0.003, 0.0, 0.0), v(0.080, t * 0.36, 0.106), 0.0);
        for k in 0..4 {
            b.with(paint(PINS[(i + k * 2) % 7])).cube(v(-0.055 + 0.034 * k as f32, 0.0, 0.112), v(0.010, 0.0015, 0.007), 0.0);
        }
        b.pop();
        y += t;
    }
    b.at(on(-0.62, -0.62) + Vec3::Y * y, Quat::IDENTITY);
    b.with(gloss(0xd9e6e2));
    b.lathe(&[(0.0, 0.0), (0.030, 0.0), (0.032, 0.044), (0.030, 0.044), (0.028, 0.010)], 14, true);
    b.with(paint(0xf6e3b8)).cylinder(v(0.0, 0.004, 0.0), v(0.0, 0.032, 0.0), 0.024, 0.021, 12, true);
    b.with(paint(DARK)).cylinder(v(0.0, 0.030, 0.0), v(0.003, 0.042, 0.0), 0.0018, 0.0014, 4, true);
    b.pop();
    // Something with a straw, and wrappers.
    b.at(on(-0.36, -0.46), Quat::IDENTITY);
    b.with(gloss(0xf0c9b0));
    b.lathe(&[(0.0, 0.0), (0.028, 0.0), (0.038, 0.125), (0.040, 0.130), (0.0, 0.134)], 12, true);
    b.with(paint(0xe0503a)).cylinder(v(0.008, 0.13, 0.0), v(0.026, 0.215, 0.010), 0.005, 0.005, 6, true);
    b.pop();
    for (x, z, c) in [(-0.18f32, -0.52f32, 0xe0b45e), (-0.10, -0.44, 0x7fb56a), (-0.26, -0.68, 0xe0503a)] {
        b.with(gloss(c));
        b.at(on(x, z) + Vec3::Y * 0.006, Quat::from_rotation_y(x * 40.0));
        b.cube(Vec3::ZERO, v(0.040, 0.005, 0.016), 0.004);
        b.pop();
    }
    pens(b, on(0.02, -1.00), 0xd98c64, 9, &mut r);
}

/// Osman from Claims rings everybody, and worries about water.
pub(super) fn osman(b: &mut Builder, lit: &mut Builder) {
    let mut r = Rng::new(4);
    desk(b, BIRCH, Some((-1.0, 0xa9b4b2)), false);
    cables(b, &mut r);
    let at = on(-0.36, -0.90);
    terminal(b, lit, at, 0.32, 0.42, Shown::Table, 41);
    // On top of the screen, somebody who floats.
    b.at(at + Quat::from_rotation_y(0.32) * v(0.10, 0.12 + 0.42 * 0.62 + 0.012, -0.004), Quat::from_rotation_y(0.7));
    b.with(paint(0xffcf4a));
    cushion(b, v(0.0, 0.020, 0.0), v(0.026, 0.019, 0.034), 2.3, 2);
    cushion(b, v(0.0, 0.050, 0.014), Vec3::splat(0.018), 2.0, 2);
    b.with(paint(0xe8803a)).cube(v(0.0, 0.047, 0.036), v(0.008, 0.003, 0.008), 0.002);
    b.with(paint(DARK));
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * 0.013, 0.055, 0.026), Vec3::splat(0.0028), 0.0);
    }
    b.pop();
    keyboard(b, on(-0.30, -0.56), 0.10, 0xe9e2d2);
    phone(b, on(0.26, -0.70), -0.15, 0xe9dfc8);
    phone(b, on(0.56, -0.88), -0.35, 0xb5493a);
    // Everybody's number, on a wheel.
    b.at(on(0.60, -0.52), Quat::from_rotation_y(0.5));
    b.with(paint(DARK)).cube(v(0.0, 0.008, 0.0), v(0.065, 0.008, 0.050), 0.003);
    for i in 0..26 {
        let a = (i as f32 / 26.0 - 0.5) * PI * 1.5;
        b.with(paint(if i % 5 == 0 { 0xe0b45e } else { PAPER }));
        b.at(v(0.0, 0.060, 0.0), Quat::from_rotation_x(a));
        b.cube(v(0.0, 0.040, 0.0), v(0.042, 0.022, 0.0009), 0.0);
        b.pop();
    }
    b.pop();
    sheet(b, on(0.10, -0.46) + Vec3::Y * 0.002, 0.06, 0.21, 0.297, PAPER, 8);
    mug(b, on(-0.60, -0.50), 2.0, 0xd9574a, Some(0x9c6b46));
    let light = arm_lamp(b, on(0.02, -1.00), -0.5, 0xe9a24f);
    bulb(lit, b.xf, light, -0.5);
    // An umbrella, indoors, all year.
    b.with(cloth(0x4f7f9a));
    b.cylinder(v(0.835, 0.12, -0.60), v(0.835, 0.62, -0.60), 0.012, 0.032, 8, true);
    b.with(paint(0x9c6b46));
    b.tube(&[v(0.835, 0.62, -0.60), v(0.835, 0.76, -0.60), v(0.825, 0.80, -0.60), v(0.80, 0.80, -0.60), v(0.79, 0.76, -0.60)], &[0.009; 5], 7, 1.0, Vec3::Z, true);
    b.with(paint(0xc9ced0)).cylinder(v(0.835, 0.04, -0.60), v(0.835, 0.12, -0.60), 0.005, 0.007, 5, true);
    // Boots under the desk.
    for s in [-0.075f32, 0.075] {
        b.with(gloss(0xf0bf3f));
        b.cylinder(v(0.30 + s, 0.05, -0.92), v(0.30 + s, 0.30, -0.92), 0.050, 0.058, 10, false);
        cushion(b, v(0.30 + s, 0.045, -0.87), v(0.048, 0.045, 0.105), 3.0, 2);
        b.with(paint(0xd9a62e)).cylinder(v(0.30 + s, 0.285, -0.92), v(0.30 + s, 0.305, -0.92), 0.061, 0.061, 10, true);
    }
    // On the felt: a tide table.
    pinned(b, v(-0.42, HIGH + 0.20, FAR + 0.018), 0.0, 0.22, 0.29, 0xdcecef, |b| {
        b.with(paint(0x4f7f9a));
        write_at(b, v(0.0, 0.112, 0.0), "TIDES", 0.030, 0.17);
        for i in 0..6 {
            let pts: Vec<Vec2> = (0..=12).map(|k| Vec2::new(-0.09 + 0.015 * k as f32, 0.066 - 0.032 * i as f32 + 0.009 * (k as f32 * 1.05 + i as f32).sin())).collect();
            line(b, &pts, 0.0018);
        }
    });
}

/// Gwen from Accounts loves her charts, and lets nobody else staple.
pub(super) fn gwen(b: &mut Builder, lit: &mut Builder) {
    let mut r = Rng::new(5);
    desk(b, BIRCH, Some((-1.0, MANILA)), false);
    cables(b, &mut r);
    terminal(b, lit, on(0.0, -0.92), 0.0, 0.52, Shown::Chart, 51);
    keyboard(b, on(-0.04, -0.58), 0.0, 0xdfe4df);
    mouse(b, on(0.24, -0.58), 0.0, 0xdfe4df);
    // A machine that adds up, and what it has added up, down to the floor.
    b.at(on(0.55, -0.60), Quat::from_rotation_y(-0.14));
    b.with(paint(0xd9d2c2));
    b.at(Vec3::ZERO, Quat::from_rotation_y(-PI * 0.5));
    b.prism(&[Vec2::new(-0.13, 0.0), Vec2::new(0.12, 0.0), Vec2::new(0.12, 0.024), Vec2::new(-0.05, 0.062), Vec2::new(-0.13, 0.066)], -0.095, 0.095);
    b.pop();
    b.at(v(0.0, 0.044, 0.030), Quat::from_rotation_x(0.22));
    for i in 0..4 {
        for k in 0..5 {
            b.with(paint(if i == 3 { 0xe0803f } else if k == 0 { 0x7ba5a1 } else { 0xf7f1e3 }));
            b.cube(v(-0.063 + 0.042 * i as f32, 0.004, -0.058 + 0.030 * k as f32), v(0.015, 0.005, 0.010), 0.002);
        }
    }
    b.pop();
    b.with(gloss(0x9fc4b4)).cube(v(0.0, 0.066, -0.074), v(0.075, 0.010, 0.016), 0.002);
    b.with(paint(0xf7f1e3));
    b.cylinder(v(-0.036, 0.094, -0.112), v(0.036, 0.094, -0.112), 0.024, 0.024, 12, true);
    b.pop();
    let p = [v(0.52, 0.835, -0.72), v(0.58, 0.87, -0.66), v(0.70, 0.80, -0.56), v(0.80, 0.745, -0.46), v(0.835, 0.62, -0.40), v(0.83, 0.32, -0.38), v(0.85, 0.05, -0.34), v(0.92, 0.012, -0.20), v(0.88, 0.05, -0.08), v(0.82, 0.02, 0.02), v(0.88, 0.006, 0.16)];
    let pts: Vec<Vec3> = (0..=44).map(|i| curve(&p, i as f32 / 44.0)).collect();
    for (k, tint) in [(1.0f32, 1.0f32), (-1.0, 0.85)] {
        b.with(paint(0xf9f3e4).tint(tint));
        for q in pts.windows(2) {
            let side = v(0.030, 0.0, -0.012);
            if k > 0.0 { b.quad(q[0] - side, q[0] + side, q[1] + side, q[1] - side); } else { b.quad(q[1] - side, q[1] + side, q[0] + side, q[0] - side); }
        }
    }
    // Pencils in the order of the rainbow. A sheet of gold stars.
    for i in 0..9 {
        let c = [0xc4443a, 0xe0803f, 0xe8b23f, 0xb9c24a, 0x6fa85f, 0x4f9a92, 0x4f7fa8, 0x6f66a8, 0xa85f8c][i];
        b.with(paint(c)).cylinder(on(-0.68 + 0.017 * i as f32, -0.60) + Vec3::Y * 0.005, on(-0.68 + 0.017 * i as f32, -0.44) + Vec3::Y * 0.005, 0.0048, 0.0048, 6, true);
    }
    sheet(b, on(-0.38, -0.47) + Vec3::Y * 0.002, 0.0, 0.12, 0.16, 0xfaf4e2, 0);
    for i in 0..12 {
        if i == 4 || i == 7 {
            continue;
        }
        b.at(on(-0.42 + 0.037 * (i % 3) as f32, -0.525 + 0.037 * (i / 3) as f32) + Vec3::Y * 0.0035, Quat::from_rotation_x(-PI * 0.5));
        star(b, 0.014, 0xeab13c);
        b.pop();
    }
    mug(b, on(-0.60, -0.80), 2.6, 0x7fae9a, Some(0xb98a5a));
    b.at(on(-0.62, -1.00), Quat::IDENTITY);
    plant(b, Green::Rubber, 0.34, 0xe9dcc0, 12);
    b.pop();
    // Three charts, all of which go up.
    let back = FAR + 0.018;
    for (i, x) in [-0.40f32, 0.44, 0.68].into_iter().enumerate() {
        pinned(b, v(x, HIGH + 0.22, back), 0.0, 0.20, 0.25, 0xfcf7ea, |b| match i {
            0 => {
                for k in 0..6 {
                    b.with(paint([0x7ba5a1, 0xe0b45e, 0xd98c64][k % 3]));
                    let h = 0.035 + 0.022 * k as f32;
                    card(b, v(-0.068 + 0.027 * k as f32, -0.090 + h * 0.5, 0.0), 0.020, h);
                }
            }
            1 => {
                b.with(paint(0xc4543f));
                line(b, &[Vec2::new(-0.08, -0.07), Vec2::new(-0.045, -0.035), Vec2::new(-0.01, -0.05), Vec2::new(0.03, 0.02), Vec2::new(0.08, 0.075)], 0.0035);
                b.with(paint(INK));
                line(b, &[Vec2::new(-0.085, 0.09), Vec2::new(-0.085, -0.09), Vec2::new(0.085, -0.09)], 0.0014);
            }
            _ => {
                for (a0, a1, c) in [(0.0f32, 2.6f32, 0x7ba5a1), (2.6, 4.4, 0xe0b45e), (4.4, 5.5, 0xd98c64), (5.5, TAU, 0x5f8fa8)] {
                    b.with(paint(c));
                    let n = 6;
                    for k in 0..n {
                        let f = |t: f32| { let a = lerp(a0, a1, t); v(a.cos() * 0.066, a.sin() * 0.066, 0.0) };
                        b.tri3(Vec3::ZERO, f(k as f32 / n as f32), f((k + 1) as f32 / n as f32));
                    }
                }
            }
        });
    }
}
/// Five points on the local XY plane.
pub(super) fn star(b: &mut Builder, r: f32, c: u32) {
    b.with(paint(c));
    for i in 0..5 {
        let f = |k: f32, r: f32| { let a = (i as f32 + k) / 5.0 * TAU + PI * 0.5; v(a.cos() * r, a.sin() * r, 0.0) };
        b.quad(Vec3::ZERO, f(-0.5, r * 0.44), f(0.0, r), f(0.5, r * 0.44));
    }
}

/// Bea from Legal reads small print for pleasure, and has a lens for it.
pub(super) fn bea(b: &mut Builder, lit: &mut Builder) {
    let mut r = Rng::new(6);
    desk(b, 0xc4a277, Some((1.0, 0x9fb0a6)), false);
    cables(b, &mut r);
    terminal(b, lit, on(-0.50, -0.90), 0.45, 0.40, Shown::Text, 61);
    b.at(v(0.0, 0.0, -0.92), Quat::IDENTITY);
    books(b, -0.02, 0.56, HIGH, 0.0, &mut r);
    b.pop();
    b.with(brass());
    for x in [-0.045f32, 0.585] {
        b.cube(on(x, -1.01) + Vec3::Y * 0.075, v(0.012, 0.075, 0.070), 0.004);
    }
    // The lamp with the green shade. Everybody wanted it when old Mr. Ardent left.
    b.at(on(0.62, -0.72), Quat::from_rotation_y(-0.25));
    b.with(brass());
    b.lathe(&[(0.0, 0.0), (0.075, 0.0), (0.070, 0.014), (0.018, 0.030), (0.010, 0.050), (0.010, 0.300), (0.0, 0.305)], 14, false);
    b.at(v(0.0, 0.315, 0.035), Quat::from_rotation_y(PI * 0.5));
    // A gutter of glass, green outside and white inside.
    for (k, c, rad) in [(1.0f32, 0x5f9f78, 0.080f32), (-1.0, 0xf6f1e0, 0.077)] {
        b.with(gloss(c));
        for i in 0..8 {
            let f = |t: f32, z: f32| { let a = lerp(0.12, PI - 0.12, t); v(a.cos() * rad, a.sin() * rad * 0.82, z) };
            let (t0, t1) = (i as f32 / 8.0, (i + 1) as f32 / 8.0);
            if k > 0.0 { b.quad(f(t0, 0.125), f(t0, -0.125), f(t1, -0.125), f(t1, 0.125)); } else { b.quad(f(t0, -0.125), f(t0, 0.125), f(t1, 0.125), f(t1, -0.125)); }
        }
    }
    b.pop();
    lit.push(b.xf);
    lit.at(v(0.0, 0.330, 0.035), Quat::from_rotation_z(PI * 0.5));
    lit.with(Mat::glow(0xffdf9e, 2.6)).cylinder(v(0.0, -0.10, 0.0), v(0.0, 0.10, 0.0), 0.016, 0.016, 8, true);
    lit.pop();
    lit.pop();
    b.pop();
    // A contract, eleven pages, page nine, and the lens on it.
    let h = pile(b, on(0.14, -0.55), 2, 0.2, &mut r);
    sheet(b, on(0.14, -0.55) + Vec3::Y * (h + 0.001), 0.0, 0.21, 0.297, PAPER, 16);
    b.at(on(0.17, -0.52) + Vec3::Y * (h + 0.012), Quat::from_rotation_y(-0.7) * Quat::from_rotation_x(-PI * 0.5));
    b.with(brass());
    let ring: Vec<Vec3> = (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; v(0.048 * a.cos(), 0.048 * a.sin(), 0.0) }).collect();
    b.tube(&ring, &[0.0052; 21], 6, 1.0, Vec3::Z, false);
    b.with(gloss(0xcfe6e6));
    spot(b, v(0.0, 0.0, -0.001), 0.046, 18);
    b.with(wood(0x8a5a3c)).cylinder(v(0.0, -0.050, 0.0), v(0.0, -0.150, 0.0), 0.007, 0.011, 8, true);
    b.pop();
    // Yellow markers. She goes through one a week.
    for i in 0..3 {
        b.with(paint(0xf2dc4a)).cylinder(on(-0.16 + 0.026 * i as f32, -0.46) + Vec3::Y * 0.009, on(-0.17 + 0.026 * i as f32, -0.34 - 0.01) + Vec3::Y * 0.009, 0.0085, 0.0085, 8, true);
    }
    keyboard(b, on(-0.44, -0.58), 0.2, 0xdfe4df);
    mug(b, on(-0.10, -0.76), 2.2, 0xf4ede0, Some(0xc98f4f));
    // The framed one: clause 14, in four point. You have to stand very close.
    pinned(b, v(-0.36, HIGH + 0.23, FAR + 0.018), 0.0, 0.17, 0.22, 0xfdf9ee, |b| {
        print(b, v(0.0, 0.0, 0.0), 0.11, 0.15, 30, 0x9aa0a6);
    });
}

/// Nobody's. It was Marek's, then it was the fax machine's.
pub(super) fn free(b: &mut Builder, lit: &mut Builder) {
    let mut r = Rng::new(7);
    desk(b, BIRCH, Some((1.0, 0xa9b4b2)), false);
    cables(b, &mut r);
    terminal(b, lit, on(0.0, -0.90), 0.0, 0.44, Shown::Door, 71);
    keyboard(b, on(-0.02, -0.57), 0.0, 0xe9e2d2);
    phone(b, on(0.52, -0.80), -0.25, 0xe9dfc8);
    archive_box(b, on(-0.56, -0.93), 0.0, "MAREK");
    b.at(on(0.34, -1.00), Quat::IDENTITY);
    plant(b, Green::Seedling, 0.14, 0xe0b45e, 4);
    b.pop();
}

/// The ward. Every plant that is given up anywhere on the floor comes here, and most of them leave it
/// upright.
pub(super) fn ward(b: &mut Builder) {
    desk(b, 0xc9b189, None, false);
    let beds: [(Green, f32, f32, f32, u32); 11] = [
        (Green::Gone, -0.62, -0.92, 0.42, 0xd98c64),
        (Green::Rubber, -0.34, -0.94, 0.52, 0xe9dcc0),
        (Green::Spider, -0.04, -0.92, 0.34, 0x7fa9a4),
        (Green::Snake, 0.24, -0.96, 0.40, 0xd98c64),
        (Green::Gone, 0.50, -0.94, 0.30, 0xe0b45e),
        (Green::Monstera, 0.66, -0.62, 0.44, 0xe9dcc0),
        (Green::Seedling, -0.66, -0.50, 0.15, 0xc4665a),
        (Green::Seedling, -0.50, -0.52, 0.13, 0xd98c64),
        (Green::Cactus, -0.34, -0.50, 0.15, 0x7fa9a4),
        (Green::Seedling, -0.18, -0.50, 0.16, 0xe0b45e),
        (Green::Snake, 0.20, -0.58, 0.25, 0x5f8fa8),
    ];
    for (i, (k, x, z, s, c)) in beds.into_iter().enumerate() {
        b.at(on(x, z), Quat::from_rotation_y(i as f32));
        plant(b, k, s, c, 40 + i as u64);
        b.pop();
    }
    // One has a leg in splints.
    b.with(paint(0xe9d3a0)).cylinder(on(-0.315, -0.93) + Vec3::Y * 0.08, on(-0.305, -0.92) + Vec3::Y * 0.42, 0.006, 0.006, 5, true);
    b.with(paint(0xf7f1e3));
    for y in [0.20f32, 0.31] {
        b.cylinder(on(-0.330, -0.935) + Vec3::Y * y, on(-0.330, -0.935) + Vec3::Y * (y + 0.018), 0.022, 0.022, 8, true);
    }
    // A can, and visiting hours.
    b.at(on(0.44, -0.46), Quat::from_rotation_y(0.7));
    b.with(gloss(0x5f918f));
    b.lathe(&[(0.0, 0.0), (0.062, 0.0), (0.056, 0.115), (0.040, 0.125), (0.0, 0.125)], 14, true);
    b.tube(&[v(0.050, 0.035, 0.0), v(0.105, 0.085, 0.0), v(0.150, 0.165, 0.0)], &[0.013, 0.010, 0.008], 7, 1.0, Vec3::Z, true);
    b.cylinder(v(0.145, 0.157, 0.0), v(0.165, 0.188, 0.0), 0.009, 0.021, 9, true);
    let grip: Vec<Vec3> = (0..=8).map(|i| { let a = -0.4 + 3.2 * i as f32 / 8.0; v(-0.040 - 0.045 * a.sin(), 0.085 + 0.060 * a.cos(), 0.0) }).collect();
    b.tube(&grip, &[0.006; 9], 6, 1.0, Vec3::Z, true);
    b.pop();
    b.at(v(0.0, HIGH + 0.20, FAR + 0.018), Quat::IDENTITY);
    b.with(paint(0xfaf4e2));
    card(b, Vec3::ZERO, 0.52, 0.17);
    b.with(paint(0x5f9a6a));
    card(b, v(-0.205, 0.0, 0.0006), 0.018, 0.072);
    card(b, v(-0.205, 0.0, 0.0007), 0.072, 0.018);
    b.with(paint(INK));
    write_at(b, v(0.045, 0.030, 0.0006), "PLANT WARD", 0.050, 0.16);
    write_at(b, v(0.045, -0.040, 0.0006), "VISITORS 12:00", 0.028, 0.15);
    b.pop();
}

/// Dom's desk is older than the firm. Everything on it is at right angles.
pub(super) fn dom(b: &mut Builder, lit: &mut Builder) {
    let w = wood(0xa87f58);
    b.with(w);
    block(b, (-0.90, 0.90), (HIGH - 0.045, HIGH), (FAR - 0.02, NEAR), 0.010);
    grain(b, (-0.89, 0.89), (FAR, NEAR - 0.02), HIGH, 0xa87f58);
    b.with(w);
    for s in [-1.0f32, 1.0] {
        block(b, (s * 0.64 - 0.21, s * 0.64 + 0.21), (0.05, HIGH - 0.045), (FAR + 0.02, NEAR - 0.05), 0.006);
        for (y0, y1) in [(0.09f32, 0.36f32), (0.38, 0.52), (0.54, 0.68)] {
            b.with(wood(0xb68c62));
            block(b, (s * 0.64 - 0.185, s * 0.64 + 0.185), (y0, y1), (NEAR - 0.050, NEAR - 0.040), 0.005);
            b.with(brass());
            cushion(b, v(s * 0.64, (y0 + y1) * 0.5, NEAR - 0.030), Vec3::splat(0.012), 2.0, 1);
        }
        b.with(w);
    }
    block(b, (-0.44, 0.44), (0.16, HIGH - 0.045), (FAR + 0.02, FAR + 0.045), 0.0);
    // Leather let into the top.
    b.with(paint(0x7fa08c));
    mat(b, -0.42, 0.42, -0.96, -0.38, HIGH + 0.0008);
    terminal(b, lit, on(-0.62, -0.92), 0.42, 0.42, Shown::Letter, 81);
    keyboard(b, on(-0.10, -0.52), 0.0, 0xdfe4df);
    // The stack. It has been measured.
    let high = 0.196;
    b.with(paint(0xf1ead9)).cube(on(0.66, -0.90) + Vec3::Y * high * 0.5, v(0.106, high * 0.5, 0.150), 0.0);
    for i in 1..31 {
        let y = high * i as f32 / 31.0;
        b.with(paint(if i % 10 == 0 { 0xd98c64 } else if i % 2 == 0 { 0xc6bca4 } else { 0xddd4bf }));
        for (n, half) in [(Vec3::Z, 0.106f32), (Vec3::X, 0.150), (Vec3::NEG_X, 0.150), (Vec3::NEG_Z, 0.106)] {
            let f = Face::new(on(0.66, -0.90) + n * if n.z.abs() > 0.5 { 0.1505 } else { 0.1065 }, n);
            f.pane(b, (-half, half), (y - 0.0011, y + if i % 10 == 0 { 0.0022 } else { 0.0009 }), 0.0);
        }
    }
    sheet(b, on(0.66, -0.90) + Vec3::Y * (high + 0.0006), 0.0, 0.206, 0.294, 0xfaf5e8, 9);
    b.with(brass()).cube(on(0.66, -0.94) + Vec3::Y * (high + 0.009), v(0.036, 0.008, 0.036), 0.004);
    b.cylinder(on(0.66, -0.94) + Vec3::Y * (high + 0.016), on(0.66, -0.94) + Vec3::Y * (high + 0.034), 0.010, 0.014, 12, true);
    // White cards in a stand, face down. He writes them by hand.
    b.at(on(0.30, -0.95), Quat::IDENTITY);
    b.with(brass()).cube(v(0.0, 0.006, 0.0), v(0.056, 0.006, 0.026), 0.003);
    b.cube(v(0.0, 0.018, 0.024), v(0.056, 0.012, 0.0025), 0.0);
    b.at(v(0.0, 0.012, 0.0), Quat::from_rotation_x(-0.22));
    b.with(paint(0xfdfaf2)).cube(v(0.0, 0.030, 0.0), v(0.047, 0.030, 0.011), 0.0);
    b.pop();
    b.pop();
    b.with(paint(0xfdfaf2)).cube(on(0.18, -0.62) + Vec3::Y * 0.002, v(0.047, 0.0012, 0.028), 0.0);
    b.with(brass()).cylinder(on(0.275, -0.68) + Vec3::Y * 0.006, on(0.275, -0.55) + Vec3::Y * 0.006, 0.0052, 0.0046, 8, true);
    // The mug. Nobody knows what colour it was.
    let at = on(0.44, -0.55);
    b.with(paint(0x8d7355));
    b.at(at + Vec3::Y * 0.001, Quat::IDENTITY);
    let ring = |b: &mut Builder, x: f32, z: f32| {
        let p: Vec<Vec3> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; v(x + 0.044 * a.cos(), 0.0, z + 0.044 * a.sin()) }).collect();
        b.tube(&p, &[0.0018; 19], 4, 0.4, Vec3::Y, false);
    };
    ring(b, 0.05, 0.05);
    ring(b, -0.07, 0.02);
    b.pop();
    b.at(at, Quat::IDENTITY);
    b.push(Mat4::from_scale(Vec3::splat(1.18)));
    mug(b, Vec3::ZERO, -0.6, 0xb8a78a, Some(0x4a3a30));
    b.with(paint(0x6b4f3a));
    for (a, len) in [(1.1f32, 0.05f32), (1.7, 0.035), (2.6, 0.06), (3.4, 0.03)] {
        let d = v(a.sin(), 0.0, a.cos());
        b.beam(d * 0.0418 + Vec3::Y * 0.093, d * 0.0415 + Vec3::Y * (0.093 - len), 0.006, 0.002, d, 0.0);
    }
    b.pop();
    b.pop();
    phone(b, on(-0.30, -0.98), 0.0, 0x8f9a94);
    // His name, for whoever forgets it.
    b.at(on(-0.02, -1.07), Quat::from_rotation_y(PI));
    b.with(wood(0x8a5f40)).cube(v(0.0, 0.026, 0.0), v(0.135, 0.026, 0.012), 0.004);
    b.with(brass()).cube(v(0.0, 0.026, 0.013), v(0.122, 0.018, 0.0015), 0.0);
    b.with(paint(0x5a4028));
    write_at(b, v(0.0, 0.026, 0.0152), "D. VARGA", 0.024, 0.16);
    b.pop();
}

// ---------------------------------------------------------------- Round about

/// A wire basket for paper, and what did not go in.
pub(super) fn bin(b: &mut Builder, balls: &[(f32, f32)]) {
    b.with(steel(0x8b979c));
    let (r0, r1, h) = (0.115f32, 0.145f32, 0.31f32);
    for y in [0.01f32, 0.10, 0.20, 0.31] {
        let r = lerp(r0, r1, y / h);
        let p: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; v(a.cos() * r, y, a.sin() * r) }).collect();
        b.tube(&p, &[if y > 0.3 { 0.006 } else { 0.0032 }; 17], 4, 1.0, Vec3::Y, false);
    }
    for i in 0..16 {
        let a = i as f32 / 16.0 * TAU;
        let d = v(a.cos(), 0.0, a.sin());
        b.cylinder(d * r0, d * r1 + Vec3::Y * h, 0.0024, 0.0024, 4, false);
    }
    b.disc(0.008, r0, 14, true);
    let mut r = Rng::new(77);
    let mut ball = |b: &mut Builder, at: Vec3, s: f32| {
        b.with(paint([PAPER, 0xe9e4d6, 0xf7f0da][r.below(3)]));
        let q = r.f() * 40.0;
        b.blob(2, |d| at + d * s * (0.84 + 0.30 * noise3(d * 2.6 + Vec3::splat(q), 7)));
    };
    for (x, z, y) in [(0.03f32, 0.02f32, 0.05f32), (-0.05, 0.04, 0.06), (0.0, -0.05, 0.06), (0.05, -0.04, 0.14), (-0.04, -0.01, 0.15), (0.02, 0.05, 0.16), (0.0, 0.0, 0.25)] {
        ball(b, v(x, y, z), 0.045);
    }
    for (x, z) in balls {
        ball(b, v(*x, 0.036, *z), 0.040);
    }
}

/// Where the ceiling is not as tight as the contract with the landlord says.
pub(super) fn bucket(b: &mut Builder) {
    b.with(gloss(0xe0b23f));
    b.lathe(&[(0.0, 0.0), (0.105, 0.0), (0.140, 0.245), (0.148, 0.250), (0.148, 0.262), (0.136, 0.262), (0.104, 0.012), (0.0, 0.010)], 18, true);
    b.with(gloss(0x9cc6cc)).disc(0.060, 0.112, 18, true);
    b.with(steel(0xb9c2c4));
    let p: Vec<Vec3> = (0..=12).map(|i| { let a = PI * i as f32 / 12.0; v(0.148 * a.cos(), 0.245 + 0.03 * a.sin(), 0.13 * a.sin()) }).collect();
    b.tube(&p, &[0.0036; 13], 5, 1.0, Vec3::Y, false);
}

/// Letters of flags from a post to a wall, for somebody who has turned forty since. The string hangs
/// from `a` to `e`.
pub(super) fn bunting(b: &mut Builder, a: Vec3, e: Vec3, text: &str) {
    let n = text.chars().count();
    let sag = a.distance(e) * 0.075;
    let p = |t: f32| a.lerp(e, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t);
    let pts: Vec<Vec3> = (0..=32).map(|i| p(i as f32 / 32.0)).collect();
    b.with(paint(0xe9e2d2)).tube(&pts, &[0.0035; 33], 4, 1.0, Vec3::Y, false);
    const FLAGS: [u32; 5] = [0xe59a7c, 0xefcf86, 0x8fbcb2, 0xe9e0c8, 0xd9a0a0];
    let along = (e - a).with_y(0.0).normalize_or(Vec3::X);
    let yaw = (-along.z).atan2(along.x);
    for (i, ch) in text.chars().enumerate() {
        let t = (i as f32 + 0.75) / (n as f32 + 0.5);
        let slope = ((p(t + 0.01) - p(t - 0.01)).y / (p(t + 0.01) - p(t - 0.01)).with_y(0.0).length()).atan();
        for back in [false, true] {
            b.at(p(t), Quat::from_rotation_y(yaw + if back { PI } else { 0.0 }) * Quat::from_rotation_z(if back { -slope } else { slope }));
            b.with(paint(FLAGS[i % 5]).tint(if back { 0.9 } else { 1.0 }));
            let (w, h, z) = (0.095, 0.235, 0.002);
            b.tri3(v(-w, 0.0, z), v(0.0, -h, z), v(w, 0.0, z));
            if ch != ' ' {
                b.with(paint(0x6b5a58));
                let s: String = ch.into();
                write_at(b, v(0.0, -0.078, z + 0.002), &s, 0.085, 0.17);
            }
            b.pop();
        }
    }
}

/// A wool jacket over the back of a swivel chair.
pub(super) fn jacket(b: &mut Builder, c: u32) {
    b.with(cloth(c));
    b.at(v(0.0, 0.0, 0.07), Quat::IDENTITY);
    // Shoulders over the edge, the back hanging down behind, a sleeve to either side.
    b.at(v(0.0, 0.80, 0.290), Quat::from_rotation_x(0.10));
    b.blob(3, |d| {
        let a = d.abs();
        let k = (a.x.powf(3.2) + a.y.powf(3.2) + a.z.powf(3.2)).powf(-1.0 / 3.2);
        let p = d * k * v(0.262, 0.250, 0.055);
        let low = saturate(-p.y / 0.25);
        v(p.x * (1.0 - 0.06 * low), p.y - 0.04 * low * (1.0 + 0.4 * (p.x * 26.0).sin()), p.z - p.x * p.x * 0.75 + 0.012 * (p.x * 30.0).sin() * low)
    });
    b.pop();
    for s in [-1.0f32, 1.0] {
        b.tube(&[v(s * 0.225, 1.00, 0.27), v(s * 0.275, 0.90, 0.27), v(s * 0.285, 0.70, 0.26), v(s * 0.270, 0.50, 0.25)], &[0.050, 0.052, 0.046, 0.042], 9, 0.7, Vec3::Z, true);
    }
    // The collar, and one button that hangs by a thread.
    b.tube(&[v(-0.10, 1.015, 0.215), v(-0.05, 1.045, 0.270), v(0.05, 1.045, 0.270), v(0.10, 1.015, 0.215)], &[0.020; 4], 7, 0.6, Vec3::Y, true);
    b.with(paint(0x6b5238));
    b.cylinder(v(0.262, 0.545, 0.300), v(0.262, 0.545, 0.306), 0.010, 0.010, 8, true);
    b.pop();
}
