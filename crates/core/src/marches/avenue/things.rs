//! What people leave behind when they mean to come back, and the two small houses at the head of the Avenue.
//! Fronts look along +Z.

use super::lamps::{brass, iron};
use super::{bare, cloth, dressed, paint, plank, turn, v2, v3, wood};
use crate::math::*;
use crate::mesh::*;
use crate::scene::{Model, Part};
use glam::{Mat4, Quat, Vec3};

fn leafy(c: u32) -> Mat {
    Mat { model: model::FOLIAGE, ..Mat::hex(c, layer::NONE, 0.85) }
}

// ---------------------------------------------------------------------------- Seats, and a box for letters

/// A bench of slats between two iron ends. On one of them somebody has cut two letters into the top board.
pub fn bench(letters: bool) -> Mesh {
    let mut b = Builder::new();
    let w = 0.86;
    for s in [-1.0f32, 1.0] {
        let x = s * (w - 0.10);
        b.with(iron(1.15));
        b.tube(&[v3(x, 0.0, 0.27), v3(x, 0.20, 0.235), v3(x, 0.42, 0.225), v3(x, 0.445, 0.02), v3(x, 0.45, -0.17), v3(x, 0.66, -0.225), v3(x, 0.93, -0.285)], &[0.024, 0.021, 0.022, 0.022, 0.022, 0.020, 0.016], 6, 0.75, Vec3::X, true);
        b.tube(&[v3(x, 0.0, -0.30), v3(x, 0.22, -0.20), v3(x, 0.44, -0.17)], &[0.024, 0.020, 0.018], 6, 0.75, Vec3::X, true);
        // Arms that end in a curl.
        let curl: Vec<Vec3> = (0..=9).map(|k| k as f32 / 9.0).map(|t| (t * 4.4 + 0.6, 0.048 * (1.0 - t * 0.65))).map(|(a, r)| v3(x, 0.625 + a.cos() * r, 0.215 + a.sin() * r)).collect();
        b.tube(&[v3(x, 0.44, 0.215), v3(x, 0.56, 0.250), v3(x, 0.665, 0.215), v3(x, 0.685, 0.05), v3(x, 0.68, -0.21)], &[0.015, 0.015, 0.018, 0.018, 0.014], 6, 0.8, Vec3::X, false);
        b.tube(&curl, &[0.011; 10], 5, 1.0, Vec3::X, true);
    }
    let slat = |b: &mut Builder, c: Vec3, h: Vec3, tilt: f32, k: f32| {
        b.with(plank(0x9b7248).tint(k));
        b.at(c, Quat::from_rotation_x(tilt));
        b.cube(Vec3::ZERO, h, 0.007);
        b.pop();
    };
    for i in 0..5 {
        // The middle ones have been polished by coats.
        slat(&mut b, v3(0.0, 0.462 - 0.006 * (i as f32 - 2.0).abs(), 0.185 - 0.083 * i as f32), v3(w, 0.013, 0.036), 0.05, [0.92, 1.0, 1.12, 1.10, 0.96][i]);
    }
    for i in 0..3 {
        let t = i as f32 / 2.0;
        slat(&mut b, v3(0.0, lerp(0.585, 0.755, t), lerp(-0.186, -0.226, t)), v3(w, 0.034, 0.012), -0.22, [0.94, 1.0, 1.02][i]);
    }
    slat(&mut b, v3(0.0, 0.875, -0.254), v3(w + 0.02, 0.058, 0.015), -0.22, 1.06);
    if letters {
        b.at(v3(0.0, 0.875, -0.254), Quat::from_rotation_x(-0.22));
        b.at(v3(0.0, 0.0, 0.0153), Quat::IDENTITY);
        // Cut deep, and gone over again now and then. The wood around them is worn smooth and pale.
        b.with(Mat::hex(0xd0a470, layer::NONE, 0.7));
        b.facet(&(0..14).map(|k| k as f32 / 14.0 * TAU).map(|a| v3(a.cos() * 0.150 * (1.0 + 0.05 * (a * 3.0).sin()), a.sin() * 0.044, 0.0004)).collect::<Vec<_>>(), Vec3::Z);
        b.with(paint(0x3a2417));
        b.write("E. L.", 0.056, 0.0088, true);
        b.pop();
        b.pop();
    }
    b.finish()
}

/// A letter box of cast iron. Somebody's letter has not gone all the way in.
pub fn letter_box() -> Mesh {
    let mut b = Builder::new();
    let red = |k: f32| Mat { metal: 0.1, ..Mat::hex(0xc04433, layer::METAL, 0.5) }.tint(1.15 * k);
    b.with(iron(0.9));
    b.lathe(&[(0.0, 0.0), (0.265, 0.0), (0.265, 0.14), (0.235, 0.17)], 20, true);
    b.with(red(1.0));
    b.lathe(&[(0.225, 0.16), (0.225, 1.16)], 20, true);
    b.with(red(1.12));
    b.lathe(&[(0.225, 1.15), (0.262, 1.17), (0.272, 1.205), (0.262, 1.235), (0.215, 1.285), (0.120, 1.335), (0.0, 1.350)], 20, false);
    b.lathe(&[(0.226, 0.235), (0.238, 0.245), (0.238, 0.262), (0.226, 0.272)], 20, false);
    // Slot, door, and the plate that says when it is emptied. It has been filled in, and rubbed out.
    b.with(paint(0x120d10));
    b.cube(v3(0.0, 1.065, 0.221), v3(0.105, 0.015, 0.010), 0.002);
    b.with(red(1.2));
    b.cube(v3(0.0, 1.092, 0.232), v3(0.125, 0.010, 0.020), 0.004);
    b.with(red(0.80));
    for (x0, x1, y0, y1) in [(-0.13f32, -0.125f32, 0.36f32, 0.86f32), (0.125, 0.13, 0.36, 0.86), (-0.13, 0.13, 0.355, 0.360), (-0.13, 0.13, 0.86, 0.865)] {
        b.cube(v3((x0 + x1) * 0.5, (y0 + y1) * 0.5, 0.214), v3((x1 - x0) * 0.5, (y1 - y0) * 0.5, 0.012), 0.0);
    }
    b.with(Mat::hex(0xf3ead6, layer::NONE, 0.5));
    b.cube(v3(0.0, 0.955, 0.218), v3(0.082, 0.058, 0.008), 0.004);
    b.with(paint(0x3b3640));
    for i in 0..3 {
        b.cube(v3(-0.012 * i as f32, 0.982 - i as f32 * 0.026, 0.2265), v3(0.058 - 0.012 * i as f32, 0.0035, 0.001), 0.0);
    }
    b.with(brass(1.1));
    b.blob(1, |d| v3(0.095, 0.62, 0.218) + d * 0.016);
    b.with(Mat::hex(0xf6efdf, layer::NONE, 0.8));
    b.at(v3(0.030, 1.068, 0.262), Quat::from_rotation_x(0.16) * Quat::from_rotation_z(0.10));
    b.cube(Vec3::ZERO, v3(0.064, 0.0022, 0.055), 0.0);
    b.pop();
    b.finish()
}

/// A chair from a kitchen.
pub fn chair() -> Mesh {
    let mut b = Builder::new();
    b.with(plank(0xd6c088));
    b.cube(v3(0.0, 0.45, 0.0), v3(0.20, 0.017, 0.20), 0.008);
    for x in [-1.0f32, 1.0] {
        b.cylinder(v3(x * 0.185, 0.0, 0.185), v3(x * 0.165, 0.44, 0.165), 0.015, 0.019, 7, false);
        b.tube(&[v3(x * 0.185, 0.0, -0.20), v3(x * 0.170, 0.45, -0.17), v3(x * 0.175, 0.95, -0.25)], &[0.016, 0.019, 0.013], 7, 1.0, Vec3::X, true);
        b.cylinder(v3(x * 0.172, 0.22, 0.175), v3(x * 0.176, 0.22, -0.185), 0.010, 0.010, 5, false);
    }
    b.cube(v3(0.0, 0.88, -0.238), v3(0.185, 0.050, 0.011), 0.008);
    for i in 0..4 {
        let x = -0.105 + 0.07 * i as f32;
        b.cylinder(v3(x, 0.46, -0.175), v3(x, 0.84, -0.232), 0.0075, 0.0075, 5, false);
    }
    // A cushion, embroidered by somebody who counts.
    b.with(cloth(0xa9483e));
    b.blob(2, |d| v3(0.0, 0.487, 0.01) + d.signum() * d.abs().powf(0.55) * v3(0.170, 0.024, 0.165));
    b.finish()
}

// ---------------------------------------------------------------------------- Left behind

/// Two woollen gloves on top of a wall, laid down by somebody who needed both hands for a moment. The origin
/// is the stone they lie on.
pub fn gloves() -> Mesh {
    let mut b = Builder::new();
    for (x, z, a, flip) in [(-0.075f32, 0.015f32, 0.35f32, 1.0f32), (0.070, -0.010, -0.18, -1.0)] {
        b.at(v3(x, 0.018, z), turn(a));
        let wool = |k: f32| cloth(0x7e8aa6).tint(k);
        b.with(wool(1.0));
        b.blob(2, |d| d.signum() * d.abs().powf(0.75) * v3(0.044, 0.015, 0.052));
        for i in 0..4 {
            let x = (i as f32 - 1.5) * 0.0215;
            let l = [0.054f32, 0.066, 0.064, 0.048][i];
            b.with(wool(0.94 + 0.05 * (i % 2) as f32));
            b.tube(&[v3(x, 0.002, 0.040), v3(x * 1.16, 0.004, 0.040 + l * 0.6), v3(x * 1.24, -0.002, 0.040 + l)], &[0.0120, 0.0115, 0.0085], 6, 0.85, Vec3::Y, true);
        }
        b.tube(&[v3(flip * 0.036, 0.0, -0.012), v3(flip * 0.062, 0.002, 0.016), v3(flip * 0.066, -0.002, 0.040)], &[0.0135, 0.0120, 0.0085], 6, 0.85, Vec3::Y, true);
        // The cuffs have been knitted on again in what was left.
        for (k, c) in [(0usize, 0xc0584a), (1, 0xe9dcc2), (2, 0xc0584a)] {
            b.with(cloth(c));
            b.at(v3(0.0, 0.0, -0.052 - 0.014 * k as f32), Quat::IDENTITY);
            b.cube(Vec3::ZERO, v3(0.038, 0.0135, 0.0075), 0.004);
            b.pop();
        }
        b.pop();
    }
    b.finish()
}

/// A saucer. It is empty, but it has been washed.
pub fn saucer() -> Mesh {
    let mut b = Builder::new();
    b.with(Mat::hex(0xf5efe2, layer::NONE, 0.35));
    b.lathe(&[(0.0, 0.0), (0.045, 0.0), (0.050, 0.006), (0.088, 0.026), (0.092, 0.029)], 18, false);
    b.lathe(&[(0.092, 0.029), (0.086, 0.028), (0.048, 0.010), (0.0, 0.009)], 18, false);
    b.with(Mat::hex(0x5b7fb0, layer::NONE, 0.35));
    b.lathe(&[(0.0835, 0.0278), (0.0760, 0.0246)], 18, false);
    b.finish()
}

/// Somebody has put these out for whoever comes home wet: two umbrellas in a pot, one long, one short.
pub fn umbrellas() -> Mesh {
    let mut b = Builder::new();
    b.with(bare(0x8c6f58));
    b.lathe(&[(0.0, 0.0), (0.115, 0.0), (0.135, 0.08), (0.140, 0.42), (0.150, 0.46), (0.138, 0.47), (0.0, 0.44)], 14, false);
    for (x, z, tip, h, c) in [(-0.045f32, 0.02f32, 0.10f32, 0.98f32, 0x35405e), (0.050, -0.01, -0.12, 0.74, 0xb84a42)] {
        b.at(v3(x, 0.05, z), Quat::from_rotation_z(tip) * Quat::from_rotation_x(-0.06));
        b.with(cloth(c));
        b.lathe(&[(0.012, 0.0), (0.026, 0.16), (0.036, h * 0.62), (0.026, h * 0.80), (0.012, h * 0.84)], 8, true);
        b.with(wood(0xb98a56));
        let crook: Vec<Vec3> = (0..=8).map(|k| k as f32 / 8.0 * PI).map(|a| v3(0.045 - a.cos() * 0.045, h + a.sin() * 0.045, 0.0)).collect();
        b.cylinder(v3(0.0, h * 0.82, 0.0), v3(0.0, h, 0.0), 0.009, 0.010, 6, false);
        b.tube(&crook, &[0.0105; 9], 6, 1.0, Vec3::Z, true);
        b.pop();
    }
    b.finish()
}

/// Shoes beside a door: a pair one could sleep in, and a small one next to it.
pub fn shoes() -> Mesh {
    let mut b = Builder::new();
    for (x, s, c) in [(-0.62f32, 2.15f32, 0x5a4030), (-0.24, 2.15, 0x5a4030), (0.16, 0.86, 0x7a3f3a), (0.30, 0.86, 0x7a3f3a)] {
        b.push(Mat4::from_scale_rotation_translation(Vec3::splat(s), turn(x * 0.25), v3(x, 0.0, 0.04)));
        b.with(paint(0x2a211e));
        b.blob(2, |d| v3(0.0, 0.012, 0.03) + d * v3(0.046, 0.012, 0.138));
        b.with(Mat::hex(c, layer::LEATHER, 0.7).tint(1.3));
        b.blob(2, |d| v3(0.0, 0.040, 0.075) + d * v3(0.043, 0.034, 0.080));
        b.lathe(&[(0.036, 0.02), (0.040, 0.06), (0.042, 0.13), (0.045, 0.15)], 10, false);
        b.with(paint(0x120d0c));
        b.at(Vec3::Y * 0.142, Quat::IDENTITY);
        b.disc(0.0, 0.041, 10, true);
        b.pop();
        b.pop();
    }
    b.finish()
}

/// A table laid for two, under whatever grows over it now.
pub fn table() -> Mesh {
    let mut b = Builder::new();
    b.with(iron(1.4));
    b.lathe(&[(0.0, 0.0), (0.20, 0.0), (0.16, 0.03), (0.035, 0.07), (0.028, 0.66), (0.08, 0.70)], 12, false);
    b.with(Mat::hex(0xe9e0cc, layer::CLOTH, 0.9).tint(1.15));
    b.lathe(&[(0.40, 0.56), (0.405, 0.700), (0.385, 0.722), (0.0, 0.724)], 24, false);
    let china = Mat::hex(0xf6f1e4, layer::NONE, 0.35);
    for (a, c) in [(0.6f32, 0x5b7fb0u32), (0.6 + PI, 0xb84a42)] {
        b.at(v3(a.sin() * 0.22, 0.724, a.cos() * 0.22), Quat::IDENTITY);
        b.with(china);
        b.lathe(&[(0.0, 0.004), (0.070, 0.010), (0.078, 0.016), (0.0, 0.012)], 14, false);
        b.lathe(&[(0.022, 0.014), (0.040, 0.034), (0.046, 0.070), (0.043, 0.070), (0.036, 0.034), (0.0, 0.026)], 14, false);
        b.with(Mat::hex(c, layer::NONE, 0.35));
        b.lathe(&[(0.0425, 0.050), (0.0465, 0.058)], 14, true);
        b.pop();
    }
    b.with(Mat::hex(0x8fb5b0, layer::NONE, 0.35));
    b.at(v3(0.02, 0.724, -0.02), Quat::IDENTITY);
    b.lathe(&[(0.0, 0.0), (0.050, 0.0), (0.074, 0.05), (0.066, 0.10), (0.030, 0.125), (0.034, 0.150), (0.0, 0.155)], 14, false);
    b.tube(&[v3(0.066, 0.05, 0.0), v3(0.110, 0.075, 0.0), v3(0.125, 0.118, 0.0)], &[0.013, 0.009, 0.007], 6, 1.0, Vec3::Z, true);
    b.pop();
    b.finish()
}

/// Three hives of straw on a plank. They are still in business.
pub fn hives() -> Mesh {
    let mut b = Builder::new();
    b.with(plank(0x8a6c4e));
    b.cube(v3(0.0, 0.34, 0.0), v3(1.15, 0.03, 0.26), 0.008);
    for x in [-0.95f32, 0.95] {
        b.with(bare(0xb5ac9f));
        b.cube(v3(x, 0.15, 0.0), v3(0.14, 0.17, 0.20), 0.03);
    }
    for (i, x) in [-0.72f32, 0.02, 0.74].into_iter().enumerate() {
        let s = [1.0f32, 0.90, 1.05][i];
        b.at(v3(x, 0.37, 0.0), Quat::IDENTITY);
        for k in 0..7 {
            let t = |k: usize| k as f32 / 7.0;
            let r = |t: f32| 0.235 * s * (1.0 - t.powf(2.6)).max(0.0).powf(0.55) + 0.012;
            let y = |t: f32| 0.44 * s * t;
            let m = (t(k) + t(k + 1)) * 0.5;
            b.with(Mat::hex(if k % 2 == 0 { 0xd2a95c } else { 0xc3974a }, layer::CLOTH, 0.95).tint(1.15));
            b.lathe(&[(r(t(k)), y(t(k))), (r(m) + 0.016, y(m)), (r(t(k + 1)), y(t(k + 1)))], 14, false);
        }
        b.with(paint(0x1a120e));
        b.cube(v3(0.0, 0.045, 0.232 * s), v3(0.040, 0.026, 0.012), 0.006);
        b.pop();
    }
    b.finish()
}

/// Washing on a line between two poles: it has been out in many a rain.
pub fn washing() -> Model {
    let mut b = Builder::new();
    b.with(wood(0x8a6a4c));
    for x in [-2.3f32, 2.3] {
        b.cylinder(v3(x, -0.4, 0.0), v3(x * 1.02, 2.05, 0.0), 0.045, 0.036, 7, true);
    }
    let sag = |x: f32| 1.98 - 0.22 * (1.0 - (x / 2.3).powi(2));
    b.with(paint(0xcfc2a4));
    let line: Vec<Vec3> = (0..=10).map(|i| i as f32 / 10.0 * 4.6 - 2.3).map(|x| v3(x, sag(x), 0.0)).collect();
    b.tube(&line, &[0.006; 11], 4, 1.0, Vec3::Z, false);
    let mut c = Builder::new();
    for (x0, w, h, col, legs) in [(-1.75f32, 1.15f32, 1.28f32, 0xf1ead9u32, false), (-0.35, 0.62, 0.95, 0xa9bed0, false), (0.55, 0.36, 0.62, 0xd9b0a4, true), (1.15, 0.60, 0.80, 0xf3ecdc, false)] {
        let (nx, ny) = (6, 6);
        c.with(Mat { model: model::FOLIAGE, ..cloth(col) });
        let mut ids = vec![];
        for j in 0..=ny {
            for i in 0..=nx {
                let (u, v) = (i as f32 / nx as f32, j as f32 / ny as f32);
                let x = x0 + w * u;
                let fold = 0.055 * ((u * 9.0 + x0).sin() + 0.5 * (u * 17.0).sin()) * v;
                let split = if legs && v > 0.45 { ((u - 0.5) * 6.0).clamp(-1.0, 1.0) * 0.06 } else { 0.0 };
                let id = c.vert(v3(x + split, sag(x) - h * v, fold), v3(-(u * 9.0 + x0).cos() * 0.5, 0.1, 1.0).normalize(), v2(x, v * h));
                c.mesh.verts[id as usize].normal[3] = snorm16(0.55 * v * v);
                ids.push(id);
            }
        }
        for j in 0..ny {
            for i in 0..nx {
                let k = |i: usize, j: usize| ids[j * (nx + 1) + i];
                c.quad_idx(k(i, j + 1), k(i + 1, j + 1), k(i + 1, j), k(i, j));
            }
        }
        for u in [0.08f32, 0.92] {
            let x = x0 + w * u;
            b.with(wood(0xc9a26a));
            b.cube(v3(x, sag(x) + 0.01, 0.0), v3(0.009, 0.036, 0.012), 0.002);
        }
    }
    Model { name: "washing line", lods: vec![(Part { solid: b.finish(), leafy: c.finish() }, 160.0)], impostor: 0.0, shell: false }
}

// ---------------------------------------------------------------------------- Two small houses

/// A lodge at the head of the Avenue: one room, one window, a roof like a hat. `home` is the one where
/// somebody has watered the flowers; the other one is full of lamps. The door is in front.
pub fn lodge(home: bool) -> Model {
    let part = |fine: bool| {
        let mut b = Builder::new();
        let (h, w) = (2.62f32, 1.78f32);
        b.with(bare(0xc9c0b0));
        b.cube(v3(0.0, -0.15, 0.0), v3(w + 0.10, 0.45, w + 0.10), 0.03);
        // Limewash over old stone, stone again at the corners.
        b.with(Mat::hex(if home { 0xf1e6d2 } else { 0xe3dccf }, layer::PLASTER, 0.92));
        b.cube(v3(0.0, h * 0.5 + 0.2, 0.0), v3(w, h * 0.5, w), 0.0);
        if fine {
            for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                for i in 0..6 {
                    let (a, c) = if i % 2 == 0 { (0.24, 0.15) } else { (0.15, 0.24) };
                    b.with(bare(if i % 3 == 0 { 0xd2c9b8 } else { 0xc4bbab }));
                    b.cube(v3(x * (w + 0.025 - a), 0.50 + i as f32 * 0.40, z * (w + 0.025 - c)), v3(a, 0.188, c), 0.012);
                }
            }
        }
        b.with(bare(0xd9d0bf));
        b.cube(v3(0.0, h + 0.24, 0.0), v3(w + 0.13, 0.07, w + 0.13), 0.03);
        roof(&mut b, w + 0.46, h + 0.28, 1.95, if home { 0x4a5a74 } else { 0x4d5564 }, fine);
        b.with(dressed(0xb5aa9a));
        b.cube(v3(-0.95, h + 1.35, -0.75), v3(0.24, 0.85, 0.20), 0.02);
        b.with(bare(0xc9c0b0));
        b.cube(v3(-0.95, h + 2.24, -0.75), v3(0.30, 0.06, 0.26), 0.02);
        b.at(v3(if home { 0.62 } else { -0.55 }, 0.24, w), Quat::IDENTITY);
        let colour = if home { 0x3f6f72 } else { 0x5a6070 };
        b.with(bare(0xd9d0bf));
        b.cube(v3(0.0, -0.10, 0.34), v3(0.66, 0.10, 0.36), 0.025);
        b.with(plank(colour));
        b.cube(v3(0.0, 1.0, 0.02), v3(0.43, 1.0, 0.035), 0.006);
        b.with(bare(0xded5c4));
        for s in [-1.0f32, 1.0] {
            b.cube(v3(s * 0.51, 1.0, 0.03), v3(0.085, 1.03, 0.07), 0.015);
        }
        b.cube(v3(0.0, 2.11, 0.04), v3(0.66, 0.095, 0.10), 0.02);
        if fine {
            b.with(plank(colour).tint(1.35));
            for (x, y, k) in [(-0.19f32, 0.52f32, 0.34f32), (0.19, 0.52, 0.34), (-0.19, 1.45, 0.36), (0.19, 1.45, 0.36)] {
                b.cube(v3(x, y, 0.058), v3(0.135, k, 0.010), 0.008);
            }
            b.with(brass(1.2));
            b.blob(1, |d| v3(0.34, 0.98, 0.080) + d * 0.032);
        }
        b.pop();
        // Windows: beside the door, and on both sides.
        for (yaw, x) in [(0.0f32, if home { -0.72f32 } else { 0.85 }), (PI * 0.5, 0.0), (-PI * 0.5, 0.0)] {
            b.at(Vec3::ZERO, turn(yaw));
            b.at(v3(x, 1.62, w), Quat::IDENTITY);
            window(&mut b, home, fine);
            b.pop();
            b.pop();
        }
        Part::solid(b.finish())
    };
    Model { name: "lodge", lods: vec![(part(true), 70.0), (part(false), 700.0)], impostor: 0.0, shell: false }
}

fn window(b: &mut Builder, home: bool, fine: bool) {
    let (w, h) = (0.40, 0.50);
    b.with(Mat { emissive: if home { 5.5 } else { 0.0 }, ..Mat::hex(if home { 0xffc06a } else { 0x4c5a74 }, layer::PANE, 0.2) });
    b.quad(v3(-w, -h, 0.014), v3(w, -h, 0.014), v3(w, h, 0.014), v3(-w, h, 0.014));
    b.with(bare(0xded5c4));
    for s in [-1.0f32, 1.0] {
        b.cube(v3(s * (w + 0.055), 0.0, 0.03), v3(0.055, h + 0.09, 0.06), 0.012);
        b.cube(v3(0.0, s * (h + 0.055), 0.04 - 0.01 * s), v3(w + 0.12, 0.055, 0.08 - 0.02 * s), 0.012);
    }
    if !fine {
        return;
    }
    b.with(plank(0xf0e7d6));
    b.cube(v3(0.0, 0.0, 0.024), v3(0.018, h, 0.012), 0.0);
    b.cube(v3(0.0, 0.08, 0.024), v3(w, 0.016, 0.012), 0.0);
    if home {
        // Curtains, drawn back so that the lamp on the sill can be seen from outside.
        for s in [-1.0f32, 1.0] {
            b.with(Mat { emissive: 0.8, ..Mat::hex(0xd98a5c, layer::LAMP, 0.9) });
            let p = [v3(s * w, h, 0.018), v3(s * w * 0.12, h, 0.018), v3(s * w * 0.42, h * 0.2, 0.018), v3(s * w * 0.72, -h * 0.30, 0.018), v3(s * w * 0.68, -h, 0.018), v3(s * w, -h, 0.018)];
            for k in 1..p.len() - 1 {
                if s < 0.0 { b.tri3(p[0], p[k + 1], p[k]) } else { b.tri3(p[0], p[k], p[k + 1]) }
            }
        }
        // And a box of flowers that somebody waters.
        b.with(wood(0x8f6a48));
        b.cube(v3(0.0, -h - 0.17, 0.17), v3(w + 0.05, 0.085, 0.095), 0.01);
        let mut r = Rng::new(44);
        for i in 0..26 {
            let p = v3(r.s() * w, -h - 0.09, 0.17 + r.s() * 0.06);
            b.with(leafy(*r.pick(&[0x4f7a3a, 0x3f6a34])));
            b.tuft(p, (Vec3::Y + r.unit3() * 0.8 + Vec3::Z * 0.4).normalize(), Vec3::Z, r.range(0.10, 0.20), 0.026, 0.2);
            if i % 2 == 0 {
                b.with(leafy(*r.pick(&[0xe0604c, 0xf08a72, 0xf6e2d0])));
                let q = p + v3(r.s() * 0.04, r.range(0.10, 0.20), r.range(0.0, 0.08));
                b.blob(1, |d| q + d * 0.034);
            }
        }
    } else {
        // Shutters. One of them has been open since the hinge broke.
        for (s, a) in [(-1.0f32, 0.10f32), (1.0, 0.34)] {
            b.at(v3(s * (w + 0.10), 0.0, 0.07), turn(-s * a));
            b.with(plank(0x5a6070));
            b.cube(v3(s * 0.20, 0.0, 0.0), v3(0.19, h + 0.02, 0.016), 0.006);
            b.with(plank(0x747b8c));
            for y in [-0.30f32, 0.30] {
                b.cube(v3(s * 0.20, y, 0.022), v3(0.18, 0.032, 0.010), 0.004);
            }
            b.pop();
        }
    }
}

/// Four hollow slopes under a small finial, like the hats of the lamps.
fn roof(b: &mut Builder, w: f32, y: f32, rise: f32, c: u32, fine: bool) {
    let n = if fine { 6 } else { 3 };
    let at = |t: f32| (w * (1.0 - t).powf(1.35), y + rise * t);
    let long = (w * w + rise * rise).sqrt();
    for k in 0..4 {
        b.at(Vec3::ZERO, turn(k as f32 * PI * 0.5));
        for i in 0..n {
            let ((r0, y0), (r1, y1)) = (at(i as f32 / n as f32), at((i + 1) as f32 / n as f32));
            let nn = v3(0.0, r0 - r1, y1 - y0).normalize();
            let (u0, u1) = (i as f32 / n as f32 * long, (i + 1) as f32 / n as f32 * long);
            b.with(Mat::hex(c, layer::ROOF, 0.82).tint(1.6));
            let ids = [(v3(-r0, y0, r0), v2(-r0, u0)), (v3(r0, y0, r0), v2(r0, u0)), (v3(r1, y1, r1), v2(r1, u1)), (v3(-r1, y1, r1), v2(-r1, u1))].map(|(p, uv)| b.vert(p, nn, uv));
            b.quad_idx(ids[0], ids[1], ids[2], ids[3]);
            if fine {
                b.with(Mat::hex(c, layer::NONE, 0.8).tint(1.15));
                b.beam(v3(r0, y0 + 0.02, r0), v3(r1, y1 + 0.02, r1), 0.12, 0.07, Vec3::Y, 0.012);
            }
        }
        // The soffit, and a board along the eaves.
        b.with(wood(0x6b5444));
        b.beam(v3(-w, y - 0.02, w), v3(w, y - 0.02, w), 0.05, 0.12, Vec3::Y, 0.008);
        b.quad(v3(-w, y - 0.06, w), v3(-w + 0.5, y - 0.06, w - 0.5), v3(w - 0.5, y - 0.06, w - 0.5), v3(w, y - 0.06, w));
        b.pop();
    }
    b.with(iron(1.2));
    b.at(v3(0.0, y + rise - 0.10, 0.0), Quat::IDENTITY);
    b.lathe(&[(0.10, 0.0), (0.13, 0.10), (0.05, 0.18), (0.035, 0.42), (0.075, 0.50), (0.075, 0.58), (0.0, 0.70)], if fine { 10 } else { 5 }, false);
    b.pop();
}

/// What has collected beside the lodge that is full of lamps: cans of oil, heads without a post, panes.
pub fn workshop() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(19);
    b.with(plank(0x9a7650));
    b.cube(v3(0.0, 0.80, 0.0), v3(0.95, 0.035, 0.32), 0.01);
    b.with(wood(0x7d5f42));
    for (x, z) in [(-0.82f32, -0.24f32), (0.82, -0.24), (-0.82, 0.24), (0.82, 0.24)] {
        b.cube(v3(x, 0.38, z), v3(0.045, 0.40, 0.045), 0.008);
    }
    for (x, z, y, s) in [(-0.40f32, 0.0f32, 0.84f32, 1.0f32), (1.45, 0.05, 0.0, 1.05)] {
        b.at(v3(x, y, z), turn(x));
        b.with(iron(1.3));
        let c = |k: u32, r: f32, y: f32| v3((k as f32 / 6.0 * TAU).sin() * r, y, (k as f32 / 6.0 * TAU).cos() * r) * s;
        for i in 0..6 {
            b.beam(c(i, 0.185, 0.03), c(i, 0.315, 0.74), 0.026, 0.026, Vec3::X, 0.0);
            b.beam(c(i, 0.315, 0.73), c(i + 1, 0.315, 0.73), 0.026, 0.026, Vec3::Y, 0.0);
            b.beam(c(i, 0.19, 0.03), c(i + 1, 0.19, 0.03), 0.026, 0.026, Vec3::Y, 0.0);
        }
        b.pop();
    }
    for i in 0..5 {
        b.with(Mat::hex(0x7f97b0, layer::PANE, 0.2));
        b.at(v3(0.38 + i as f32 * 0.035, 1.02, -0.10), Quat::from_rotation_z(-0.16) * turn(PI * 0.5));
        b.cube(Vec3::ZERO, v3(0.13, 0.19, 0.003), 0.0);
        b.pop();
    }
    for (x, z, h, c) in [(-1.25f32, 0.10f32, 0.42f32, 0x8f9a5a), (-1.52, -0.12, 0.42, 0xa8544a), (-1.36, -0.40, 0.55, 0x5f7a8a)] {
        b.at(v3(x, 0.0, z), turn(r.f() * TAU));
        b.with(Mat { metal: 0.2, ..Mat::hex(c, layer::METAL, 0.5) }.tint(1.2));
        b.lathe(&[(0.0, 0.0), (0.13, 0.0), (0.13, h * 0.72), (0.045, h * 0.92), (0.045, h)], 12, true);
        b.with(iron(1.5));
        b.tube(&[v3(0.12, h * 0.25, 0.0), v3(0.22, h * 0.6, 0.0), v3(0.30, h * 1.02, 0.0)], &[0.018, 0.013, 0.010], 6, 1.0, Vec3::Z, true);
        b.pop();
    }
    b.finish()
}
