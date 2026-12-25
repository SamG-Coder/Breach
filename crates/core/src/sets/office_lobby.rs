//! Where one comes in: two lifts, reception, the corner with the badge camera, and the end of the
//! lobby that belongs to Halvard, with the stairs, his ladder, his keys and an old lantern.
//!
//! Everything is measured from the middle of the floor, like the plan in `office.rs`.

use super::office::*;
use super::office_bits::*;
use crate::kit::brass;
use crate::math::*;
use crate::mesh::*;
use glam::{Quat, Vec2, Vec3};

/// Half the width of the hole of a lift.
pub(super) const LIFT: f32 = 0.58;

/// One leaf of a lift door; the edge that meets the other leaf is at the origin, the leaf goes to
/// +X, and one looks at it from +Z.
pub(super) fn leaf_of_lift() -> Mesh {
    let mut b = Builder::new();
    b.with(steel(0xb9c3c4));
    block(&mut b, (0.002, LIFT + 0.03), (0.005, 2.18), (-0.035, 0.0), 0.004);
    b.with(steel(0xa3afb1));
    for i in 0..5 {
        let x = 0.10 + 0.095 * i as f32;
        block(&mut b, (x - 0.004, x + 0.004), (0.06, 2.10), (0.0, 0.003), 0.0);
    }
    b.with(paint(0x8f9c9e));
    block(&mut b, (0.0, 0.004), (0.005, 2.16), (-0.030, 0.002), 0.0);
    b.finish()
}

pub(super) fn lobby(lit: &mut Builder) -> Mesh {
    let mut b = Builder::new();
    let west = |z: f32| Face::new(v(-X, 0.0, z), Vec3::X);

    // ---- The lifts.
    for z in LIFTS {
        west(z).pen(&mut b, 0.0, 0.0, 0.0);
        b.with(steel(0xc6cecd));
        for s in [-1.0f32, 1.0] {
            block(&mut b, (s * (LIFT + 0.050) - 0.060, s * (LIFT + 0.050) + 0.060), (0.0, 2.27), (-0.155, 0.035), 0.006);
        }
        block(&mut b, (-LIFT - 0.11, LIFT + 0.11), (2.15, 2.27), (-0.155, 0.035), 0.006);
        // On which floor it is. It is always on the fourteenth when nobody needs it.
        b.with(brass());
        block(&mut b, (-0.20, 0.20), (2.36, 2.58), (0.0, 0.030), 0.006);
        b.with(paint(0x55666e));
        block(&mut b, (-0.155, 0.155), (2.39, 2.55), (0.028, 0.034), 0.0);
        lit.push(b.xf);
        lit.with(Mat::glow(AMBER, 1.7));
        write_at(lit, v(-0.028, 2.47, 0.036), "14", 0.105, 0.17);
        lit.with(Mat::glow(0xffd58a, 1.2));
        lit.tri3(v(0.080, 2.440, 0.036), v(0.125, 2.440, 0.036), v(0.1025, 2.500, 0.036));
        lit.pop();
        b.pop();
        // What one sees before the doors open, if they do: panels, a rail, a mirror that is kind.
        b.with(wood(0xc09a6c));
        let (x0, x1, h) = (-X - 1.45, -X - 0.10, 2.35);
        b.quad(v(x0, 0.0, z + 0.72), v(x0, 0.0, z - 0.72), v(x0, h, z - 0.72), v(x0, h, z + 0.72));
        b.quad(v(x1, 0.0, z + 0.72), v(x0, 0.0, z + 0.72), v(x0, h, z + 0.72), v(x1, h, z + 0.72));
        b.quad(v(x0, 0.0, z - 0.72), v(x1, 0.0, z - 0.72), v(x1, h, z - 0.72), v(x0, h, z - 0.72));
        b.with(Mat::hex(0xb9b0a0, layer::NONE, 0.4));
        mat(&mut b, x0, x1 + 0.10, z - 0.72, z + 0.72, 0.0);
        b.with(Mat::glow(0xfff0d0, 1.5));
        b.quad(v(x0, h, z - 0.72), v(x1, h, z - 0.72), v(x1, h, z + 0.72), v(x0, h, z + 0.72));
        b.with(gloss(0xd3e2e0));
        b.quad(v(x0 + 0.01, 1.05, z + 0.55), v(x0 + 0.01, 1.05, z - 0.55), v(x0 + 0.01, 2.05, z - 0.55), v(x0 + 0.01, 2.05, z + 0.55));
        b.with(brass());
        b.cylinder(v(x0 + 0.05, 0.92, z - 0.66), v(x0 + 0.05, 0.92, z + 0.66), 0.018, 0.018, 8, true);
    }
    // The buttons between them, and an ashtray from another age that is now a plant pot.
    let mid = (LIFTS[0] + LIFTS[1]) * 0.5;
    west(mid).pen(&mut b, 0.0, 0.0, 0.0);
    b.with(brass());
    block(&mut b, (-0.060, 0.060), (0.98, 1.26), (0.0, 0.014), 0.004);
    lit.push(b.xf);
    for (y, up) in [(1.18f32, 1.0f32), (1.06, -1.0)] {
        b.with(paint(0xf0e6d0));
        spot(&mut b, v(0.0, y, 0.016), 0.032, 14);
        lit.with(Mat::glow(0xffc878, 1.1));
        let t = [v(-0.013, y - 0.008 * up, 0.018), v(0.013, y - 0.008 * up, 0.018), v(0.0, y + 0.012 * up, 0.018)];
        if up > 0.0 { lit.tri3(t[0], t[1], t[2]); } else { lit.tri3(t[1], t[0], t[2]); }
    }
    lit.pop();
    b.pop();
    b.at(v(-X + 0.24, 0.0, mid), Quat::IDENTITY);
    b.with(brass());
    b.lathe(&[(0.0, 0.0), (0.135, 0.0), (0.130, 0.02), (0.110, 0.03), (0.110, 0.56), (0.140, 0.58), (0.140, 0.62), (0.10, 0.62)], 18, true);
    b.at(v(0.0, 0.50, 0.0), Quat::IDENTITY);
    plant(&mut b, Green::Snake, 0.55, 0x7fa9a4, 21);
    b.pop();
    b.pop();
    // The number of the floor, as high as somebody's ambition in 1998.
    west(1.35).pen(&mut b, 0.0, 1.55, 0.004);
    b.with(paint(0x8fb5b0));
    write(&mut b, "14", 1.30, 0.20, 0.0);
    b.pop();

    // ---- Reception: slats, a ledge for elbows, somebody's flowers.
    let c = v(-9.65, 0.0, -3.6);
    b.at(c, Quat::from_rotation_y(-PI * 0.5));
    let half = 1.32;
    b.with(paint(0xe6dcc6));
    block(&mut b, (-half + 0.02, half - 0.02), (0.08, 1.05), (0.30, 0.36), 0.0);
    b.with(paint(0x7f8b8c));
    block(&mut b, (-half + 0.05, half - 0.05), (0.0, 0.08), (0.24, 0.33), 0.0);
    b.with(wood(0xc99e70));
    let n = 31;
    for i in 0..n {
        let x = (i as f32 / (n - 1) as f32 - 0.5) * (half * 2.0 - 0.08);
        block(&mut b, (x - 0.021, x + 0.021), (0.10, 1.04), (0.36, 0.385), 0.004);
    }
    for s in [-1.0f32, 1.0] {
        block(&mut b, (s * half - 0.025, s * half + 0.025), (0.0, 1.06), (-0.36, 0.385), 0.004);
    }
    b.with(wood(0xd8b283));
    block(&mut b, (-half - 0.04, half + 0.04), (1.05, 1.09), (0.10, 0.43), 0.008);
    grain(&mut b, (-half, half), (0.12, 0.41), 1.09, 0xd8b283);
    b.with(wood(0xd8b283));
    block(&mut b, (-half + 0.025, half - 0.025), (0.705, 0.74), (-0.38, 0.32), 0.006);
    // On the ledge: a bell, a book for guests, sweets, a lamp that is always on.
    b.at(v(-0.35, 1.09, 0.27), Quat::IDENTITY);
    b.with(paint(DARK)).cylinder(Vec3::ZERO, v(0.0, 0.012, 0.0), 0.052, 0.052, 16, true);
    b.with(brass());
    b.lathe(&rounded(&[(0.050, 0.014), (0.046, 0.036), (0.026, 0.056), (0.0, 0.060)], 8), 16, false);
    b.cylinder(v(0.0, 0.058, 0.0), v(0.0, 0.070, 0.0), 0.007, 0.009, 8, true);
    b.pop();
    b.at(v(0.10, 1.090, 0.27), Quat::from_rotation_y(0.06));
    b.with(cloth(0x8a4a42)).cube(v(0.0, 0.010, 0.0), v(0.150, 0.010, 0.108), 0.003);
    b.with(paint(PAPER));
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * 0.072, 0.024, 0.0), v(0.070, 0.006, 0.100), 0.003);
    }
    b.with(paint(0x7d8890));
    let mut r = Rng::new(88);
    for s in [-1.0f32, 1.0] {
        for i in 0..6 {
            b.at(v(s * 0.072 - 0.055, 0.0305, -0.070 + 0.026 * i as f32), Quat::from_rotation_x(-PI * 0.5));
            scrawl(&mut b, Vec3::ZERO, 0.09 * r.range(0.6, 1.0), 0.009, &mut r);
            b.pop();
        }
    }
    b.pop();
    b.at(v(0.46, 1.09, 0.27), Quat::IDENTITY);
    b.with(gloss(0x8fbcb8));
    b.lathe(&[(0.0, 0.0), (0.045, 0.0), (0.100, 0.052), (0.104, 0.056), (0.096, 0.056), (0.040, 0.008), (0.0, 0.008)], 16, true);
    for i in 0..13 {
        let a = i as f32 * 2.4;
        let q = v(a.cos(), 0.0, a.sin()) * 0.018 * (i as f32).sqrt();
        b.with(gloss([0xe0503a, 0xffb648, 0xf4ede0, 0x7fb56a][i % 4]));
        cushion(&mut b, q + v(0.0, 0.046 - 0.0016 * i as f32 + 0.012, 0.0), v(0.014, 0.010, 0.014), 2.2, 1);
    }
    b.pop();
    let at = v(1.08, 1.09, 0.25);
    b.at(at, Quat::IDENTITY);
    b.with(brass());
    b.lathe(&[(0.0, 0.0), (0.070, 0.0), (0.064, 0.012), (0.016, 0.024), (0.010, 0.050), (0.010, 0.19), (0.0, 0.195)], 14, false);
    b.with(paint(0xf0a078));
    b.lathe(&[(0.130, 0.175), (0.082, 0.330)], 18, false);
    b.lathe(&[(0.081, 0.330), (0.129, 0.175)], 18, false);
    b.pop();
    lit.push(b.xf);
    lit.at(at, Quat::IDENTITY);
    lit.with(Mat::glow(0xffa878, 1.25));
    lit.lathe(&[(0.1315, 0.175), (0.0835, 0.330)], 18, false);
    lit.with(Mat::glow(0xffe0b0, 2.6));
    lit.cylinder(v(0.0, 0.20, 0.0), v(0.0, 0.27, 0.0), 0.026, 0.026, 8, true);
    lit.pop();
    lit.pop();
    // Tulips. They were for somebody's last day, and she stayed.
    b.at(v(-0.98, 1.09, 0.26), Quat::IDENTITY);
    b.with(gloss(0x6f9fa8));
    b.lathe(&rounded(&[(0.034, 0.0), (0.058, 0.045), (0.042, 0.130), (0.050, 0.190)], 10), 14, false);
    b.with(paint(DARK)).disc(0.186, 0.048, 14, true);
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let out = v(a.cos(), 0.0, a.sin());
        let lean = 0.05 + 0.018 * i as f32;
        let top = out * lean + v(0.0, 0.42 - 0.012 * i as f32, 0.0);
        b.with(paint(0x7fae6a));
        b.tube(&[v(0.0, 0.15, 0.0), out * lean * 0.35 + v(0.0, 0.29, 0.0), top], &[0.0042; 3], 5, 1.0, Vec3::Z, false);
        b.with(paint([0xe8705a, 0xf2a65a, 0xf4d9c0][i % 3]));
        for k in 0..3 {
            let q = Quat::from_rotation_y(k as f32 * TAU / 3.0 + a) * v(0.010, 0.0, 0.0);
            cushion(&mut b, top + q + Vec3::Y * 0.020, v(0.015, 0.028, 0.015), 2.0, 1);
        }
        if i % 2 == 0 {
            leaf(&mut b, v(0.0, 0.17, 0.0), out + Vec3::Y * 1.7, out, 0.24, 0.032, 0.35, 0x86b574);
        }
    }
    b.pop();
    // Behind the ledge: a screen, a list, parcels for people who no longer work here.
    monitor(&mut b, v(-0.45, 0.74, 0.12), PI - 0.25, 0.42, 0x5d6b72);
    keyboard(&mut b, v(-0.38, 0.74, -0.20), PI, 0xe9e2d2);
    phone(&mut b, v(0.30, 0.74, -0.02), PI + 0.2, 0xe9dfc8);
    pile(&mut b, v(0.72, 0.74, -0.12), 9, 0.6, &mut r);
    for (x, y, w, h, d, c) in [(0.86f32, 0.0f32, 0.42f32, 0.30f32, 0.34f32, 0xcaa574), (0.90, 0.30, 0.30, 0.20, 0.26, 0xd9b98a), (0.42, 0.0, 0.32, 0.22, 0.30, 0xc09a68)] {
        b.with(paint(c)).cube(v(x, y + h * 0.5, 0.05), v(w * 0.5, h * 0.5, d * 0.5), 0.004);
        b.with(paint(0xefe3c0)).cube(v(x, y + h * 0.5, 0.05), v(0.022, h * 0.5 + 0.001, d * 0.5 + 0.001), 0.0);
    }
    b.pop();
    // The firm, in brass.
    let sign = Face::new(v(LOBBY - 0.05, 0.0, -3.6), Vec3::NEG_X);
    sign.pen(&mut b, 0.0, 2.42, 0.0);
    b.with(brass());
    write(&mut b, "PELL & ARDENT", 0.36, 0.135, 0.030);
    b.pop();
    b.with(wood(0xc49a68));
    b.beam(sign.at(-1.62, 2.145, 0.010), sign.at(1.62, 2.145, 0.010), 0.020, 0.018, Vec3::Y, 0.0);
    sign.pen(&mut b, 0.0, 1.98, 0.0);
    b.with(paint(0x4f7f7e));
    write(&mut b, "BREACH NOTICES", 0.165, 0.15, 0.012);
    b.pop();
    // Three chairs for people who are early. It has never needed four.
    for i in 0..3 {
        b.at(v(-11.9 + 0.62 * i as f32, 0.0, 8.0), Quat::IDENTITY);
        plain_chair(&mut b, 0xd9a560);
        b.pop();
    }

    // ---- The badge corner: grey paper from a roll, as in every photo of anybody who ever worked here.
    let (z0, z1) = (3.98f32, 6.82f32);
    let sheet: Vec<Vec3> = {
        let mut p = vec![v(-X + 0.30, 2.62, 0.0), v(-X + 0.30, 0.46, 0.0)];
        for i in 1..=7 {
            let a = PI * 0.5 * i as f32 / 7.0;
            p.push(v(-X + 0.30 + 0.46 * (1.0 - a.cos()), 0.46 - 0.455 * a.sin(), 0.0));
        }
        p.push(v(-10.95, 0.005, 0.0));
        p
    };
    b.with(paint(0xaeb8b9));
    for q in sheet.windows(2) {
        b.quad(q[0].with_z(z1), q[1].with_z(z1), q[1].with_z(z0), q[0].with_z(z0));
    }
    b.with(paint(0x9aa5a7));
    b.quad(v(-X + 0.295, 2.62, z0), v(-X + 0.295, 0.0, z0), v(-X + 0.295, 0.0, z1), v(-X + 0.295, 2.62, z1));
    b.with(paint(0xd9d2c2)).cylinder(v(-X + 0.27, 2.66, z0 - 0.05), v(-X + 0.27, 2.66, z1 + 0.05), 0.055, 0.055, 12, true);
    for z in [z0 - 0.12, z1 + 0.12] {
        b.with(paint(0x5f7376));
        b.cylinder(v(-X + 0.27, 0.0, z), v(-X + 0.27, 2.66, z), 0.016, 0.014, 8, true);
        for k in 0..3 {
            let a = k as f32 / 3.0 * TAU + 0.5;
            b.cylinder(v(-X + 0.27, 0.42, z), v(-X + 0.27 + 0.24 * a.cos(), 0.01, z + 0.24 * a.sin()), 0.009, 0.009, 5, true);
        }
    }
    // Here, please.
    b.with(paint(0xf2c84a));
    for (dx, dz) in [(0.16f32, 0.025f32), (0.025, 0.16)] {
        mat(&mut b, -11.7 - dx, -11.7 + dx, 5.4 - dz, 5.4 + dz, 0.0085);
    }
    // The camera. It weighs as much as an intern.
    b.at(v(CAMERA.x, 0.0, CAMERA.z), Quat::from_rotation_y(-PI * 0.5));
    let y = CAMERA.y;
    b.with(wood(0xb07d4f));
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + PI;
        let foot = v(a.sin() * 0.40, 0.0, a.cos() * 0.40);
        let top = v(a.sin() * 0.055, y - 0.22, a.cos() * 0.055);
        b.beam(foot, foot.lerp(top, 0.62), 0.036, 0.020, Vec3::Y, 0.004);
        b.beam(foot.lerp(top, 0.45), top, 0.026, 0.030, Vec3::Y, 0.004);
        b.with(brass()).cube(foot.lerp(top, 0.60), v(0.026, 0.020, 0.026), 0.006);
        b.with(wood(0xb07d4f));
    }
    b.with(paint(0x5f7376)).cylinder(v(0.0, y - 0.24, 0.0), v(0.0, y - 0.165, 0.0), 0.080, 0.095, 14, true);
    b.with(gloss(0x66797d)).cube(v(0.0, y, -0.02), v(0.175, 0.155, 0.150), 0.022);
    b.with(cloth(0x8a5a48)).cube(v(0.0, y, -0.02), v(0.178, 0.105, 0.130), 0.010);
    b.with(gloss(0x55676c)).cube(v(0.0, y + 0.185, -0.02), v(0.075, 0.034, 0.090), 0.010);
    // The lens: a ring of brass, a deep blue eye.
    b.at(v(0.0, y, 0.13), Quat::from_rotation_x(PI * 0.5));
    b.with(gloss(0x4f6166));
    b.lathe(&[(0.105, 0.0), (0.105, 0.05), (0.090, 0.055), (0.090, 0.125), (0.098, 0.130), (0.098, 0.150), (0.074, 0.150), (0.066, 0.105)], 22, true);
    b.with(brass());
    b.lathe(&[(0.0915, 0.080), (0.0945, 0.085), (0.0945, 0.100), (0.0915, 0.105)], 22, true);
    b.with(gloss(0x3f6f9a)).disc(0.107, 0.068, 20, true);
    b.with(paint(0xbfe4f0));
    b.at(v(-0.024, 0.109, -0.026), Quat::IDENTITY);
    b.disc(0.0, 0.017, 10, true);
    b.pop();
    b.pop();
    // A dish for the flash, a crank, a bulb on a hose for whoever sits on the picture.
    b.with(steel(0xb9c2c4));
    b.tube(&[v(0.17, y + 0.02, 0.0), v(0.27, y + 0.10, 0.0), v(0.27, y + 0.32, 0.02)], &[0.009; 3], 6, 1.0, Vec3::Z, true);
    b.at(v(0.27, y + 0.35, 0.03), Quat::from_rotation_x(PI * 0.5));
    b.lathe(&rounded(&[(0.024, -0.03), (0.060, 0.0), (0.105, 0.050), (0.122, 0.095)], 8), 18, false);
    b.with(paint(0xf7f3e8));
    b.lathe(&rounded(&[(0.120, 0.095), (0.100, 0.050), (0.052, 0.004), (0.0, -0.004)], 8), 18, false);
    b.pop();
    b.with(gloss(0xe9f2ee));
    cushion(&mut b, v(0.27, y + 0.35, 0.065), Vec3::splat(0.026), 2.0, 2);
    b.with(brass());
    b.cylinder(v(-0.175, y - 0.02, -0.03), v(-0.225, y - 0.02, -0.03), 0.010, 0.010, 8, true);
    b.cylinder(v(-0.215, y - 0.02, -0.03), v(-0.215, y - 0.10, -0.03), 0.007, 0.007, 6, true);
    b.with(paint(0x8a4a42));
    let hose: Vec<Vec3> = (0..=16).map(|i| curve(&[v(-0.10, y - 0.15, 0.10), v(-0.18, y - 0.36, 0.14), v(-0.16, y - 0.62, 0.08), v(-0.22, y - 0.44, -0.02)], i as f32 / 16.0)).collect();
    b.tube(&hose, &[0.0052; 17], 5, 1.0, Vec3::Y, false);
    b.with(gloss(0xc4543f));
    cushion(&mut b, v(-0.22, y - 0.41, -0.03), v(0.028, 0.040, 0.028), 2.0, 2);
    // What it says on the back of the flash, for the victim.
    b.at(v(0.0, y - 0.235, 0.100), Quat::from_rotation_x(-0.15));
    note_with(&mut b, Vec3::ZERO, 0.115, 0xffe08a, &["SMILE", "OPTIONAL"]);
    b.pop();
    b.pop();
    // A white umbrella that makes everybody look rested.
    b.at(v(-10.05, 0.0, 7.10), Quat::from_rotation_y(-2.35));
    b.with(paint(0x5f7376));
    b.cylinder(Vec3::ZERO, v(0.0, 1.95, 0.0), 0.014, 0.012, 7, true);
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU;
        b.cylinder(v(0.0, 0.45, 0.0), v(0.32 * a.cos(), 0.01, 0.32 * a.sin()), 0.009, 0.009, 5, true);
    }
    b.at(v(0.0, 2.02, 0.0), Quat::from_rotation_x(PI * 0.5 + 0.35));
    b.with(paint(0xfbf7ec));
    b.lathe(&rounded(&[(0.46, 0.16), (0.36, 0.055), (0.20, 0.005), (0.0, -0.015)], 6), 8, true);
    b.with(paint(0xe6e2d6));
    b.lathe(&rounded(&[(0.0, -0.020), (0.20, 0.0), (0.36, 0.050), (0.46, 0.157)], 6), 8, true);
    b.pop();
    b.with(paint(0x5f7376)).cube(v(0.0, 1.98, 0.0), v(0.045, 0.045, 0.065), 0.010);
    b.pop();
    // The table with the machine that prints, laminates, and jams.
    b.at(v(-8.35, 0.0, 6.95), Quat::from_rotation_y(-PI * 0.5));
    b.with(wood(BIRCH));
    block(&mut b, (-0.50, 0.50), (0.705, 0.735), (-0.28, 0.28), 0.006);
    b.with(paint(0x9fabac));
    for (x, z) in [(-0.46f32, -0.24f32), (0.46, -0.24), (-0.46, 0.24), (0.46, 0.24)] {
        block(&mut b, (x - 0.016, x + 0.016), (0.0, 0.705), (z - 0.016, z + 0.016), 0.0);
    }
    b.with(paint(0xdfd8c8)).cube(v(-0.20, 0.835, 0.0), v(0.19, 0.10, 0.15), 0.014);
    b.with(paint(0x6f8a8c)).cube(v(-0.20, 0.800, 0.152), v(0.075, 0.012, 0.006), 0.0);
    b.with(paint(0xe0503a)).cube(v(-0.06, 0.900, 0.151), v(0.012, 0.012, 0.004), 0.003);
    for i in 0..5 {
        b.at(v(0.14 + 0.015 * i as f32, 0.739 + 0.004 * i as f32, 0.05 - 0.02 * i as f32), Quat::from_rotation_y(0.25 * i as f32 - 0.5) * Quat::from_rotation_x(-PI * 0.5));
        badge(&mut b, i);
        b.pop();
    }
    for i in 0..4 {
        b.with(cloth([0x5f918f, 0xe0b45e, 0xc4665a, 0x5f8fa8][i]));
        let x = 0.30 + 0.045 * i as f32;
        b.tube(&[v(x, 0.74, 0.20), v(x + 0.01, 0.735, 0.295), v(x - 0.005, 0.60, 0.300), v(x + 0.008, 0.46, 0.298)], &[0.006; 4], 5, 0.5, Vec3::X, true);
    }
    b.pop();
    // The last look: a mirror, and the advice of everybody before you.
    let m = Face::new(v(-X, 0.0, 3.28), Vec3::X);
    m.pen(&mut b, 0.0, 0.0, 0.0);
    b.with(wood(0xc49a68));
    block(&mut b, (-0.33, 0.33), (0.42, 2.02), (0.0, 0.028), 0.008);
    b.with(gloss(0xcfe0df));
    card(&mut b, v(0.0, 1.22, 0.030), 0.56, 1.50);
    b.with(paint(0xe6f1ee));
    b.quad(v(-0.20, 0.62, 0.0305), v(-0.10, 0.62, 0.0305), v(0.19, 1.72, 0.0305), v(0.09, 1.72, 0.0305));
    b.quad(v(-0.04, 0.62, 0.0305), v(-0.01, 0.62, 0.0305), v(0.25, 1.62, 0.0305), v(0.22, 1.62, 0.0305));
    note_with(&mut b, v(0.17, 1.84, 0.032), 0.12, 0xffc3a0, &["TEETH?"]);
    b.pop();

    // ---- Lockers between the corner and the desks. Nobody has the key to number nine.
    b.at(v(-7.55, 0.0, 5.15), Quat::from_rotation_y(PI * 0.5));
    b.with(paint(0x8fb0ac));
    block(&mut b, (-2.05, 2.05), (0.0, 1.20), (-0.20, 0.17), 0.006);
    for i in 0..10 {
        let x = -1.845 + 0.41 * i as f32;
        b.with(paint([0x9dbdb8, 0x97b7b2][i % 2]));
        block(&mut b, (x - 0.193, x + 0.193), (0.05, 1.17), (0.17, 0.190), 0.004);
        b.with(paint(0x6f918e));
        for k in 0..4 {
            card(&mut b, v(x, 1.02 + 0.026 * k as f32, 0.1912), 0.16, 0.009);
        }
        b.with(steel(0xc2cbcb)).cube(v(x + 0.15, 0.66, 0.196), v(0.010, 0.030, 0.008), 0.003);
        b.with(paint(PAPER));
        card(&mut b, v(x, 0.88, 0.1914), 0.13, 0.070);
        b.with(paint(INK));
        write_at(&mut b, v(x, 0.88, 0.1922), &(i + 1).to_string(), 0.045, 0.17);
    }
    b.pop();
    for (z, k, s, c) in [(4.30f32, Green::Cactus, 0.22f32, 0xd98c64), (6.55, Green::Spider, 0.30, 0xe9dcc0), (7.00, Green::Snake, 0.42, 0x7fa9a4)] {
        b.at(v(-7.55, 1.20, z), Quat::from_rotation_y(z));
        plant(&mut b, k, s, c, (z * 10.0) as u64);
        b.pop();
    }
    archive_box(&mut b, v(-7.56, 1.20, 3.33), PI * 0.5, "1998 A-K");
    archive_box(&mut b, v(-7.56, 1.20, 3.76), PI * 0.5, "1998 L-Z");
    lookouts(&mut b);
    directory(&mut b);

    // ---- Halvard's end.
    let keys = Face::new(v(-X, 0.0, -7.55), Vec3::X);
    keys.pen(&mut b, 0.0, 0.0, 0.0);
    b.with(wood(0xc9a06f));
    block(&mut b, (-0.45, 0.45), (1.24, 1.95), (0.0, 0.018), 0.006);
    b.with(paint(0x4f7675));
    block(&mut b, (-0.42, 0.42), (1.27, 1.92), (0.0, 0.022), 0.0);
    for row in 0..3 {
        for i in 0..7 {
            let (x, y) = (-0.33 + 0.11 * i as f32, 1.80 - 0.19 * row as f32);
            b.with(brass()).cylinder(v(x, y, 0.02), v(x, y, 0.05), 0.004, 0.004, 5, true);
            b.with(paint(PAPER));
            card(&mut b, v(x - 0.032, y - 0.020, 0.0225), 0.034, 0.024);
            b.with(paint(INK));
            let n = 1 + i + 7 * row;
            write_at(&mut b, v(x - 0.032, y - 0.020, 0.0230), &n.to_string(), 0.016, 0.16);
            // The hook of number 14 is empty, and has been for three years.
            if n == 14 {
                continue;
            }
            b.with(if (i + row) % 3 == 0 { steel(0xb9c2c4) } else { brass() });
            b.cylinder(v(x, y - 0.018, 0.036), v(x, y - 0.018, 0.041), 0.017, 0.017, 9, true);
            b.cube(v(x, y - 0.070, 0.0385), v(0.004, 0.038, 0.0025), 0.0);
            b.cube(v(x + 0.009, y - 0.098, 0.0385), v(0.007, 0.007, 0.0025), 0.0);
        }
    }
    b.pop();
    // The lantern on its hook. It is much older than the building.
    let hook = Face::new(v(-X, 0.0, -6.72), Vec3::X);
    b.with(paint(DARK));
    b.tube(&[hook.at(0.0, 2.02, 0.0), hook.at(0.0, 2.03, 0.16), hook.at(0.0, 1.98, 0.19)], &[0.009, 0.008, 0.007], 6, 1.0, Vec3::Y, true);
    b.at(hook.at(0.0, 1.98, 0.17), Quat::IDENTITY);
    lantern(&mut b, 0.0);
    b.pop();
    // A bucket on wheels, a mop, a broom, all of them upright.
    b.at(v(-12.45, 0.0, -8.45), Quat::IDENTITY);
    b.with(gloss(0xe0b23f));
    b.lathe(&[(0.0, 0.05), (0.14, 0.05), (0.18, 0.34), (0.19, 0.35), (0.17, 0.35), (0.13, 0.07), (0.0, 0.07)], 14, true);
    b.with(wood(0xc9a06a)).cylinder(v(0.05, 0.10, -0.05), v(0.12, 1.42, -0.32), 0.013, 0.013, 7, true);
    b.with(paint(DARK));
    for (x, z) in [(-0.10f32, -0.10f32), (0.10, -0.10), (-0.10, 0.10), (0.10, 0.10)] {
        cushion(&mut b, v(x, 0.028, z), Vec3::splat(0.028), 2.0, 1);
    }
    b.pop();
    b.at(v(-12.86, 0.0, -8.05), Quat::from_rotation_y(PI * 0.5));
    b.with(wood(0xc9a06a)).cylinder(v(0.0, 0.16, 0.0), v(0.0, 1.50, -0.02), 0.013, 0.013, 7, true);
    b.with(paint(0xb5493a)).cube(v(0.0, 0.15, 0.0), v(0.17, 0.022, 0.030), 0.006);
    b.with(paint(0xd9b877)).cube(v(0.0, 0.066, 0.0), v(0.165, 0.064, 0.024), 0.0);
    b.pop();
    // Red, and checked every year, by somebody.
    b.at(v(-10.35, 0.0, -Z + 0.14), Quat::IDENTITY);
    b.with(gloss(0xe0503a));
    b.at(v(0.0, 0.72, 0.0), Quat::IDENTITY);
    b.lathe(&rounded(&[(0.0, 0.0), (0.078, 0.004), (0.080, 0.05), (0.080, 0.36), (0.050, 0.430), (0.026, 0.450), (0.0, 0.452)], 14), 14, false);
    b.with(paint(DARK)).cube(v(0.0, 0.485, 0.02), v(0.018, 0.024, 0.050), 0.005);
    b.tube(&[v(0.02, 0.47, 0.02), v(0.10, 0.42, 0.05), v(0.095, 0.18, 0.06)], &[0.010, 0.010, 0.016], 6, 1.0, Vec3::Z, true);
    b.with(paint(PAPER));
    card(&mut b, v(0.0, 0.22, 0.0815), 0.070, 0.12);
    b.pop();
    b.pop();
    // The way out.
    exit_sign(&mut b, v(STAIRS.0, 2.36, -Z + 0.045), 0.0, 1.0);
    exit_sign(&mut b, v(LOBBY, 2.98, 0.55), PI * 0.5, -1.0);
    b.with(paint(0x8f9c9e));
    for z in [0.35f32, 0.75] {
        b.cylinder(v(LOBBY, 3.10, z), v(LOBBY, TOP, z), 0.005, 0.005, 4, false);
    }
    let up = Face::new(v(STAIRS.0 + 0.86, 0.0, -Z), Vec3::Z);
    up.pen(&mut b, 0.0, 1.62, 0.0);
    b.with(paint(0x5d8283)).cube(v(0.0, 0.0, 0.006), v(0.145, 0.17, 0.006), 0.003);
    b.with(paint(PAPER));
    write_at(&mut b, v(0.0, 0.085, 0.0135), "ROOF", 0.060, 0.16);
    // Four steps going up.
    b.at(Vec3::Z * 0.0135, Quat::IDENTITY);
    line(&mut b, &[(-0.10, -0.12), (-0.05, -0.12), (-0.05, -0.08), (0.0, -0.08), (0.0, -0.04), (0.05, -0.04), (0.05, 0.0), (0.10, 0.0)].map(|p: (f32, f32)| Vec2::new(p.0, p.1 + 0.02)), 0.008);
    b.pop();
    b.pop();
    // Nine switches, one for every row, and a request.
    let sw = Face::new(v(LOBBY - 0.05, 0.0, -5.75), Vec3::NEG_X);
    sw.pen(&mut b, 0.0, 0.0, 0.0);
    b.with(paint(0xe6dfcd)).cube(v(0.0, 1.38, 0.012), v(0.28, 0.12, 0.012), 0.006);
    for i in 0..9 {
        b.with(paint(if i == 8 { 0xffb648 } else { 0xfaf6ea }));
        b.cube(v(-0.224 + 0.056 * i as f32, 1.38, 0.028), v(0.018, 0.052, 0.007), 0.004);
    }
    b.with(paint(0xfaf4e2));
    card(&mut b, v(0.0, 1.62, 0.002), 0.50, 0.17);
    b.with(paint(INK));
    write_at(&mut b, v(0.0, 1.655, 0.003), "LAST ONE OUT?", 0.048, 0.16);
    write_at(&mut b, v(0.0, 1.585, 0.003), "LEAVE ONE ON.  H.", 0.036, 0.15);
    b.pop();

    // Something green at both ends of reception, because Halvard says so.
    for (x, z, k, s, c, seed) in [(-8.05f32, -1.95f32, Green::Monstera, 1.25f32, 0xe9dcc0, 31u64), (-8.05, -6.25, Green::Rubber, 1.65, 0xd98c64, 32), (-12.55, 2.55, Green::Rubber, 1.45, 0x7fa9a4, 33)] {
        b.at(v(x, 0.0, z), Quat::from_rotation_y(z));
        plant(&mut b, k, s, c, seed);
        b.pop();
    }
    b.finish()
}

/// Who else is in the house. Nobody has ever pressed thirteen.
fn directory(b: &mut Builder) {
    let f = Face::new(v(-X, 0.0, -4.78), Vec3::X);
    f.pen(b, 0.0, 1.58, 0.0);
    b.with(wood(0x9c6f49)).cube(v(0.0, 0.0, 0.010), v(0.40, 0.50, 0.010), 0.004);
    b.with(paint(0x55707a));
    card(b, v(0.0, 0.0, 0.0206), 0.76, 0.96);
    const HOUSE: [(&str, &str); 9] = [
        ("R", "ROOF: NO"), ("14", "BREACH NOTICES"), ("13", ""), ("12", "A DENTIST"), ("11", "HIS LAWYER"),
        ("9", "MAPS, SECOND HAND"), ("5", "SILENCE LTD."), ("2", "UMBRELLAS"), ("1", "THE CAT"),
    ];
    for (i, (n, who)) in HOUSE.iter().enumerate() {
        let y = 0.405 - 0.100 * i as f32;
        b.with(paint(if i == 1 { 0xffc46a } else { 0xf4ede0 }));
        b.at(v(-0.30, y, 0.0216), Quat::IDENTITY);
        write(b, n, 0.050, 0.17, 0.0);
        b.pop();
        b.at(v(-0.215 + long(who).max(0.0) * 0.5 * 0.040, y, 0.0216), Quat::IDENTITY);
        write(b, who, 0.040, 0.16, 0.0);
        b.pop();
    }
    b.pop();
}
/// Three views of the town on the back of the lockers, from the time when the firm still had taste.
fn lookouts(b: &mut Builder) {
    for (i, z) in [3.85f32, 5.15, 6.45].into_iter().enumerate() {
        let f = Face::new(v(-7.55 - 0.205, 0.0, z), Vec3::NEG_X);
        f.pen(b, 0.0, 0.66, 0.0);
        b.with(wood(0xc49a68)).cube(v(0.0, 0.0, 0.008), v(0.37, 0.47, 0.010), 0.004);
        let (sky, low) = [(0xf0c98fu32, 0x5f918fu32), (0xbfe0e2, 0xe59a7c), (0xf4dfc0, 0x5f8fa8)][i];
        b.with(paint(sky));
        card(b, v(0.0, 0.0, 0.0186), 0.68, 0.88);
        b.with(paint(low));
        card(b, v(0.0, -0.30, 0.0192), 0.68, 0.28);
        b.at(v(0.0, 0.0, 0.0198), Quat::IDENTITY);
        match i {
            0 => {
                // The bridge at six in the evening.
                b.with(paint(0xe0743f));
                spot(b, v(0.13, 0.12, 0.0), 0.115, 26);
                b.with(paint(0xfaf4e2));
                b.at(v(0.0, 0.0, 0.0006), Quat::IDENTITY);
                line(b, &[Vec2::new(-0.33, -0.16), Vec2::new(0.33, -0.16)], 0.010);
                for x in [-0.13f32, 0.16] {
                    line(b, &[Vec2::new(x, -0.22), Vec2::new(x, 0.22)], 0.011);
                    for k in 1..5 {
                        for s in [-1.0f32, 1.0] {
                            line(b, &[Vec2::new(x, 0.21 - 0.03 * k as f32), Vec2::new((x + s * 0.035 * k as f32).clamp(-0.33, 0.33), -0.155)], 0.0022);
                        }
                    }
                }
                b.pop();
            }
            1 => {
                // The wheel, which takes six minutes.
                b.with(paint(0xfaf4e2));
                let ring: Vec<Vec2> = (0..=36).map(|k| { let a = k as f32 / 36.0 * TAU; Vec2::new(a.cos(), a.sin()) * 0.215 + Vec2::Y * 0.06 }).collect();
                line(b, &ring, 0.007);
                for k in 0..6 {
                    let a = k as f32 / 6.0 * PI;
                    let d = Vec2::new(a.cos(), a.sin()) * 0.21;
                    line(b, &[Vec2::Y * 0.06 - d, Vec2::Y * 0.06 + d], 0.0032);
                }
                line(b, &[Vec2::new(-0.12, -0.22), Vec2::new(0.0, 0.06), Vec2::new(0.12, -0.22)], 0.007);
                for k in 0..12 {
                    let a = k as f32 / 12.0 * TAU;
                    b.with(paint([0xd4604c, 0xffc46a, 0x4f7f7e][k % 3]));
                    card(b, v(a.cos() * 0.215, a.sin() * 0.215 + 0.06, 0.0006), 0.036, 0.030);
                }
            }
            _ => {
                // The light on the headland. It has been painted since.
                b.with(paint(0x7fae90));
                b.tri3(v(-0.34, -0.17, 0.0), v(0.20, -0.17, 0.0), v(-0.12, -0.02, 0.0));
                for k in 0..5 {
                    b.with(paint(if k % 2 == 0 { 0xfaf4e2 } else { 0xd4604c }));
                    let (y0, y1) = (-0.06 + 0.062 * k as f32, -0.06 + 0.062 * (k + 1) as f32);
                    let w = |y: f32| 0.050 - 0.055 * (y + 0.06);
                    b.quad(v(-0.12 - w(y0), y0, 0.0006), v(-0.12 + w(y0), y0, 0.0006), v(-0.12 + w(y1), y1, 0.0006), v(-0.12 - w(y1), y1, 0.0006));
                }
                b.with(paint(0xffc46a));
                card(b, v(-0.12, 0.272, 0.0006), 0.046, 0.034);
                b.tri3(v(-0.095, 0.272, 0.0004), v(0.34, 0.175, 0.0004), v(0.34, 0.345, 0.0004));
                b.with(paint(0xd4604c));
                b.tri3(v(-0.158, 0.290, 0.0006), v(-0.082, 0.290, 0.0006), v(-0.12, 0.338, 0.0006));
            }
        }
        b.with(paint(0xfaf4e2));
        write_at(b, v(0.0, -0.355, 0.0010), ["THE BRIDGE", "THE WHEEL", "THE LIGHT"][i], 0.056, 0.17);
        b.pop();
        b.pop();
    }
}

/// A badge: a face, a name, and the wrong department. On the local XY plane.
fn badge(b: &mut Builder, i: usize) {
    b.with(gloss(0xfaf6ea)).cube(Vec3::ZERO, v(0.043, 0.027, 0.0015), 0.001);
    b.with(paint(0x5f918f));
    card(b, v(0.0, 0.021, 0.0018), 0.080, 0.008);
    b.with(paint(0xaeb8b9));
    card(b, v(-0.025, -0.003, 0.0018), 0.026, 0.034);
    b.with(paint([0xd9a583, 0x9c6b4a, 0xecc4a4, 0x7a5238, 0xe0b08c][i % 5]));
    spot(b, v(-0.025, 0.001, 0.0021), 0.0072, 10);
    b.with(paint([0x5a4038, 0xe0b45e, 0x46545c, 0xb5493a, 0x8a7fa8][i % 5]));
    card(b, v(-0.025, 0.0085, 0.0023), 0.015, 0.006);
    card(b, v(-0.025, -0.014, 0.0021), 0.020, 0.012);
    b.with(paint(0x8b929a));
    for k in 0..3 {
        card(b, v(0.013, 0.006 - 0.009 * k as f32, 0.0018), 0.040 - 0.008 * k as f32, 0.0036);
    }
}

/// An oil lantern, hanging from the origin. It is the same shape one meets again at night.
pub(super) fn lantern(b: &mut Builder, glow: f32) {
    let frame = steel(0x7f7668);
    b.with(frame);
    let bow: Vec<Vec3> = (0..=10).map(|i| { let a = PI * i as f32 / 10.0; v(0.085 * a.cos(), -0.115 + 0.112 * a.sin(), 0.0) }).collect();
    b.tube(&bow, &[0.005; 11], 5, 1.0, Vec3::Z, false);
    b.lathe(&[(0.0, -0.045), (0.030, -0.055), (0.038, -0.085), (0.092, -0.118), (0.096, -0.128), (0.0, -0.128)], 12, true);
    b.lathe(&[(0.0, -0.385), (0.100, -0.385), (0.104, -0.370), (0.090, -0.330), (0.070, -0.322), (0.0, -0.322)], 12, true);
    for i in 0..4 {
        let a = (i as f32 + 0.5) / 4.0 * TAU;
        let d = v(a.cos(), 0.0, a.sin()) * 0.086;
        b.cylinder(d - Vec3::Y * 0.125, d - Vec3::Y * 0.335, 0.0055, 0.0055, 5, false);
    }
    b.with(if glow > 0.0 { Mat::glow(0xffc36a, glow) } else { gloss(0xe9d6a6) });
    b.lathe(&rounded(&[(0.045, -0.322), (0.066, -0.270), (0.062, -0.200), (0.040, -0.135)], 8), 12, false);
}

/// Somebody in white running through a door, on green. It burns without any help from the building.
/// `way`: 1 the door is on the right, -1 on the left.
fn exit_sign(b: &mut Builder, at: Vec3, yaw: f32, way: f32) {
    for (back, side) in [(false, way), (true, -way)] {
        b.at(at, Quat::from_rotation_y(yaw + if back { PI } else { 0.0 }));
        if !back {
            b.with(paint(0xdfe6df)).cube(Vec3::ZERO, v(0.235, 0.118, 0.026), 0.006);
        }
        b.with(Mat::glow(0x36b57e, 0.95));
        card(b, v(0.0, 0.0, 0.0270), 0.44, 0.205);
        b.with(Mat::glow(0xf2fff6, 1.15));
        let s = side;
        let q = |x: f32, y: f32| Vec2::new(x * s, y);
        b.at(v(0.0, 0.0, 0.0278), Quat::IDENTITY);
        // The door, and light behind it.
        card(b, v(s * 0.135, 0.0, 0.0), 0.075, 0.165);
        b.with(Mat::glow(0x36b57e, 0.95));
        card(b, v(s * 0.135, 0.0, 0.0004), 0.052, 0.140);
        b.with(Mat::glow(0xf2fff6, 1.15));
        // Runs: head, body, one arm forward, one back, long legs.
        spot(b, v(s * 0.018, 0.062, 0.0), 0.0155, 10);
        line(b, &[q(0.008, 0.036), q(-0.012, -0.012)], 0.0105);
        line(b, &[q(0.008, 0.032), q(0.040, 0.016), q(0.060, 0.034)], 0.0058);
        line(b, &[q(0.002, 0.030), q(-0.034, 0.026), q(-0.046, -0.002)], 0.0058);
        line(b, &[q(-0.010, -0.014), q(0.022, -0.036), q(0.012, -0.076)], 0.0076);
        line(b, &[q(-0.014, -0.014), q(-0.034, -0.046), q(-0.076, -0.052)], 0.0076);
        // And an arrow, for whoever still asks.
        line(b, &[q(-0.190, 0.0), q(-0.120, 0.0)], 0.0085);
        line(b, &[q(-0.145, 0.026), q(-0.118, 0.0), q(-0.145, -0.026)], 0.0085);
        b.pop();
        b.pop();
    }
}

/// Boxes nobody walks through: from, to along x, from, to along z, how high.
pub(super) fn solid() -> Vec<([f32; 4], f32)> {
    vec![
        ([-10.06, -9.27, -4.96, -2.24], 1.1),
        ([-13.0, -12.60, -2.45, -2.05], 0.6),
        // The backdrop: one may stand on the paper, but not behind it.
        ([-13.0, -12.50, 3.75, 7.05], 2.6),
        ([-9.95, -9.20, 5.05, 5.75], 1.4),
        ([-10.25, -9.85, 6.90, 7.30], 1.9),
        ([-8.65, -8.05, 6.42, 7.48], 0.74),
        ([-7.77, -7.34, 3.08, 7.22], 1.2),
        ([-12.25, -10.30, 7.70, 8.40], 0.8),
        ([-13.0, -12.15, -8.95, -7.90], 1.0),
        ([-8.35, -7.65, -6.60, -5.95], 1.4),
        ([-8.30, -7.65, -2.20, -1.72], 1.2),
        ([-12.80, -12.30, 2.30, 2.80], 1.2),
    ]
}

/// Halvard's ladder: two steps short of the ceiling, and folded when `open` is false. It stands on
/// the origin, one climbs it looking along -Z.
pub(super) fn ladder(open: bool) -> Mesh {
    let mut b = Builder::new();
    let (h, w) = (2.05f32, 0.23f32);
    let lean = if open { 0.30 } else { 0.035 };
    for (s, z) in [(1.0f32, 1.0f32), (-1.0, -1.0)] {
        for x in [-1.0f32, 1.0] {
            b.with(wood(0xcfa871));
            b.beam(v(x * w * 1.12, 0.0, z * (0.06 + lean * h * 0.62)), v(x * w * 0.82, h, z * 0.03), 0.030, 0.062, Vec3::Z, 0.005);
        }
        for i in 0..7 {
            let t = (i as f32 + 1.0) / 7.6;
            let y = h * t;
            let at = v(0.0, y, z * lerp(0.06 + lean * h * 0.62, 0.03, t));
            let half = w * lerp(1.12, 0.82, t);
            if s > 0.0 {
                b.with(wood(0xd9b683)).cube(at, v(half, 0.012, 0.045), 0.004);
            } else if i % 2 == 0 {
                b.with(wood(0xcfa871)).cube(at, v(half, 0.018, 0.012), 0.004);
            }
        }
    }
    b.with(wood(0xd9b683)).cube(v(0.0, h + 0.012, 0.0), v(w * 0.92, 0.014, 0.095), 0.005);
    b.with(brass());
    for x in [-1.0f32, 1.0] {
        b.cylinder(v(x * w * 0.80, h - 0.05, -0.05), v(x * w * 0.80, h - 0.05, 0.05), 0.012, 0.012, 8, true);
    }
    if open {
        // A cord, so that it does not go further than it should.
        b.with(paint(0xd9d0b8));
        for x in [-1.0f32, 1.0] {
            let y = 0.75;
            let z = lerp(0.06 + lean * h * 0.62, 0.03, y / h);
            b.tube(&[v(x * w, y, z), v(x * w, y - 0.03, 0.0), v(x * w, y, -z)], &[0.005; 3], 4, 1.0, Vec3::Y, false);
        }
    }
    b.finish()
}
