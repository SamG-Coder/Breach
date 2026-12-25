//! What stands beyond the kerb, where he has never been: cypresses, walls as high as one's hip, gardens
//! nobody has weeded for a long time, a canal without water.
//!
//! Fronts look along +Z. Pieces of wall and canal are as long as a piece of the road and run along x, from 0.

use super::lamps::{brass, iron};
use super::stones::PIECE;
use super::{bare, cloth, dressed, paint, plank, turn, v2, v3, wood};
use crate::foliage::{self, leaf};
use crate::math::*;
use crate::mesh::*;
use crate::scene::{Model, Part};
use glam::{Mat4, Quat, Vec3};

// ---------------------------------------------------------------------------- Cypresses

/// A cypress is a flame that has gone out, and stands next to one that burns: a slim body covered with dark
/// tongues, all licking upwards. `top` below 1 is where a storm has taken the rest.
pub fn cypress(name: &'static str, h: f32, wide: f32, top: f32, seed: u64) -> Model {
    let green = Vec3::new(0.030, 0.058, 0.050);
    let full = |t: f32| wide * (0.30 + 0.70 * smoothstep(0.0, 0.20, t)) * (1.0 - t.powf(2.3)).max(0.0).powf(0.85);
    let axis = |t: f32| v3((t * 3.0 + seed as f32).sin() * 0.10 * t, 0.35 + (h - 0.35) * t, (t * 2.3 + seed as f32 * 0.7).cos() * 0.08 * t);
    let part = |detail: usize| {
        let mut r = Rng::new(seed);
        let mut b = Builder::new();
        let mat = |k: f32| Mat { model: model::FOLIAGE, ..Mat::new(green * k, layer::NONE, 0.95) };
        let sway = |y: f32| snorm16((y / h).max(0.0).powf(1.5) * 0.30);
        // The body: hardly to be seen, but one must not look through it.
        let (segs, rows) = [(10u32, 9usize), (7, 6), (6, 8)][detail];
        b.with(mat(if detail == 2 { 0.86 } else { 0.34 }));
        let rim = |t: f32, j: usize| full(t) * if detail == 2 { 1.10 * (1.0 + 0.16 * if j % 2 == 0 { 1.0 } else { -1.0 }) } else { 0.86 };
        for j in 0..rows {
            let (t0, t1) = (j as f32 / rows as f32 * top, (j + 1) as f32 / rows as f32 * top);
            let mut last = [0u32; 2];
            for i in 0..=segs {
                let a = i as f32 / segs as f32 * TAU;
                let d = v3(a.cos(), 0.0, a.sin());
                b.ao = lerp(0.55, 1.0, t0);
                let ids = [(t0, j), (t1, j + 1)].map(|(t, j)| {
                    let p = axis(t) + d * rim(t, j);
                    let v = b.vert(p, (d + Vec3::Y * 0.15).normalize(), v2(0.0, 0.0));
                    b.mesh.verts[v as usize].normal[3] = sway(p.y);
                    v
                });
                if i > 0 {
                    b.quad_idx(last[0], last[1], ids[1], ids[0]);
                }
                last = ids;
            }
        }
        if detail < 2 {
            let n = [150usize, 46][detail];
            let k = [1.0f32, 1.55][detail];
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                let t = t.powf(0.92) * top;
                let a = i as f32 * 2.39996 + r.s() * 0.3;
                let d = v3(a.cos(), 0.0, a.sin());
                let len = lerp(2.0, 1.05, t) * (h / 11.0).sqrt() * r.range(0.8, 1.2);
                let out = if i % 7 == 0 { r.range(0.34, 0.52) } else { r.range(0.12, 0.30) };
                let base = axis((t - 0.05).max(0.0)) + d * full(t) * 0.74;
                b.with(mat(r.range(0.72, 1.30) * lerp(0.80, 1.18, t)));
                b.ao = lerp(0.50, 1.0, smoothstep(0.0, 0.45, t));
                tongue(&mut b, base, (Vec3::Y + d * out + r.unit3() * 0.06).normalize(), d, len, lerp(0.40, 0.24, t) * k * wide, &sway);
            }
        }
        b.ao = 1.0;
        let mut trunk = Builder::new();
        if detail < 2 {
            trunk.with(Mat::hex(0x6d5a50, layer::BARK, 0.95));
            trunk.cylinder(v3(0.0, -0.4, 0.0), v3(0.0, 0.9, 0.0), 0.22 * wide, 0.14 * wide, if detail == 0 { 8 } else { 5 }, false);
            if top < 1.0 {
                // Bare wood where the storm was.
                trunk.with(Mat::hex(0xb3a394, layer::BARK, 0.95));
                trunk.cylinder(axis(top * 0.92), axis(top) + v3(0.06, 0.95, 0.02), 0.10, 0.015, 6, false);
                trunk.cylinder(axis(top * 0.95), axis(top) + v3(-0.20, 0.45, 0.10), 0.06, 0.01, 5, false);
            }
        }
        Part { solid: trunk.finish(), leafy: b.finish() }
    };
    Model { name, lods: vec![(part(0), 40.0), (part(1), 130.0), (part(2), 1300.0)], impostor: 0.0, shell: false }
}

/// One dark tongue with a ridge down its middle.
fn tongue(b: &mut Builder, base: Vec3, dir: Vec3, out: Vec3, len: f32, w: f32, sway: &dyn Fn(f32) -> i16) {
    let side = dir.cross(out).normalize_or(Vec3::X);
    let up = side.cross(dir);
    let mut last = [0u32; 3];
    for (j, (t, k)) in [(0.0f32, 0.55f32), (0.34, 1.0), (0.70, 0.60), (1.0, 0.0)].into_iter().enumerate() {
        let p = base + dir * len * t - up * len * 0.10 * t * t;
        let ids = [(-1.0f32, 0.0f32), (0.0, 0.42), (1.0, 0.0)].map(|(s, lift)| {
            let q = p + side * s * w * k + up * lift * w * k;
            let v = b.vert(q, (up + side * s * 0.55 + Vec3::Y * 0.22).normalize(), v2(0.0, 0.0));
            b.mesh.verts[v as usize].normal[3] = sway(q.y);
            v
        });
        if j == 3 {
            b.tri(last[0], last[1], ids[1]);
            b.tri(last[1], last[2], ids[1]);
        } else if j > 0 {
            b.quad_idx(last[0], last[1], ids[1], ids[0]);
            b.quad_idx(last[1], last[2], ids[2], ids[1]);
        }
        last = ids;
    }
}

// ---------------------------------------------------------------------------- Shrubs and flowers

/// Everything that grows in the gardens: two hedges that have forgotten what they were, a rose, a salt bush.
pub fn shrubs() -> Vec<Model> {
    let dark = v3(0.020, 0.075, 0.042);
    let mut all = vec![
        foliage::shrub("wild hedge", leaf::BUSH, dark, &[(0.0, 0.55, 0.0, 0.72), (1.05, 0.62, 0.12, 0.66), (-1.05, 0.50, -0.10, 0.62), (1.95, 0.42, 0.0, 0.50), (-1.90, 0.38, 0.10, 0.46), (0.45, 1.05, 0.05, 0.44)], 150.0, 21),
        foliage::shrub("ivy", leaf::IVY, dark, &[(0.0, 0.45, 0.0, 0.60), (0.80, 0.40, 0.10, 0.50), (-0.75, 0.36, 0.05, 0.46), (0.25, 0.86, 0.0, 0.36)], 130.0, 22),
        foliage::shrub("rose bush", leaf::BUSH, dark, &[(0.0, 0.60, 0.0, 0.62), (0.55, 0.42, 0.18, 0.46), (-0.50, 0.40, 0.20, 0.44), (0.05, 1.10, -0.05, 0.42), (-0.30, 0.95, 0.12, 0.34)], 120.0, 23),
        foliage::shrub("salt bush", leaf::BIRCH, v3(0.070, 0.130, 0.070), &[(0.0, 0.26, 0.0, 0.42), (0.46, 0.20, 0.10, 0.32), (-0.42, 0.18, -0.06, 0.30)], 90.0, 24),
    ];
    let mut r = Rng::new(23);
    let mut f = Builder::new();
    for i in 0..46 {
        let a = i as f32 * 2.39996;
        let y = 1.0 - 1.35 * (i as f32 + 0.5) / 46.0;
        let s = (1.0 - y * y).max(0.0).sqrt();
        let d = v3(a.cos() * s, y, a.sin() * s);
        let c = v3(0.0, 0.70, 0.05) + d * v3(0.86, 0.80, 0.68) * r.range(0.92, 1.04);
        let k = r.range(0.045, 0.075);
        f.with(Mat { model: model::FOLIAGE, ..Mat::hex(*r.pick(&[0xf2e2d4, 0xe9b7a8, 0xf6ede0]), layer::NONE, 0.85) });
        f.blob(1, |q| c + q * v3(k, k * 0.8, k));
    }
    all[2].lods[0].0.leafy.append(&f.finish(), Mat4::IDENTITY);
    all
}

/// Thrift: pink heads on thin stalks, wherever it is salty and nobody walks.
pub fn thrift() -> Model {
    let mut b = Builder::new();
    let mut r = Rng::new(31);
    b.with(Mat { model: model::FOLIAGE, ..Mat::hex(0x5f7a48, layer::NONE, 0.9) });
    for i in 0..18 {
        let a = i as f32 * 2.4;
        let d = v3(a.cos(), 0.0, a.sin());
        b.tuft(d * 0.05, (Vec3::Y * 0.7 + d * r.range(0.4, 1.3)).normalize(), Vec3::Y, r.range(0.10, 0.17), 0.012, 0.0);
    }
    for i in 0..11 {
        let a = i as f32 * 2.1;
        let p = v3(a.cos(), 0.0, a.sin()) * r.range(0.02, 0.15);
        let top = p * 1.7 + Vec3::Y * r.range(0.16, 0.30);
        b.with(Mat { model: model::FOLIAGE, ..Mat::hex(0x7a7f52, layer::NONE, 0.9) });
        b.beam(p, top, 0.006, 0.006, Vec3::X, 0.0);
        b.with(Mat { model: model::FOLIAGE, ..Mat::hex(*r.pick(&[0xd98ca6, 0xe7a9bb, 0xc97795]), layer::NONE, 0.85) });
        b.blob(1, |d| top + d * v3(0.030, 0.024, 0.030));
    }
    for v in &mut b.mesh.verts {
        v.normal[3] = snorm16(0.35 * saturate(v.pos[1] * 3.0));
    }
    Model { name: "thrift", lods: vec![(Part { solid: Mesh::default(), leafy: b.finish() }, 42.0)], impostor: 0.0, shell: true }
}

// ---------------------------------------------------------------------------- Walls

/// What a piece of garden wall has to offer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wall {
    Whole,
    /// A gap with a wooden gate that stands open.
    Gate,
    /// Half of it lies in the grass.
    Fallen,
    /// It rises in the middle, and has a door. There is nothing behind it.
    Door,
}

/// How high the garden walls are above the ground they stand on.
pub const WALL_UP: f32 = 1.16;
pub const THICK: f32 = 0.21;

/// Stones on top of a wall, each a little different.
fn coping(b: &mut Builder, r: &mut Rng, x0: f32, x1: f32, y: impl Fn(f32) -> f32, thick: f32) {
    let n = ((x1 - x0) / 0.74).round().max(1.0) as usize;
    for i in 0..n {
        let x = |k: usize| lerp(x0, x1, k as f32 / n as f32);
        let (a, c) = (x(i), x(i + 1));
        let m = (a + c) * 0.5;
        b.with(bare(*r.pick(&[0xd9d0bf, 0xcfc6b6, 0xe0d7c6])).tint(r.range(0.93, 1.03)));
        b.at(v3(m, y(m) + 0.055, r.s() * 0.012), Quat::from_rotation_z((y(c) - y(a)).atan2(c - a) + r.s() * 0.012) * Quat::from_rotation_x(r.s() * 0.015));
        b.cube(Vec3::ZERO, v3((c - a) * 0.5 - 0.008, 0.062, thick + 0.055), 0.022);
        b.pop();
    }
}

/// Coursed stone: a slab from `x0` to `x1` whose top follows `y`.
fn courses(b: &mut Builder, x0: f32, x1: f32, y: impl Fn(f32) -> f32, thick: f32, c: u32) {
    let n = ((x1 - x0) / 1.2).ceil() as usize;
    b.with(dressed(c));
    let sheet = |b: &mut Builder, p: [Vec3; 4], nn: Vec3, s: f32| {
        let ids = p.map(|p| b.vert(p, nn, v2(p.x * s, p.y)));
        b.quad_idx(ids[0], ids[1], ids[2], ids[3]);
    };
    for i in 0..n {
        let (a, d) = (lerp(x0, x1, i as f32 / n as f32), lerp(x0, x1, (i + 1) as f32 / n as f32));
        sheet(b, [v3(a, -0.7, thick), v3(d, -0.7, thick), v3(d, y(d), thick), v3(a, y(a), thick)], Vec3::Z, 1.0);
        sheet(b, [v3(d, -0.7, -thick), v3(a, -0.7, -thick), v3(a, y(a), -thick), v3(d, y(d), -thick)], Vec3::NEG_Z, -1.0);
    }
    for (x, s) in [(x0, -1.0f32), (x1, 1.0)] {
        b.quad(v3(x, -0.7, thick * s), v3(x, -0.7, -thick * s), v3(x, y(x), -thick * s), v3(x, y(x), thick * s));
    }
}

pub fn wall(kind: Wall, seed: u64) -> Model {
    let part = |fine: bool| {
        let mut b = Builder::new();
        let mut r = Rng::new(seed);
        let wob = move |x: f32| WALL_UP + 0.030 * (x * 0.9 + seed as f32).sin();
        let stone = 0xbfb5a4;
        match kind {
            Wall::Whole => {
                courses(&mut b, 0.0, PIECE, wob, THICK, stone);
                coping(&mut b, &mut r, 0.0, PIECE, wob, THICK);
            }
            Wall::Gate => {
                let (a, c) = GATE;
                courses(&mut b, 0.0, a, wob, THICK, stone);
                courses(&mut b, c, PIECE, wob, THICK, stone);
                coping(&mut b, &mut r, 0.0, a, wob, THICK);
                coping(&mut b, &mut r, c, PIECE, wob, THICK);
                for x in [a, c] {
                    b.with(bare(0xd9d0bf));
                    b.cube(v3(x, 0.40, 0.0), v3(0.24, 1.05, 0.27), 0.03);
                    b.with(bare(0xe2d9c8));
                    b.cube(v3(x, 1.50, 0.0), v3(0.30, 0.06, 0.33), 0.025);
                    b.at(v3(x, 1.56, 0.0), Quat::IDENTITY);
                    b.lathe(&[(0.10, 0.0), (0.16, 0.08), (0.17, 0.16), (0.12, 0.26), (0.0, 0.30)], if fine { 10 } else { 6 }, false);
                    b.pop();
                }
                b.at(v3(a + 0.25, 0.0, 0.0), turn(0.95));
                gate(&mut b, 1.28);
                b.pop();
            }
            Wall::Fallen => {
                let y = move |x: f32| wob(x) * (1.0 - 0.86 * smoothstep(4.0, 6.2, x) * smoothstep(10.6, 8.6, x)) + 0.10 * (x * 5.0).sin() * smoothstep(3.6, 5.5, x) * smoothstep(11.0, 9.0, x);
                courses(&mut b, 0.0, PIECE, y, THICK, stone);
                coping(&mut b, &mut r, 0.0, 4.1, y, THICK);
                coping(&mut b, &mut r, 10.5, PIECE, y, THICK);
                for _ in 0..if fine { 26 } else { 9 } {
                    let s = r.range(0.10, 0.26);
                    b.with(bare(*r.pick(&[0xc9c0b0, 0xb5ac9f, 0xd6cdbc])));
                    b.at(v3(r.range(4.4, 10.2), s * 0.30, r.range(-0.3, 1.25)), turn(r.f() * TAU) * Quat::from_rotation_z(r.s() * 0.5));
                    b.cube(Vec3::ZERO, v3(s * 1.4, s * 0.62, s), s * 0.16);
                    b.pop();
                }
            }
            Wall::Door => {
                let up = 2.78;
                let y = move |x: f32| lerp(wob(x), up, smoothstep(3.0, 5.1, x) * smoothstep(10.9, 8.8, x));
                let (a, c) = (DOOR - 0.54, DOOR + 0.54);
                courses(&mut b, 0.0, a, y, THICK, stone);
                courses(&mut b, c, PIECE, y, THICK, stone);
                b.with(dressed(stone));
                b.cube(v3(DOOR, 2.52, 0.0), v3(0.54, 0.28, THICK), 0.0);
                coping(&mut b, &mut r, 0.0, PIECE, y, THICK);
                b.at(v3(DOOR, 0.0, 0.0), Quat::IDENTITY);
                door(&mut b, c - a, 2.20, fine);
                b.pop();
            }
        }
        Part::solid(b.finish())
    };
    Model { name: "garden wall", lods: vec![(part(true), 48.0), (part(false), 420.0)], impostor: 0.0, shell: false }
}
/// Where in a piece of wall the gate is, from one post to the other, and where the door.
pub const GATE: (f32, f32) = (5.9, 7.7);
pub const DOOR: f32 = 6.96;

/// A small gate of slats that hangs at the origin.
fn gate(b: &mut Builder, w: f32) {
    b.with(plank(0x8fa7a0));
    let n = 6;
    for i in 0..n {
        let x = 0.06 + (w - 0.12) * i as f32 / (n - 1) as f32;
        let h = 0.98 + 0.12 * (i as f32 / (n - 1) as f32 * PI).sin();
        b.cube(v3(x, h * 0.5 + 0.06, 0.0), v3(0.044, h * 0.5, 0.012), 0.004);
    }
    b.with(wood(0x7d948e));
    for y in [0.28f32, 0.86] {
        b.cube(v3(w * 0.5, y, -0.028), v3(w * 0.5, 0.040, 0.016), 0.004);
    }
    b.beam(v3(0.08, 0.28, -0.028), v3(w - 0.08, 0.86, -0.028), 0.030, 0.066, Vec3::Z, 0.004);
}

/// The door that leads nowhere, and what is kept beside it: a step, a mat, a bell.
fn door(b: &mut Builder, w: f32, h: f32, fine: bool) {
    b.with(bare(0xe2d9c8));
    for s in [-1.0f32, 1.0] {
        b.cube(v3(s * (w * 0.5 + 0.02), h * 0.5, 0.0), v3(0.11, h * 0.5, THICK + 0.05), 0.02);
    }
    b.cube(v3(0.0, h + 0.09, 0.0), v3(w * 0.5 + 0.22, 0.12, THICK + 0.07), 0.025);
    b.cube(v3(0.0, 0.02, 0.32), v3(w * 0.5 + 0.18, 0.10, 0.34), 0.025);
    b.with(plank(0x3f6f72));
    b.cube(v3(0.0, h * 0.5 + 0.05, 0.02), v3(w * 0.5 - 0.08, h * 0.5 - 0.04, 0.030), 0.006);
    if !fine {
        return;
    }
    // Four panels, a handle that has been used, a flap for letters.
    b.with(plank(0x528589));
    for (x, y, k) in [(-0.20f32, 0.66f32, 0.40f32), (0.20, 0.66, 0.40), (-0.20, 1.62, 0.36), (0.20, 1.62, 0.36)] {
        b.cube(v3(x, y, 0.054), v3(0.145, k, 0.010), 0.008);
    }
    b.with(brass(1.2));
    b.at(v3(0.36, 1.06, 0.075), Quat::from_rotation_x(PI * 0.5));
    b.lathe(&[(0.012, 0.0), (0.014, 0.03), (0.034, 0.042), (0.036, 0.064), (0.0, 0.078)], 10, false);
    b.pop();
    b.cube(v3(0.0, 1.14, 0.056), v3(0.12, 0.030, 0.008), 0.006);
    b.with(iron(1.4));
    b.tube(&[v3(-0.66, 1.52, 0.28), v3(-0.66, 1.46, 0.34), v3(-0.66, 1.24, 0.34)], &[0.010; 3], 5, 1.0, Vec3::X, false);
    b.blob(1, |d| v3(-0.66, 1.20, 0.34) + d * 0.030);
    // The mat has been shaken out, not lately.
    b.with(cloth(0x9a6f4a));
    b.at(v3(0.02, 0.128, 0.36), turn(0.06));
    b.cube(Vec3::ZERO, v3(0.36, 0.010, 0.20), 0.004);
    b.pop();
}

// ---------------------------------------------------------------------------- The dry canal

/// How wide it is between its rims, and how high these stand.
pub const CANAL: f32 = 1.70;
pub const RIM: f32 = 0.52;

/// A piece of the canal: two rims of long stones and the mud between them, cracked like an old plate. Its
/// middle line is z = 0.
pub fn canal(seed: u64, reeds: bool) -> Model {
    let part = |fine: bool| {
        let mut b = Builder::new();
        let mut r = Rng::new(seed);
        for s in [-1.0f32, 1.0] {
            let n = if fine { 9 } else { 4 };
            for i in 0..n {
                let x = |k: usize| PIECE * k as f32 / n as f32;
                let m = (x(i) + x(i + 1)) * 0.5;
                b.with(bare(*r.pick(&[0xc7beae, 0xbbb2a4, 0xd2c9b8])).tint(r.range(0.92, 1.02)));
                b.at(v3(m, RIM * 0.5 - 0.30, s * (CANAL * 0.5 + 0.19)), Quat::from_rotation_x(r.s() * 0.02));
                b.cube(Vec3::ZERO, v3((x(1) - x(0)) * 0.5 - 0.010, RIM * 0.5 + 0.30 + r.s() * 0.012, 0.19), if fine { 0.03 } else { 0.0 });
                b.pop();
            }
        }
        let h = CANAL * 0.5 + 0.02;
        b.with(Mat::hex(0x5b4b3e, layer::NONE, 0.95));
        b.quad(v3(0.0, 0.070, h), v3(PIECE, 0.070, h), v3(PIECE, 0.070, -h), v3(0.0, 0.070, -h));
        if fine {
            // Plates of dry mud.
            let (nx, nz) = (20, 3);
            for i in 0..nx {
                for j in 0..nz {
                    let c = v2((i as f32 + 0.5 + r.s() * 0.16) * PIECE / nx as f32, (j as f32 + 0.5 + r.s() * 0.14 + if i % 2 == 0 { 0.16 } else { -0.16 }) / nz as f32 * CANAL - CANAL * 0.5);
                    b.with(Mat::hex(*r.pick(&[0x8b7560, 0x7d6853, 0x978069]), layer::NONE, 0.95));
                    let turn = r.f() * TAU;
                    let p: Vec<Vec3> = (0..6).map(|k| k as f32 / 6.0 * TAU + turn).map(|a| (a, r.range(0.80, 1.05))).map(|(a, k)| v3((c.x + a.cos() * 0.31 * k).clamp(0.01, PIECE - 0.01), 0.092, (c.y - a.sin() * 0.26 * k).clamp(-h, h))).collect();
                    b.facet(&p, Vec3::Y);
                }
            }
            if reeds {
                // Here it is still a little damp.
                for i in 0..34 {
                    let p = v3(PIECE * 0.5 + r.s() * 2.6, 0.08, r.s() * CANAL * 0.38);
                    b.with(Mat { model: model::FOLIAGE, ..Mat::hex(*r.pick(&[0x7f8a4c, 0x9a9455, 0x6d7a45]), layer::NONE, 0.9) });
                    let from = b.mesh.verts.len();
                    b.tuft(p, (Vec3::Y + r.unit3() * 0.16).normalize(), r.unit3(), r.range(0.7, 1.35), 0.026, 0.05);
                    for v in &mut b.mesh.verts[from..] {
                        v.normal[3] = snorm16(0.30 * saturate(v.pos[1]));
                    }
                    if i % 4 == 0 {
                        b.with(paint(0x6a4632));
                        b.cylinder(p + Vec3::Y * 1.05, p + v3(0.02, 1.26, 0.0), 0.024, 0.022, 6, true);
                    }
                }
            }
        }
        Part::solid(b.finish())
    };
    Model { name: "dry canal", lods: vec![(part(true), 40.0), (part(false), 420.0)], impostor: 0.0, shell: false }
}

/// A flat stone bridge over it, wide enough for one and a cat.
pub fn footbridge() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(3);
    let half = CANAL * 0.5 + 0.55;
    let n = 7;
    for i in 0..n {
        let z = |k: usize| lerp(-half, half, k as f32 / n as f32);
        let m = (z(i) + z(i + 1)) * 0.5;
        let y = RIM + 0.05 + 0.24 * (1.0 - (m / half).powi(2));
        b.with(bare(*r.pick(&[0xd9d0bf, 0xcfc6b6, 0xe0d7c6])).tint(r.range(0.94, 1.02)));
        b.at(v3(0.0, y, m), Quat::from_rotation_x(0.48 * m / half));
        b.cube(Vec3::ZERO, v3(0.62, 0.075, (z(1) - z(0)) * 0.5 + 0.006), 0.022);
        b.pop();
    }
    b.finish()
}

/// It was going somewhere when the water went. Now there are flowers in it.
pub fn boat() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(8);
    // From stern to bow: half a width, and how high keel and rim lie.
    let ring = |t: f32| (0.62 * (1.0 - (t * 1.04).powi(4)).max(0.0) * lerp(0.80, 1.0, smoothstep(-1.0, -0.4, t)), 0.02 + 0.16 * t.abs().powi(3), 0.50 + 0.16 * t * t);
    let n = 12;
    for s in [-1.0f32, 1.0] {
        for i in 0..n {
            let (t0, t1) = (i as f32 / n as f32 * 1.92 - 0.96, (i + 1) as f32 / n as f32 * 1.92 - 0.96);
            for k in 0..3 {
                let at = |t: f32, k: usize| {
                    let (w, y0, y1) = ring(t);
                    let u = k as f32 / 3.0;
                    v3(t * 1.95, lerp(y0, y1, u.powf(1.3)), s * w * (u * PI * 0.5).sin().powf(0.75))
                };
                b.with(plank([0x6f8f98u32, 0x7c9ba2, 0xd9d2c0][k]));
                let q = [at(t0, k), at(t1, k), at(t1, k + 1), at(t0, k + 1)];
                if s > 0.0 { b.quad(q[0], q[1], q[2], q[3]) } else { b.quad(q[1], q[0], q[3], q[2]) }
            }
            let rim = |t: f32| {
                let (w, _, y) = ring(t);
                v3(t * 1.95, y + 0.01, s * w)
            };
            b.with(wood(0x8a6a4c));
            b.beam(rim(t0), rim(t1), 0.055, 0.045, Vec3::Y, 0.0);
        }
    }
    // Earth up to the benches.
    b.with(Mat::hex(0x4a3a30, layer::NONE, 0.95));
    let along = |i: usize| i as f32 / 10.0 * 1.84 - 0.92;
    let bed: Vec<Vec3> = (0..=10).map(along).map(|t| v3(t * 1.95, 0.42, ring(t).0 * 0.94)).chain((0..=10).rev().map(along).map(|t| v3(t * 1.95, 0.42, -ring(t).0 * 0.94))).collect();
    b.facet(&bed, Vec3::Y);
    b.with(wood(0xa98457));
    b.cube(v3(-0.55, 0.50, 0.0), v3(0.13, 0.018, 0.60), 0.005);
    for i in 0..60 {
        let t = r.range(-0.86, 0.82);
        let p = v3(t * 1.95, 0.42, r.s() * ring(t).0 * 0.80);
        b.with(Mat { model: model::FOLIAGE, ..Mat::hex(*r.pick(&[0x587a3a, 0x6a8a44, 0x4b6d3a]), layer::NONE, 0.9) });
        b.tuft(p, (Vec3::Y + r.unit3() * 0.35).normalize(), r.unit3(), r.range(0.14, 0.34), 0.026, 0.1);
        if i % 2 == 0 {
            b.with(Mat { model: model::FOLIAGE, ..Mat::hex(*r.pick(&[0xf2c94c, 0xe96f51, 0xf3ead2, 0x8f8ad0]), layer::NONE, 0.8) });
            let q = p + v3(r.s() * 0.05, r.range(0.18, 0.36), r.s() * 0.05);
            b.blob(1, |d| q + d * v3(0.042, 0.026, 0.042));
        }
    }
    b.finish()
}
