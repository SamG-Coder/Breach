//! What stands about in the flat, and what one can buy for it. Everything has its feet at the origin
//! and its front at +Z, unless it says otherwise; what hangs has its nail there.

use super::stuff::*;
use crate::math::*;
use crate::mesh::*;
use crate::sets::pen;
use glam::{Quat, Vec2, Vec3};

// ---------------------------------------------------------------- The bed

/// More blanket than bed. The head is at −X, the wall behind it at −Z; it is 2.24 long and 1.06 deep.
pub fn bed() -> Mesh {
    let mut b = Builder::new();
    b.with(wood(0x8a5f3f));
    b.cube(v(0.0, 0.20, 0.0), v(1.12, 0.055, 0.53), 0.012);
    for x in [-1.03f32, 0.0, 1.03] {
        for z in [-0.45f32, 0.45] {
            b.cube(v(x, 0.075, z), v(0.035, 0.075, 0.035), 0.006);
        }
    }
    b.cube(v(-1.10, 0.42, 0.0), v(0.022, 0.24, 0.53), 0.010);
    // The mattress and its sheet.
    b.with(cloth(0xe9e2d2)).cube(v(0.01, 0.325, 0.0), v(1.07, 0.085, 0.515), 0.040);
    // Pillows against the headboard.
    for (at, half, turn, c, seed) in [
        (v(-0.80, 0.500, 0.13), v(0.23, 0.085, 0.33), Quat::from_rotation_z(-0.30) * yaw(0.10), 0xf1ead9u32, 3u32),
        (v(-0.72, 0.545, -0.26), v(0.21, 0.080, 0.30), Quat::from_rotation_z(-0.52) * yaw(-0.16), 0xdfe3da, 4),
        (v(-0.50, 0.560, -0.16), v(0.165, 0.070, 0.165), Quat::from_rotation_z(-0.80) * yaw(0.35), 0xd3a24c, 5),
    ] {
        b.at(at, turn);
        b.with(cloth(c));
        pillow(&mut b, half, seed);
        b.pop();
    }
    // The duvet, thrown back once and left that way.
    let over = [w(-0.50, 0.425), w(-0.30, 0.430), w(0.10, 0.430), w(0.40, 0.425), w(0.535, 0.395), w(0.565, 0.29), w(0.570, 0.17)];
    let soft = |u: f32, s: f32| {
        let edge = smoothstep(0.0, 0.10, u) * smoothstep(0.0, 0.06, s);
        let wave = 0.030 * noise2(u * 5.0 + 0.8 * s, s * 3.1, 11) + 0.018 * noise2(u * 11.0, s * 6.0 + u * 3.0, 12);
        (0.052 + wave) * (0.30 + 0.70 * edge)
    };
    let p = laid(&over, (-0.42, 1.06), 44, 26, &soft);
    net(&mut b, &p, &|_| v(0.0, 1.0, 0.5), false, &|_, _| cloth(0xf3eee1));
    // Where it is folded over one sees the other side.
    let fold = [w(-0.50, 0.470), w(-0.20, 0.478), w(0.20, 0.478), w(0.43, 0.470), w(0.575, 0.430), w(0.610, 0.31), w(0.612, 0.21)];
    let p = laid(&fold, (-0.46, -0.10), 14, 24, &|u, s| {
        (0.012 + 0.040 * (u * PI).sin().max(0.0).powf(0.6) + 0.016 * noise2(u * 3.0, s * 5.0, 13)) * smoothstep(0.0, 0.05, s)
    });
    net(&mut b, &p, &|_| v(0.0, 1.0, 0.5), false, &|_, _| cloth(0x9fb7b0));
    // Somebody's grandmother has made this: squares inside of squares.
    let quilt = [w(-0.50, 0.475), w(-0.20, 0.482), w(0.20, 0.482), w(0.42, 0.476), w(0.585, 0.438), w(0.622, 0.31), w(0.626, 0.11)];
    let (nx, ns, per) = (30usize, 40usize, 5usize);
    let p = laid(&quilt, (0.18, 1.10), nx, ns, &|u, s| {
        0.030 + 0.030 * noise2(u * 3.4 + 7.0, s * 3.0, 21) + 0.014 * noise2(u * 8.0, s * 9.0, 22) - 0.022 * smoothstep(0.92, 1.0, u.max(s)) - 0.020 * smoothstep(0.08, 0.0, u.min(s))
    });
    net(&mut b, &p, &|_| v(0.0, 1.0, 0.5), false, &|i, j| {
        let (sx, sy) = (i / per, j / per);
        let (cx, cy) = ((i % per) as i32 - 2, (j % per) as i32 - 2);
        let pick = |k: i32| TASTE[(hash01(sx as i32, sy as i32, 40 + k as u32) * 8.99) as usize];
        cloth(match cx.abs().max(cy.abs()) {
            2 => 0x3d4d6e,
            1 => pick(0),
            _ => if hash01(sx as i32, sy as i32, 43) < 0.5 { 0xefe4cc } else { pick(1) },
        })
    });
    // Slippers, one of them where it fell, and a box that has not been unpacked since the move.
    for (x, z, a) in [(-0.38f32, 0.86f32, 0.25f32), (-0.20, 0.80, -0.35)] {
        b.at(v(x, 0.0, z), yaw(a));
        b.with(paint(0x7d6a58)).cube(v(0.0, 0.012, 0.0), v(0.045, 0.012, 0.125), 0.010);
        b.with(cloth(0xb5563a));
        b.blob(2, |d| v(d.x * 0.050, 0.020 + (d.y.max(-0.1)) * 0.050, 0.055 + d.z * 0.072));
        b.pop();
    }
    b.with(paint(CARD)).cube(v(0.55, 0.075, 0.18), v(0.30, 0.070, 0.26), 0.004);
    b.with(paint(0xe6d6a8)).cube(v(0.55, 0.075, 0.18), v(0.035, 0.0715, 0.262), 0.0);
    b.finish()
}

// ---------------------------------------------------------------- The table that is also the wardrobe

/// The wall is at −Z. 1.62 long, 0.70 deep, with a rail over the left half.
pub fn table() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(5);
    let top = 0.755;
    for i in 0..5 {
        b.with(wood([0xa8744a, 0x9f6c43, 0xb07c50][i % 3])).cube(v(0.0, top - 0.017, -0.28 + 0.14 * i as f32), v(0.81, 0.017, 0.0685), 0.004);
    }
    b.with(wood(0x7c5236));
    b.cube(v(0.0, top - 0.075, 0.28), v(0.72, 0.040, 0.012), 0.003);
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * 0.72, top - 0.075, 0.0), v(0.012, 0.040, 0.28), 0.003);
        for z in [-0.28f32, 0.28] {
            b.beam(v(s * 0.70, 0.0, z * 1.03), v(s * 0.72, top - 0.034, z), 0.050, 0.050, Vec3::Z, 0.008);
        }
    }
    // The rail, made of plumbing.
    b.with(steel(0x7d838d));
    rod(&mut b, &[v(-0.76, top, -0.24), v(-0.76, 1.86, -0.24), v(-0.74, 1.90, -0.24), v(0.16, 1.90, -0.24), v(0.18, 1.86, -0.24), v(0.18, top, -0.24)], 0.013);
    for x in [-0.76f32, 0.18] {
        b.cylinder(v(x, top, -0.24), v(x, top + 0.014, -0.24), 0.042, 0.042, 14, true);
    }
    // Shirts and jackets, seen from the side as they hang.
    for (i, c) in [0x3d4d6eu32, 0xefe4cc, 0xb5563a, 0x8ea58a, 0xd3a24c, 0x6a5862, 0x3f6f73].into_iter().enumerate() {
        let x = -0.655 + 0.112 * i as f32 + r.s() * 0.014;
        b.at(v(x, 1.90, -0.045), yaw(r.s() * 0.16));
        hanging(&mut b, &mut r, c, i);
        b.pop();
    }
    // What fits on the table is folded. More or less.
    for (x, z, n) in [(-0.60f32, 0.14f32, 5usize), (-0.27, 0.16, 3)] {
        let mut y = top;
        for k in 0..n {
            let h = r.range(0.018, 0.028);
            b.at(v(x + r.s() * 0.012, y + h, z + r.s() * 0.012), yaw(r.s() * 0.09));
            let c = TASTE[(k * 5 + n) % 9];
            b.with(cloth(c)).cube(Vec3::ZERO, v(0.142, h, 0.112), h * 0.9);
            b.with(cloth(c).tint(0.62)).cube(v(0.0, -h * 0.05, 0.111), v(0.128, 0.0016, 0.0016), 0.0);
            b.pop();
            y += h * 1.94;
        }
    }
    // Breakfast, or supper: a plate with a crust, a mug, the post.
    b.at(v(0.16, top, 0.10), Quat::IDENTITY);
    b.with(enamel(0xeef0ea)).lathe(&[(0.0, 0.0), (0.072, 0.0), (0.112, 0.014), (0.108, 0.016), (0.070, 0.004), (0.0, 0.004)], 24, false);
    b.with(paint(0xc98f4e)).cube(v(-0.02, 0.018, 0.01), v(0.036, 0.010, 0.030), 0.009);
    b.with(paint(0xefd9a6)).cube(v(-0.02, 0.0285, 0.01), v(0.029, 0.002, 0.024), 0.0);
    b.pop();
    b.at(v(0.335, top, 0.16), yaw(0.6));
    mug(&mut b, 0x3f6f73);
    b.pop();
    for (i, (c, a)) in [(0xf4ede0u32, 0.10f32), (0xdfe6e4, -0.16), (0xf4ede0, 0.34)].into_iter().enumerate() {
        b.at(v(0.05 + 0.02 * i as f32, top + 0.0015 + 0.003 * i as f32, 0.265), yaw(a));
        b.with(paint(c)).cube(Vec3::ZERO, v(0.110, 0.0014, 0.054), 0.0);
        b.with(paint(if i == 1 { 0x3f6f73 } else { STAMP })).cube(v(0.080, 0.0016, -0.028), v(0.014, 0.0004, 0.016), 0.0);
        b.pop();
    }
    b.finish()
}

/// Something on a hanger; the rail runs along X and the wall is at −Z.
fn hanging(b: &mut Builder, r: &mut Rng, c: u32, i: usize) {
    b.with(steel(0x9aa2aa));
    rod(b, &[v(0.0, -0.004, 0.012), v(0.0, 0.014, 0.0), v(0.0, -0.002, -0.013), v(0.0, -0.040, 0.0), v(0.0, -0.070, 0.0)], 0.0026);
    let long = [0.74f32, 0.66, 0.60, 0.70, 0.58, 0.80, 0.64][i % 7];
    let m = cloth(c);
    let stripes = i % 7 == 1;
    let half = 0.205;
    let rings: Vec<(f32, f32, f32)> = [(0.0f32, 0.050f32, 0.020f32), (0.025, 0.080, 0.026), (0.060, 0.165, 0.030), (0.105, half, 0.034), (0.22, half - 0.012, 0.034), (0.40, half - 0.010, 0.034), (0.62, half, 0.036), (0.82, half + 0.006, 0.038), (1.0, half + 0.010, 0.038)]
        .iter()
        .map(|q| (-0.062 - q.0 * long, q.1, q.2))
        .collect();
    hollow(b, &rings, 5.0, 0.34, &|k, _| if stripes && k % 2 == 1 { cloth(0x3f6f73) } else { m });
    for s in [-1.0f32, 1.0] {
        let sway = r.s() * 0.012;
        b.with(m.tint(0.93));
        let down = if i % 3 == 2 { 0.26 } else { 0.50 };
        let arm = [v(0.0, -0.125, s * 0.170), v(sway, -0.20, s * 0.212), v(sway * 1.5, -0.20 - down * 0.55, s * 0.226), v(sway * 2.0, -0.20 - down, s * 0.222)];
        b.tube(&arm, &[0.046, 0.050, 0.042, 0.036], 10, 0.62, Vec3::X, true);
    }
}

/// The only chair with four legs. It does not match anything.
pub fn chair() -> Mesh {
    let mut b = Builder::new();
    b.with(wood(0xc08a56));
    b.cube(v(0.0, 0.455, 0.0), v(0.205, 0.016, 0.195), 0.012);
    for s in [-1.0f32, 1.0] {
        b.cylinder(v(s * 0.190, 0.0, 0.185), v(s * 0.165, 0.44, 0.155), 0.013, 0.017, 9, true);
        b.cylinder(v(s * 0.185, 0.0, -0.225), v(s * 0.165, 0.44, -0.165), 0.013, 0.017, 9, true);
        b.cylinder(v(s * 0.165, 0.46, -0.170), v(s * 0.180, 0.90, -0.255), 0.013, 0.011, 9, true);
        b.cylinder(v(s * 0.180, 0.20, 0.172), v(s * 0.177, 0.20, -0.196), 0.008, 0.008, 7, true);
    }
    let bow = |y: f32, z: f32| [v(-0.182, y, z), v(-0.09, y + 0.004, z - 0.035), v(0.09, y + 0.004, z - 0.035), v(0.182, y, z)];
    for (y, z, h) in [(0.875f32, -0.250f32, 0.030f32), (0.74, -0.226, 0.018), (0.62, -0.202, 0.018)] {
        b.tube(&bow(y, z), &[h; 4], 8, 0.34, Vec3::NEG_Z, true);
    }
    // A cardigan over the back.
    let over = [w(-0.345, 0.50), w(-0.340, 0.72), w(-0.318, 0.895), w(-0.270, 0.930), w(-0.222, 0.900), w(-0.190, 0.74)];
    let p = laid(&over, (-0.170, 0.165), 20, 22, &|u, s| 0.010 + 0.014 * noise2(u * 5.0, s * 2.0, 31) + 0.010 * (u * 31.0).sin() * (s - 0.5).abs());
    net(&mut b, &p, &|p| v(0.0, 0.4, p.z + 0.27), true, &|i, j| if j == 21 || i == 0 || i == 19 { cloth(0x6d8a72) } else { cloth(0x8ea58a) });
    b.finish()
}

// ---------------------------------------------------------------- The place one dives from

/// A garden recliner that has seen better summers, with a blanket.
pub fn recliner() -> Mesh {
    let mut b = Builder::new();
    let line = [w(-0.80, 1.07), w(-0.66, 0.93), w(-0.40, 0.61), w(-0.16, 0.365), w(0.08, 0.355), w(0.44, 0.455), w(0.90, 0.350)];
    // Striped canvas that hangs through where people sit.
    let p = laid(&line, (-0.265, 0.265), 10, 30, &|u, s| -0.030 * (u * PI).sin() * smoothstep(0.0, 0.12, s) * smoothstep(1.0, 0.88, s));
    let stripes = [0xe9dfc6u32, 0x4f8a86, 0xe9dfc6, 0xd98a4e, 0xe9dfc6, 0xe9dfc6, 0xd98a4e, 0xe9dfc6, 0x4f8a86, 0xe9dfc6];
    net(&mut b, &p, &|_| v(0.0, 1.0, 0.6), true, &|i, _| cloth(stripes[i]));
    // A frame of bent tubes.
    b.with(steel(0xc3c9cf));
    let edge = even(&line, 26);
    for s in [-1.0f32, 1.0] {
        let side: Vec<Vec3> = edge.iter().map(|q| v(s * 0.285, q.y - 0.004, q.x)).collect();
        rod(&mut b, &side, 0.0125);
        rod(&mut b, &[v(s * 0.300, 0.415, 0.40), v(s * 0.305, 0.20, 0.55), v(s * 0.305, 0.014, 0.66), v(s * 0.290, 0.012, 0.69)], 0.0115);
        rod(&mut b, &[v(s * 0.300, 0.595, -0.36), v(s * 0.305, 0.30, -0.50), v(s * 0.305, 0.014, -0.60), v(s * 0.290, 0.012, -0.63)], 0.0115);
        rod(&mut b, &[v(s * 0.312, 0.395, 0.26), v(s * 0.318, 0.52, 0.24), v(s * 0.318, 0.595, 0.20)], 0.010);
        // Arms of white plastic, gone yellow.
        b.with(paint(0xeadfc0)).cube(v(s * 0.318, 0.612, -0.10), v(0.028, 0.013, 0.330), 0.011);
        b.with(steel(0xc3c9cf));
    }
    for (y, z) in [(0.014f32, 0.685f32), (0.014, -0.625), (1.068, -0.80), (0.348, 0.90)] {
        b.cylinder(v(-0.288, y, z), v(0.288, y, z), 0.0115, 0.0115, 8, true);
    }
    // The blanket, and a cushion where the head goes.
    let throw = [w(-0.50, 0.760), w(-0.36, 0.585), w(-0.16, 0.385), w(0.08, 0.372), w(0.44, 0.476), w(0.86, 0.392), w(0.955, 0.320), w(0.975, 0.130)];
    let p = laid(&throw, (-0.30, 0.25), 24, 48, &|u, s| {
        0.014 + 0.016 * noise2(u * 4.0, s * 7.0, 51) - 0.026 * (u * PI).sin() * smoothstep(0.05, 0.2, s) * smoothstep(0.86, 0.7, s) + 0.008 * noise2(u * 9.0, s * 15.0, 52)
    });
    net(&mut b, &p, &|_| v(0.0, 1.0, 0.6), true, &|i, j| {
        let (x, y) = (i % 8, j % 8);
        cloth(if x == 3 || y == 3 { 0xe6d3ae } else if (x == 6) != (y == 6) { 0x3d4d6e } else if x > 3 && y > 3 { 0x7c3532 } else { 0x9c4a3c })
    });
    b.at(v(0.0, 0.965, -0.640), Quat::from_rotation_x(0.86));
    b.with(cloth(0xefe4cc));
    pillow(&mut b, v(0.205, 0.060, 0.130), 9);
    b.pop();
    b.finish()
}

/// A proper chair: a deep shell with a padded inside, wings for the head and a stool for the feet.
pub fn proper_chair() -> Mesh {
    let mut b = Builder::new();
    let (shell, pad) = (wood(0x7a4a30), 0xc9693eu32);
    // How high the shell stands, going round from the back: a head's width of back, then down to the arms.
    let high = |a: f32| lerp(1.12, 0.625, smoothstep(0.42, 1.25, a.abs())) - 0.05 * smoothstep(1.6, 2.15, a.abs());
    let round = |a: f32, t: f32, inside: f32| {
        let y = lerp(0.285, high(a), t);
        let k = 0.86 + 0.14 * smoothstep(0.0, 0.35, t);
        v(a.sin() * (0.405 - inside) * k, y, -a.cos() * (0.360 - inside) * k - 0.27 * (y - 0.30).max(0.0) * smoothstep(1.7, 0.2, a.abs()))
    };
    let (n, m) = (36usize, 14usize);
    let around = |inside: f32, lo: f32, puff: &dyn Fn(f32, f32) -> f32| -> Vec<Vec<Vec3>> {
        (0..=n)
            .map(|i| {
                let a = lerp(-2.15, 2.15, i as f32 / n as f32);
                (0..=m).map(|j| { let t = lerp(lo, 1.0, j as f32 / m as f32); round(a, t, inside + puff(a, t)) }).collect()
            })
            .collect()
    };
    net(&mut b, &around(0.0, 0.0, &|_, _| 0.0), &|p| v(p.x, 0.0, p.z + 0.1), false, &|_, _| shell);
    // Upholstery in upright rolls.
    net(&mut b, &around(0.030, 0.10, &|a, t| 0.030 * (a * 7.0).cos().abs().powf(0.45) * smoothstep(1.0, 0.90, t)), &|p| v(-p.x, 0.1, -p.z - 0.1), false, &|_, _| cloth(pad));
    let rim: Vec<Vec3> = (0..=n).map(|i| { let a = lerp(-2.15, 2.15, i as f32 / n as f32); round(a, 1.0, 0.017) + Vec3::Y * 0.004 }).collect();
    b.with(cloth(pad).tint(0.86)).tube(&rim, &vec![0.0235; n + 1], 9, 0.85, Vec3::Y, true);
    for s in [-1.0f32, 1.0] {
        let front: Vec<Vec3> = (0..=5).map(|j| round(s * 2.15, j as f32 / 5.0, 0.017)).collect();
        b.tube(&front, &[0.0235; 6], 9, 0.85, Vec3::Z, true);
    }
    // The seat, and something for the head.
    b.at(v(0.0, 0.405, 0.055), Quat::from_rotation_x(-0.06));
    b.with(cloth(pad).tint(1.05));
    pillow(&mut b, v(0.335, 0.085, 0.340), 61);
    b.pop();
    b.at(v(0.0, 0.985, -0.485), Quat::from_rotation_x(1.32));
    b.with(cloth(0xefe4cc));
    pillow(&mut b, v(0.185, 0.050, 0.110), 62);
    b.pop();
    b.with(wood(0x5f3a28)).cylinder(v(0.0, 0.262, 0.0), v(0.0, 0.292, 0.0), 0.30, 0.335, 24, true);
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        b.cylinder(v(x * 0.300, 0.0, z * 0.285), v(x * 0.205, 0.275, z * 0.195), 0.013, 0.021, 10, true);
    }
    // The stool.
    b.at(v(0.0, 0.0, 0.80), Quat::IDENTITY);
    b.with(shell).cube(v(0.0, 0.290, 0.0), v(0.235, 0.018, 0.165), 0.012);
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        b.cylinder(v(x * 0.225, 0.0, z * 0.155), v(x * 0.175, 0.285, z * 0.115), 0.011, 0.017, 9, true);
    }
    b.at(v(0.0, 0.360, 0.0), Quat::IDENTITY);
    b.with(cloth(pad).tint(1.05));
    pillow(&mut b, v(0.255, 0.070, 0.180), 63);
    b.pop();
    b.pop();
    b.finish()
}

/// Where the visor lives: a table that was a cable drum, with a little stand on it and a cable. The
/// visor itself sits at [`PERCH`].
pub fn perch() -> Mesh {
    let mut b = Builder::new();
    b.with(wood(0xb48a5c));
    b.cylinder(v(0.0, 0.495, 0.0), v(0.0, 0.52, 0.0), 0.225, 0.225, 28, true);
    b.cylinder(Vec3::ZERO, v(0.0, 0.025, 0.0), 0.205, 0.205, 28, true);
    b.with(wood(0x9a7048)).cylinder(v(0.0, 0.025, 0.0), v(0.0, 0.495, 0.0), 0.085, 0.085, 18, false);
    b.with(paint(DARK));
    b.lathe(&[(0.0, 0.52), (0.066, 0.52), (0.070, 0.526), (0.064, 0.538), (0.016, 0.544), (0.013, 0.600), (0.0, 0.602)], 20, false);
    // A cradle one can lay a forehead into.
    let arc: Vec<Vec3> = (0..=10).map(|i| { let a = lerp(-1.15, 1.15, i as f32 / 10.0); v(a.sin() * 0.066, 0.612 - 0.010 * a * a, a.cos() * 0.066 - 0.030) }).collect();
    b.tube(&arc, &[0.0075; 11], 8, 1.0, Vec3::Y, true);
    // The cable goes over the edge, round once, and to the wall.
    b.with(paint(DARK));
    rod(&mut b, &[v(-0.050, 0.527, -0.03), v(-0.12, 0.526, -0.09), v(-0.17, 0.527, -0.15), v(-0.195, 0.50, -0.175), v(-0.20, 0.25, -0.19), v(-0.21, 0.02, -0.21), v(-0.27, 0.008, -0.16), v(-0.32, 0.008, -0.24), v(-0.25, 0.008, -0.31), v(-0.19, 0.008, -0.27), v(-0.24, 0.008, -0.36)], 0.0034);
    // What else is on it: a glass of water, a book face down.
    b.with(enamel(0xcfe3e6)).cylinder(v(0.115, 0.52, 0.09), v(0.115, 0.605, 0.09), 0.026, 0.030, 14, true);
    b.at(v(-0.085, 0.52, 0.115), yaw(0.5));
    book(&mut b, 0.150, 0.016, 0.105, 0x3f6f73);
    b.pop();
    b.finish()
}
/// Where the middle of the visor is on it.
pub const PERCH: Vec3 = Vec3::new(0.0, 0.640, -0.020);

// ---------------------------------------------------------------- Light

/// An old lamp with two joints. It bends towards +Z; its bulb is at [`BULB`].
pub fn desk_lamp() -> Mesh {
    let mut b = Builder::new();
    let body = enamel(0x3f6f73);
    b.with(body);
    b.lathe(&[(0.0, 0.0), (0.082, 0.0), (0.084, 0.010), (0.070, 0.024), (0.018, 0.034), (0.014, 0.050), (0.0, 0.052)], 22, false);
    b.with(steel(0xb9a06a));
    rod(&mut b, &[v(0.0, 0.045, 0.0), v(0.0, 0.250, -0.090)], 0.0058);
    rod(&mut b, &[v(0.0, 0.250, -0.090), v(0.0, 0.420, 0.085)], 0.0058);
    b.with(body);
    b.blob(1, |d| v(0.0, 0.250, -0.090) + d * 0.014);
    b.at(v(0.0, 0.420, 0.085), Quat::from_rotation_x(-0.42));
    let shade = [(0.102f32, -0.086f32), (0.098, -0.082), (0.070, -0.040), (0.040, 0.004), (0.026, 0.020), (0.018, 0.040)];
    b.lathe(&shade, 22, false);
    b.with(Mat::glow(0xffdfa8, 1.1));
    b.lathe(&shade.iter().rev().map(|q| (q.0 - 0.003, q.1 - 0.002)).collect::<Vec<_>>(), 22, false);
    b.with(Mat::glow(0xfff0cf, 5.0));
    b.blob(2, |d| v(0.0, -0.040, 0.0) + d * 0.027);
    b.pop();
    b.finish()
}
pub const BULB: Vec3 = Vec3::new(0.0, 0.375, 0.105);

/// The second lamp: three legs and a drum of linen. The light sits at [`DRUM`].
pub fn floor_lamp() -> Mesh {
    let mut b = Builder::new();
    b.with(wood(0xa06f45));
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU + 0.5;
        b.cylinder(v(a.sin() * 0.255, 0.0, a.cos() * 0.255), v(a.sin() * 0.028, 1.16, a.cos() * 0.028), 0.0125, 0.0165, 9, true);
    }
    b.with(steel(0xb9a06a));
    b.cylinder(v(0.0, 1.10, 0.0), v(0.0, 1.18, 0.0), 0.040, 0.040, 14, true);
    b.cylinder(v(0.0, 1.18, 0.0), v(0.0, 1.32, 0.0), 0.009, 0.009, 8, true);
    let drum = [(0.205f32, 1.225f32), (0.205, 1.235), (0.178, 1.495), (0.178, 1.505)];
    b.with(Mat::glow(0xffcf8c, 0.95)).lathe(&drum, 30, false);
    b.with(Mat::glow(0xffe6bd, 1.5)).lathe(&drum.iter().rev().map(|q| (q.0 - 0.003, q.1)).collect::<Vec<_>>(), 30, false);
    b.with(paint(0x8a6a48));
    for (r, y) in [(0.206f32, 1.228f32), (0.179, 1.502)] {
        let ring: Vec<Vec3> = (0..=30).map(|i| { let a = i as f32 / 30.0 * TAU; v(a.cos() * r, y, a.sin() * r) }).collect();
        b.tube(&ring, &[0.0042; 31], 5, 1.0, Vec3::Y, false);
    }
    b.with(Mat::glow(0xfff0cf, 5.0));
    b.blob(2, |d| v(0.0, 1.36, 0.0) + d * 0.036);
    b.finish()
}
pub const DRUM: Vec3 = Vec3::new(0.0, 1.37, 0.0);

/// Until there is a second lamp: a crate, a bottle and what is left of a candle.
pub fn candle() -> Mesh {
    let mut b = Builder::new();
    slats(&mut b, 0.36, 0.26, 0.26, 0x9a7048);
    b.at(v(0.05, 0.262, 0.0), Quat::IDENTITY);
    b.with(enamel(0x4d6e58));
    b.lathe(&[(0.0, 0.0), (0.036, 0.0), (0.038, 0.012), (0.038, 0.140), (0.030, 0.172), (0.014, 0.196), (0.013, 0.255), (0.016, 0.258), (0.016, 0.268), (0.0, 0.268)], 16, false);
    b.with(paint(0xefe3c4));
    b.cylinder(v(0.0, 0.262, 0.0), v(0.0, 0.318, 0.0), 0.0125, 0.0115, 10, true);
    for (a, l) in [(0.4f32, 0.070f32), (1.7, 0.034), (3.0, 0.090), (4.6, 0.050)] {
        rod(&mut b, &[v(a.cos() * 0.012, 0.272, a.sin() * 0.012), v(a.cos() * 0.019, 0.262, a.sin() * 0.019), v(a.cos() * 0.017, 0.262 - l, a.sin() * 0.017)], 0.0042);
    }
    b.with(paint(DARK)).cylinder(v(0.0, 0.318, 0.0), v(0.002, 0.330, 0.0), 0.0014, 0.0010, 5, true);
    b.pop();
    let mut r = Rng::new(83);
    b.at(v(-0.09, 0.262, 0.01), yaw(0.4));
    pile(&mut b, &mut r, 3);
    b.pop();
    b.finish()
}

// ---------------------------------------------------------------- Things that come in parcels

/// The parcel: shut, or open with its paper about it. Its label looks along +Z.
pub fn parcel(open: bool) -> Mesh {
    let mut b = Builder::new();
    carton(&mut b, open);
    if open {
        // Paper that was in the way.
        let mut r = Rng::new(41);
        for i in 0..7 {
            let (px, pz) = (-0.17 + 0.057 * i as f32, r.s() * 0.09);
            b.with(paint([0xf4ede0, 0xe4dcc8][i % 2]));
            b.at(v(px, 0.215 + 0.02 * r.f(), pz), Quat::from_rotation_y(r.f() * TAU) * Quat::from_rotation_x(r.s() * 0.5));
            b.blob(1, |d| d * 0.052 * (1.0 + 0.42 * noise3(d * 2.4 + i as f32, 5)));
            b.pop();
        }
    }
    b.finish()
}
fn carton(b: &mut Builder, open: bool) {
    let card = paint(CARD);
    let (x, h, z) = (0.230f32, 0.290f32, 0.185f32);
    if open {
        b.with(card.tint(0.55));
        b.quad(v(-x, 0.012, z), v(x, 0.012, z), v(x, 0.012, -z), v(-x, 0.012, -z));
        for (a, half, len, tilt) in [(0.0f32, x, z, 1.05f32), (PI, x, z, 0.62), (PI * 0.5, z, x, 0.88), (-PI * 0.5, z, x, 1.22)] {
            b.at(Vec3::ZERO, yaw(a));
            b.with(card.tint(if a == 0.0 { 1.0 } else { 0.88 })).cube(v(0.0, h * 0.5, len - 0.004), v(half, h * 0.5, 0.004), 0.0);
            b.at(v(0.0, h, len - 0.004), Quat::from_rotation_x(tilt));
            b.with(card.tint(1.08)).cube(v(0.0, 0.0, 0.082), v(half - 0.006, 0.0035, 0.082), 0.0);
            b.pop();
            b.pop();
        }
    } else {
        b.with(card).cube(v(0.0, h * 0.5, 0.0), v(x, h * 0.5, z), 0.005);
        // Dark tape with a name on it.
        b.with(paint(DARK)).cube(v(0.0, h * 0.5, 0.0), v(0.030, h * 0.5 + 0.0015, z + 0.0015), 0.0);
        b.with(paint(STAMP));
        b.at(v(0.0, h + 0.0022, 0.0), Quat::from_rotation_x(-PI * 0.5) * Quat::from_rotation_z(PI * 0.5));
        pen::write(b, "TALLOWGATE", 0.030, 0.16);
        b.pop();
        b.with(card.tint(0.62)).cube(v(0.0, h + 0.0002, 0.0), v(x, 0.0004, 0.0018), 0.0);
    }
    let z = z + 0.0012;
    b.at(v(0.118, 0.165, z), Quat::IDENTITY);
    b.with(paint(PAPER)).cube(Vec3::ZERO, v(0.078, 0.052, 0.0008), 0.0);
    b.at(Vec3::Z * 0.0014, Quat::IDENTITY);
    b.with(paint(DARK));
    pen::write_block(b, &["WELLNESS", "RAFFLE", "1ST PRIZE"], w(-0.068, 0.034), 0.0145, 0.024, 0.14);
    b.with(paint(STAMP));
    pen::bar(b, w(-0.066, -0.040), w(0.030, -0.040), 0.0016);
    b.pop();
    b.pop();
    // This way up. It never is.
    b.with(paint(0x6a4d36));
    b.at(v(-0.140, 0.115, z), Quat::IDENTITY);
    for x in [-0.032f32, 0.032] {
        pen::cut_out(b, &[w(x - 0.007, -0.040), w(x + 0.007, -0.040), w(x + 0.007, 0.006), w(x + 0.020, 0.006), w(x, 0.032), w(x - 0.020, 0.006), w(x - 0.007, 0.006)]);
    }
    pen::bar(b, w(-0.056, -0.050), w(0.056, -0.050), 0.0032);
    b.pop();
}

/// The box again, once the visor is out of it: with a towel in it, and hairs on the towel. One lies at
/// [`BOX_TOP`].
pub fn cat_box() -> Mesh {
    let mut b = Builder::new();
    carton(&mut b, true);
    b.with(cloth(0x7fa5a6));
    b.cube(v(0.0, 0.110, 0.0), v(0.212, 0.075, 0.168), 0.045);
    let over = [w(-0.02, 0.196), w(0.12, 0.215), w(0.182, 0.300), w(0.205, 0.288), w(0.212, 0.190)];
    let p = laid(&over, (-0.09, 0.15), 14, 18, &|u, s| 0.006 + 0.010 * noise2(u * 4.0, s * 4.0, 71));
    net(&mut b, &p, &|_| v(0.0, 1.0, 0.8), true, &|_, j| cloth(if j == 15 || j == 13 { 0xefe4cc } else { 0x7fa5a6 }));
    b.finish()
}
pub const BOX_TOP: f32 = 0.188;

/// Two posts, a den, a shelf and a nest with a view. One lies at [`NEST`].
pub fn cat_tree() -> Mesh {
    let mut b = Builder::new();
    let (plush, deep) = (cloth(0xe6d9bf), cloth(0x3f6f73));
    b.with(plush).cube(v(0.0, 0.022, 0.0), v(0.265, 0.022, 0.215), 0.014);
    let post = |b: &mut Builder, x: f32, z: f32, y0: f32, y1: f32| {
        let n = ((y1 - y0) / 0.013) as usize;
        b.at(v(x, 0.0, z), Quat::IDENTITY);
        for i in 0..n {
            let (p, q) = (lerp(y0, y1, i as f32 / n as f32), lerp(y0, y1, (i + 1) as f32 / n as f32));
            b.with(paint(if i % 2 == 0 { 0xc7a26c } else { 0xb08a55 }));
            b.lathe(&[(0.041, p), (0.046, (p + q) * 0.5), (0.041, q)], 12, false);
        }
        b.pop();
    };
    // The den, with a door cut by somebody with a plate and a pencil.
    b.with(plush).cube(v(-0.075, 0.190, 0.0), v(0.165, 0.145, 0.165), 0.022);
    b.at(v(-0.075, 0.180, 0.1665), Quat::IDENTITY);
    b.with(deep);
    pen::dot(&mut b, Vec2::ZERO, 0.098, 26);
    b.at(Vec3::Z * 0.0015, Quat::IDENTITY);
    b.with(paint(0x3a3444));
    pen::dot(&mut b, Vec2::ZERO, 0.084, 26);
    b.pop();
    b.pop();
    post(&mut b, 0.185, -0.12, 0.044, 0.700);
    post(&mut b, -0.150, -0.09, 0.335, 1.130);
    // The shelf half way.
    b.with(deep).cube(v(0.150, 0.716, -0.010), v(0.145, 0.016, 0.175), 0.012);
    post(&mut b, 0.060, -0.120, 0.732, 1.130);
    // The nest.
    b.at(v(NEST.x, 1.130, NEST.z), Quat::IDENTITY);
    b.with(deep);
    b.lathe(&[(0.0, 0.0), (0.185, 0.0), (0.222, 0.030), (0.232, 0.095), (0.222, 0.120), (0.200, 0.112), (0.186, 0.052), (0.0, 0.040)], 28, false);
    b.with(cloth(0xefe4cc));
    b.blob(3, |d| v(d.x * 0.186, 0.052 + d.y * 0.026, d.z * 0.186));
    b.pop();
    // Something to hit.
    b.with(paint(0x8a6a48));
    cord(&mut b, v(0.235, 0.702, 0.115), v(0.232, 0.480, 0.120), 0.0, 0.0018);
    b.with(cloth(STAMP));
    b.blob(2, |d| v(0.232, 0.452, 0.120) + d * 0.030 * (1.0 + 0.12 * noise3(d * 6.0, 3)));
    b.finish()
}
pub const NEST: Vec3 = Vec3::new(-0.045, 1.205, -0.060);

// ---------------------------------------------------------------- What makes tea

/// A real kettle, red, with a wooden handle.
pub fn kettle() -> Mesh {
    let mut b = Builder::new();
    let red = enamel(0xd8402a);
    b.with(red);
    b.spun(&[(0.0, 0.0), (0.082, 0.002), (0.098, 0.018), (0.100, 0.048), (0.086, 0.092), (0.056, 0.122), (0.044, 0.128), (0.0, 0.130)], 24);
    b.lathe(&[(0.047, 0.127), (0.043, 0.136), (0.022, 0.146), (0.0, 0.148)], 20, false);
    b.with(wood(0x9c6c42));
    b.blob(2, |d| v(0.0, 0.160, 0.0) + d * v(0.013, 0.012, 0.013));
    b.with(red);
    b.tube(&[v(0.078, 0.055, 0.0), v(0.112, 0.074, 0.0), v(0.134, 0.106, 0.0), v(0.152, 0.120, 0.0)], &[0.023, 0.017, 0.012, 0.010], 12, 1.0, Vec3::Z, true);
    b.with(steel(0xc3c9cf));
    for s in [-1.0f32, 1.0] {
        rod(&mut b, &[v(s * 0.070, 0.104, 0.0), v(s * 0.086, 0.160, 0.0), v(s * 0.066, 0.205, 0.0)], 0.0044);
    }
    b.with(wood(0x9c6c42));
    b.tube(&[v(-0.070, 0.203, 0.0), v(-0.035, 0.216, 0.0), v(0.035, 0.216, 0.0), v(0.070, 0.203, 0.0)], &[0.0095, 0.0120, 0.0120, 0.0095], 10, 1.0, Vec3::Z, true);
    b.finish()
}

/// What water was boiled in until then.
pub fn saucepan() -> Mesh {
    let mut b = Builder::new();
    b.with(steel(0x9aa0a6));
    b.lathe(&[(0.0, 0.002), (0.078, 0.002), (0.084, 0.010), (0.085, 0.082), (0.089, 0.086), (0.085, 0.088), (0.080, 0.084), (0.079, 0.014), (0.0, 0.010)], 22, false);
    b.with(paint(0x7fa8b4)).disc(0.050, 0.0795, 20, true);
    b.with(paint(DARK));
    b.tube(&[v(0.082, 0.070, 0.0), v(0.130, 0.080, 0.0), v(0.235, 0.088, 0.0)], &[0.0085, 0.0095, 0.0115], 9, 0.62, Vec3::Y, true);
    // A lid that belongs to another pan.
    b.with(enamel(0xd3a24c));
    b.at(v(-0.012, 0.090, 0.004), Quat::IDENTITY);
    b.lathe(&[(0.098, 0.0), (0.097, 0.006), (0.050, 0.016), (0.012, 0.018), (0.010, 0.030), (0.016, 0.040), (0.0, 0.043)], 22, false);
    b.pop();
    b.finish()
}

// ---------------------------------------------------------------- Before the window

/// One heavy curtain, `wide` as it hangs; its rail is at the origin, it reaches from x = 0 to +X and
/// falls `long`.
pub fn curtain(wide: f32, long: f32, c: u32, folds: usize, seed: u32) -> Mesh {
    let mut b = Builder::new();
    let n = folds * 8;
    let rows: Vec<Vec<Vec3>> = (0..=n)
        .map(|i| {
            let u = i as f32 / n as f32;
            (0..=12)
                .map(|j| {
                    let t = j as f32 / 12.0;
                    let a = u * folds as f32 * TAU;
                    let big = lerp(0.020, 0.046, t.powf(0.6)) * (1.0 + 0.35 * noise2(u * 5.0, t * 1.4, seed));
                    let z = a.cos() * big + 0.012 * noise2(u * 3.0, t * 2.0, seed + 3) * t;
                    v(u * wide + a.sin() * 0.30 * big, -0.030 - long * t, z)
                })
                .collect()
        })
        .collect();
    net(&mut b, &rows, &|_| Vec3::Z, true, &|_, j| if j == 11 { cloth(c).tint(0.80) } else { cloth(c) });
    b.with(steel(0xb9a06a));
    for i in 0..=folds {
        let x = wide * i as f32 / folds as f32;
        let ring: Vec<Vec3> = (0..=12).map(|k| { let a = k as f32 / 12.0 * TAU; v(x + 0.004 * a.sin(), a.cos() * 0.019, a.sin() * 0.019) }).collect();
        b.tube(&ring, &[0.0028; 13], 5, 1.0, Vec3::X, false);
    }
    b.finish()
}

/// A bed sheet on a string, held by pegs, because the sun does not ask what one earns.
pub fn bed_sheet(wide: f32, long: f32) -> Mesh {
    let mut b = Builder::new();
    let pegs = 4;
    let sag = |u: f32| { let k = (u * pegs as f32).fract(); -0.045 * 4.0 * k * (1.0 - k) };
    let rows: Vec<Vec<Vec3>> = (0..=40)
        .map(|i| {
            let u = i as f32 / 40.0;
            (0..=14)
                .map(|j| {
                    let t = j as f32 / 14.0;
                    let z = 0.020 * (u * 19.0 + t).sin() * (0.25 + t) + 0.030 * noise2(u * 4.0, t * 1.6, 91) * t;
                    v(u * wide, sag(u) * (1.0 - t).powi(2) - long * t * (1.0 + 0.03 * (u - 0.5)), z)
                })
                .collect()
        })
        .collect();
    net(&mut b, &rows, &|_| Vec3::Z, true, &|i, j| {
        // Small faded flowers, not quite in rows.
        let f = hash01(i as i32, j as i32, 92);
        cloth(if j == 13 { 0xb9c9c2 } else if f > 0.90 { 0xd9a08a } else if f > 0.84 { 0xa9bfa4 } else { 0xefe8d8 })
    });
    b.with(wood(0xc9a06a));
    for i in 0..=pegs {
        b.cube(v(wide * i as f32 / pegs as f32, 0.002, 0.0), v(0.006, 0.030, 0.009), 0.002);
    }
    b.finish()
}

/// Planks on bricks: books, records, whatever has no place. 1.55 long, a garden on top.
pub fn shelf() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(27);
    let half = 0.775;
    for y in [0.150f32, 0.520, 0.890] {
        b.with(wood(0xb07c50)).cube(v(0.0, y + 0.014, 0.0), v(half, 0.014, 0.145), 0.003);
    }
    for (y, h) in [(0.0f32, 0.150f32), (0.178, 0.342), (0.548, 0.342)] {
        for x in [-0.66f32, 0.66] {
            let n = (h / 0.072).round() as i32;
            for i in 0..n {
                b.with(paint([0xb06a4c, 0xa55f44, 0xbb7656][(i as usize + (x > 0.0) as usize) % 3]));
                b.cube(v(x + r.s() * 0.004, y + h * (i as f32 + 0.5) / n as f32, r.s() * 0.004), v(0.056, h / n as f32 * 0.5 - 0.0012, 0.115), 0.003);
            }
        }
    }
    // The lower board: books. The upper one: more of them, a radio.
    b.at(v(0.0, 0.178, -0.10), Quat::IDENTITY);
    row(&mut b, &mut r, -0.590, 0.300, 0.290);
    b.pop();
    b.at(v(0.440, 0.178, 0.0), yaw(0.1));
    pile(&mut b, &mut r, 6);
    b.pop();
    b.at(v(0.0, 0.548, -0.10), Quat::IDENTITY);
    row(&mut b, &mut r, -0.590, -0.060, 0.280);
    row(&mut b, &mut r, 0.330, 0.585, 0.250);
    b.pop();
    b.at(v(0.130, 0.548, 0.01), yaw(-0.10));
    radio(&mut b);
    b.pop();
    // On top it is a garden.
    b.at(v(-0.560, 0.918, 0.0), Quat::IDENTITY);
    pot(&mut b, 0.085, 0.140, 0xc98060);
    vine(&mut b, &mut r, &[v(0.0, 0.13, 0.0), v(-0.03, 0.17, 0.075), v(-0.06, 0.06, 0.155), v(-0.05, -0.20, 0.165), v(-0.09, -0.48, 0.160)], Vec3::Z, 0.040);
    vine(&mut b, &mut r, &[v(0.0, 0.13, 0.0), v(0.05, 0.18, 0.070), v(0.09, 0.07, 0.150), v(0.10, -0.14, 0.160), v(0.07, -0.33, 0.162)], Vec3::Z, 0.040);
    vine(&mut b, &mut r, &[v(0.0, 0.13, 0.0), v(0.08, 0.20, 0.02), v(0.22, 0.13, 0.05), v(0.36, 0.030, 0.08)], v(0.0, 0.7, 0.7), 0.042);
    b.pop();
    b.at(v(0.590, 0.918, 0.02), yaw(0.4));
    pot(&mut b, 0.048, 0.075, 0x3f6f73);
    b.at(v(0.0, 0.066, 0.0), Quat::IDENTITY);
    cactus(&mut b, 0.135);
    b.pop();
    b.pop();
    b.at(v(0.120, 0.918, -0.02), yaw(-0.08));
    pile(&mut b, &mut r, 3);
    b.pop();
    b.finish()
}

/// A radio with one good station.
fn radio(b: &mut Builder) {
    b.with(wood(0x7a4a30)).cube(v(0.0, 0.080, 0.0), v(0.145, 0.080, 0.055), 0.014);
    b.with(paint(0xe6d3ae)).cube(v(-0.040, 0.080, 0.055), v(0.090, 0.060, 0.003), 0.003);
    b.with(paint(0x8a6a48));
    for i in 0..9 {
        b.cube(v(-0.040, 0.032 + 0.012 * i as f32, 0.0588), v(0.082, 0.0022, 0.0008), 0.0);
    }
    for (y, q) in [(0.110f32, 0.020f32), (0.050, 0.015)] {
        b.with(steel(0xb9a06a)).cylinder(v(0.098, y, 0.054), v(0.098, y, 0.068), q, q * 0.9, 14, true);
    }
    b.with(steel(0xc3c9cf));
    rod(b, &[v(0.120, 0.158, -0.03), v(0.185, 0.330, -0.05)], 0.0020);
}
