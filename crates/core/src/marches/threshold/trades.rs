//! Those one needs, and where one finds them: the smith, the binder, the corporal, the notices.
//! Fronts face +Z.

use super::parts::*;
use crate::kit::*;
use crate::math::*;
use crate::mesh::*;
use glam::{Quat, Vec2, Vec3};

fn steel(k: f32) -> Mat {
    Mat { metal: 0.6, ..Mat::hex(0x8d98a8, layer::METAL, 0.45) }.tint(k)
}

// ---------------------------------------------------------------- Joss

/// Joss Ferrow's forge: a sail, a fire in a stone the giants dropped, the biggest anvil anybody has seen,
/// and on it the smallest tools.
pub fn forge() -> Thing {
    let mut s = Site::new();
    let b = &mut s.b;
    // The stone at the back, with a hole knocked into it for the fire.
    for (at, half, yaw, lean, seed) in [(v3(-2.75, 1.25, -2.9), v3(2.1, 1.75, 1.05), 0.03f32, 0.02f32, 301u64), (v3(2.35, 0.95, -2.9), v3(1.55, 1.45, 0.95), -0.05, -0.05, 302), (v3(0.15, 2.75, -3.05), v3(1.55, 0.55, 0.95), 0.0, 0.03, 303)] {
        b.at(at, turn(yaw) * tip(lean));
        fallen(b, half, 0.10, 0.97, seed);
        b.pop();
    }
    b.with(lime(BONE));
    b.cube(v3(0.05, 0.42, -2.75), v3(0.95, 0.42, 0.95), 0.05);
    b.with(giant(1.06));
    b.cube(v3(0.05, 0.86, -2.62), v3(1.02, 0.07, 1.02), 0.03);
    b.with(dab(0x231a1c));
    b.cube(v3(0.05, 1.50, -3.35), v3(0.85, 0.62, 0.30), 0.0);
    b.cube(v3(0.05, 0.945, -2.60), v3(0.80, 0.02, 0.72), 0.0);
    let mut r = Rng::new(4);
    for i in 0..30 {
        let a = i as f32 * 2.39996;
        let d = (i as f32 / 30.0).sqrt();
        let p = v3(0.05 + a.cos() * d * 0.66, 0.97 + 0.12 * (1.0 - d), -2.62 + a.sin() * d * 0.55);
        b.with(if r.chance(0.62) { Mat::glow(if d < 0.5 { 0xffb03a } else { 0xff5a1a }, 3.4) } else { dab(0x2c2024) });
        let k = r.range(0.07, 0.11);
        b.blob(0, |q| p + q * k);
    }
    s.fires.push((v3(0.05, 1.02, -2.62), 0.95));
    // A hood of plaster, and pots on top of one another as high as she could reach, which is high.
    b.with(lime(LIME));
    let hood = [(1.12f32, 0.98f32, 2.10f32), (0.98, 0.86, 2.45), (0.50, 0.50, 3.9), (0.42, 0.42, 5.3)];
    for w in hood.windows(2) {
        let q = |k: (f32, f32, f32), x: f32, z: f32| v3(0.05 + k.0 * x, k.2, -2.75 + k.1 * z);
        for (p, c) in [((-1.0, 1.0), (1.0, 1.0)), ((1.0, 1.0), (1.0, -1.0)), ((1.0, -1.0), (-1.0, -1.0)), ((-1.0, -1.0), (-1.0, 1.0))] {
            b.quad(q(w[0], p.0, p.1), q(w[0], c.0, c.1), q(w[1], c.0, c.1), q(w[1], p.0, p.1));
        }
    }
    b.with(dab(0x231a1c));
    b.quad(v3(-1.07, 2.10, -3.73), v3(1.17, 2.10, -3.73), v3(1.17, 2.10, -1.77), v3(-1.07, 2.10, -1.77));
    chimney(&mut s, v3(0.05, 5.0, -2.75), 1.25, 305);
    // ---- The anvil. It took nine people and a week, and then she turned it round because of the light.
    let b = &mut s.b;
    b.at(v3(-0.2, 0.0, 0.55), turn(0.16));
    b.with(giant(0.95));
    b.cube(v3(0.0, 0.10, 0.0), v3(0.95, 0.32, 0.62), 0.09);
    let iron = Mat { metal: 0.7, ..Mat::hex(0x4d5566, layer::METAL, 0.42) };
    b.with(iron);
    b.cube(v3(0.0, 0.50, 0.0), v3(0.78, 0.10, 0.48), 0.04);
    b.cube(v3(0.0, 0.66, 0.0), v3(0.46, 0.14, 0.30), 0.06);
    b.with(iron.tint(1.15));
    b.cube(v3(0.12, 0.95, 0.0), v3(0.98, 0.17, 0.38), 0.05);
    b.tube(&[v3(-0.80, 0.97, 0.0), v3(-1.20, 1.00, 0.0), v3(-1.58, 1.04, 0.0), v3(-1.80, 1.08, 0.0)], &[0.27, 0.20, 0.10, 0.015], 12, 1.0, Vec3::Y, true);
    b.with(iron.tint(1.7));
    b.cube(v3(0.12, 1.122, 0.0), v3(0.95, 0.006, 0.35), 0.0);
    // On it a square of felt, a hammer for people who mend watches, and whatever somebody brought this morning.
    b.with(Mat::hex(BRICK, layer::CLOTH, 0.95).tint(1.1));
    b.at(v3(0.22, 1.132, 0.03), turn(0.25));
    b.cube(Vec3::ZERO, v3(0.30, 0.006, 0.22), 0.0);
    small_hammer(b, v3(0.12, 0.022, 0.07), 0.9, 1.0);
    b.with(steel(1.1));
    for (i, x) in [-0.20f32, -0.155, -0.11, -0.065].into_iter().enumerate() {
        b.beam(v3(x, 0.014, -0.13), v3(x, 0.014, -0.02 - 0.012 * i as f32), 0.008, 0.008, Vec3::Y, 0.0);
        b.with(plank_mat(OCHRE));
        b.beam(v3(x, 0.014, -0.02 - 0.012 * i as f32), v3(x, 0.014, 0.06), 0.016, 0.014, Vec3::Y, 0.0);
        b.with(steel(1.1));
    }
    b.with(brass());
    b.at(v3(0.02, 0.012, -0.12), Quat::from_rotation_x(0.2));
    b.lathe(&[(0.0, 0.0), (0.05, 0.0), (0.05, 0.03), (0.03, 0.05), (0.0, 0.055)], 10, false);
    b.pop();
    b.pop();
    // A lens on an arm, because these eyes are not what they were.
    b.with(brass());
    b.tube(&[v3(0.92, 1.12, -0.22), v3(0.92, 1.42, -0.22), v3(0.74, 1.58, -0.12), v3(0.46, 1.50, 0.0)], &[0.014; 4], 6, 1.0, Vec3::Z, true);
    b.at(v3(0.38, 1.46, 0.03), Quat::from_rotation_x(0.5));
    b.lathe(&[(0.085, -0.010), (0.100, -0.010), (0.100, 0.010), (0.085, 0.010)], 14, true);
    b.with(Mat { emissive: 0.35, ..Mat::hex(0xcfeaf2, layer::NONE, 0.1) });
    b.disc(0.002, 0.087, 14, true);
    b.disc(-0.002, 0.087, 14, false);
    b.pop();
    s.block(v3(-0.1, 0.5, 0.0), v3(1.2, 0.75, 0.50));
    s.b.pop();
    // What she sits on.
    let b = &mut s.b;
    b.at(v3(-0.05, 0.0, -0.95), Quat::IDENTITY);
    b.with(Mat::hex(0x7a5a40, layer::BARK, 0.95).tint(1.4));
    b.lathe(&[(0.44, -0.05), (0.40, 0.58)], 12, false);
    b.with(beam_mat(0xb08d5f));
    b.disc(0.58, 0.40, 12, true);
    b.with(Mat::hex(INDIGO, layer::CLOTH, 0.95).tint(1.2));
    b.lathe(&[(0.30, 0.58), (0.38, 0.62), (0.34, 0.68), (0.0, 0.70)], 12, false);
    b.pop();
    // The big hammer stands in the corner. It holds up a flower pot, and it is good at that.
    b.at(v3(3.35, 0.0, 0.9), turn(-0.4));
    b.with(iron.tint(1.1));
    b.cube(v3(0.0, 0.42, 0.0), v3(0.62, 0.42, 0.42), 0.07);
    b.with(brass());
    b.cube(v3(0.0, 0.42, 0.0), v3(0.09, 0.435, 0.435), 0.02);
    b.with(beam_mat(POST));
    b.timber(v3(0.0, 0.80, 0.0), v3(0.0, 2.75, 0.0), 0.15);
    b.pop();
    s.pot(v3(3.62, 0.84, 1.02), 0.40, 1, 311);
    s.pot(v3(3.02, 0.84, 0.75), 0.34, 0, 312);
    s.block(v3(3.35, 0.7, 0.9), v3(0.68, 0.9, 0.55));
    // Bellows, and the trough where things cool down, people included.
    let b = &mut s.b;
    b.at(v3(1.75, 1.05, -2.0), turn(0.25) * tip(-0.08));
    for (y, up) in [(-0.17f32, 0.0f32), (0.20, 0.07)] {
        b.with(plank_mat(PLANK));
        b.beam(v3(-0.42, y - up, 0.0), v3(0.62, y + up, 0.0), 0.60, 0.055, Vec3::Y, 0.0);
    }
    b.with(Mat::hex(0xa8543a, layer::LEATHER, 0.8).tint(1.4));
    for k in 0..4 {
        b.lathe_at(v3(0.18, -0.15 + 0.085 * k as f32, 0.0), &[(0.30, 0.0), (0.37, 0.042), (0.30, 0.085)], 12);
    }
    b.with(iron);
    b.cylinder(v3(-0.45, 0.0, 0.0), v3(-0.95, -0.02, 0.0), 0.06, 0.04, 8, true);
    b.pop();
    b.with(beam_mat(POST));
    for z in [-2.25f32, -1.75] {
        b.timber(v3(2.0, 0.0, z), v3(2.0, 0.86, z), 0.12);
    }
    b.at(v3(-3.35, 0.0, 0.3), turn(PI * 0.5));
    b.with(giant(0.98));
    for (c, h) in [(v3(0.0, 0.32, 0.36), v3(1.05, 0.38, 0.09)), (v3(0.0, 0.32, -0.36), v3(1.05, 0.38, 0.09)), (v3(0.98, 0.32, 0.0), v3(0.09, 0.38, 0.30)), (v3(-0.98, 0.32, 0.0), v3(0.09, 0.38, 0.30))] {
        b.cube(c, h, 0.03);
    }
    b.with(still_water());
    b.quad(v3(-0.92, 0.56, 0.29), v3(0.92, 0.56, 0.29), v3(0.92, 0.56, -0.29), v3(-0.92, 0.56, -0.29));
    b.pop();
    s.block(v3(-3.35, 0.3, 0.3), v3(0.45, 0.5, 1.08));
    // On the wall her hammers, by size. There is a line under the largest, and the word NO.
    let b = &mut s.b;
    b.at(v3(-2.75, 2.05, -1.78), Quat::IDENTITY);
    b.with(plank_mat(0x8a5f3e));
    b.cube(Vec3::ZERO, v3(1.25, 0.42, 0.035), 0.01);
    for i in 0..9 {
        let k = 1.5 * 0.86f32.powi(i);
        let x = -1.02 + 0.255 * i as f32;
        b.with(iron);
        b.beam(v3(x, 0.24, 0.02), v3(x, 0.24, 0.09), 0.02, 0.02, Vec3::Y, 0.0);
        b.at(v3(x, 0.20 - 0.10 * k, 0.07), Quat::from_rotation_x(PI * 0.5));
        small_hammer(b, Vec3::ZERO, PI, k);
        b.pop();
    }
    b.pop();
    // A rack with what waits to be mended.
    b.at(v3(2.55, 0.0, -1.55), turn(-0.10));
    b.with(beam_mat(POST));
    for x in [-0.75f32, 0.75] {
        b.timber(v3(x, 0.0, 0.0), v3(x, 1.25, -0.22), 0.09);
    }
    b.timber(v3(-0.85, 1.02, -0.18), v3(0.85, 1.02, -0.18), 0.07);
    b.timber(v3(-0.85, 0.22, -0.04), v3(0.85, 0.22, -0.04), 0.07);
    for (i, l) in [1.25f32, 1.02, 1.42, 1.15].into_iter().enumerate() {
        blade(b, v3(-0.55 + 0.36 * i as f32, 0.06, 0.10), l, i);
    }
    b.pop();
    s.block(v3(2.4, 0.6, -2.4), v3(1.6, 1.4, 1.0));
    s.block(v3(-2.75, 1.2, -2.9), v3(2.15, 1.7, 1.1));
    s.block(v3(0.05, 1.2, -2.9), v3(1.1, 3.0, 1.1));
    // What everybody has to read first.
    s.b.at(v3(-2.15, 0.0, 2.55), turn(0.18));
    let b = &mut s.b;
    b.with(beam_mat(POST));
    for x in [-0.95f32, 0.95] {
        b.timber(v3(x, -0.2, -0.05), v3(x, 1.95, -0.05), 0.10);
    }
    b.at(v3(0.0, 1.48, 0.02), tip(0.02));
    board(b, &["BRING IT HERE.", "GENTLY."], 0.22, 0xe2cfa4, 0x5a2f24);
    b.pop();
    s.block(v3(0.0, 0.9, -0.05), v3(1.05, 1.1, 0.10));
    s.b.pop();
    s.shine(v3(0.05, 1.7, -1.5), 9.0, 20.0);
    settle(&mut s.b, 0, Vec2::ZERO, 0.03, 317);
    s.finish("forge", 500.0)
}

/// A hammer lying flat, its head towards -Z after a turn of `yaw`; at `k` = 1 it is as long as a hand.
fn small_hammer(b: &mut Builder, at: Vec3, yaw: f32, k: f32) {
    b.at(at, turn(yaw));
    b.with(plank_mat(OCHRE));
    b.beam(v3(0.0, 0.0, 0.10 * k), v3(0.0, 0.0, -0.10 * k), 0.018 * k, 0.014 * k, Vec3::Y, 0.0);
    b.with(steel(1.2));
    b.cube(v3(0.0, 0.0, -0.10 * k), v3(0.042, 0.015, 0.016) * k, 0.003);
    b.pop();
}

/// A blade leaning on a rack, point down.
fn blade(b: &mut Builder, at: Vec3, l: f32, kind: usize) {
    b.at(at, Quat::from_rotation_x(-0.17) * tip(0.03 * (kind as f32 - 1.5)));
    let w = [0.045, 0.038, 0.060, 0.042][kind];
    b.with(steel(1.35));
    b.prism(&[v2(0.0, 0.0), v2(w, 0.16), v2(w * 0.9, l * 0.80), v2(-w * 0.9, l * 0.80), v2(-w, 0.16)], -0.008, 0.008);
    b.with(steel(0.9));
    b.cube(v3(0.0, l * 0.42, 0.0), v3(w * 0.22, l * 0.36, 0.011), 0.0);
    b.with(brass());
    b.cube(v3(0.0, l * 0.81, 0.0), v3(0.13, 0.022, 0.026), 0.008);
    b.with(Mat::hex([BRICK, INDIGO, 0x4a3a30, OCHRE][kind], layer::LEATHER, 0.8).tint(1.3));
    b.cylinder(v3(0.0, l * 0.82, 0.0), v3(0.0, l * 0.97, 0.0), 0.021, 0.018, 8, false);
    b.with(brass());
    b.blob(1, |d| v3(0.0, l * 0.985, 0.0) + d * 0.032);
    b.pop();
}

// ---------------------------------------------------------------- Oona

/// Oona's bindery. The house has been crooked since it was built, so it stands in a press like everything
/// else she wants straight, and the best roof she knows how to make is a book.
pub fn bindery() -> Thing {
    let mut s = Site::new();
    let (w, d, h) = (3.3f32, 5.6f32, 7.2f32);
    let wall = lime(LIME);
    let shop = Hole { sill: true, ..Hole::arch(0.62, 1.55, 1.62, 0.72).at(0.88) };
    let front = [Hole::door(-0.88, 0x3c6a5e).size(0.92, 2.08), Hole { head: 0.0, ..shop }, Hole::window(0.0, 4.05).size(1.05, 1.35).lit(7.0).band(OCHRE)];
    volume(&mut s, Vec3::Z * -d * 0.5, &Volume { w, d, h, rim: 0.0, wall, soft: 0.12, holes: [&front, &[], &[Hole::window(0.0, 4.0)], &[]], ..Default::default() });
    // ---- The roof: an open book, face down, so that she does not lose the place.
    let b = &mut s.b;
    let (half, top, eave) = (w * 0.5 + 0.62, 10.35f32, 6.85f32);
    let (z0, z1) = (0.62f32, -d - 0.50);
    // The pages swell a little under the covers.
    let page = |t: f32| v2(half * 0.93 * t, lerp(top - 0.16, eave + 0.06, t) + 0.26 * (t * PI).sin());
    for e in [1.0f32, -1.0] {
        for i in 0..6 {
            let (p, q) = (page(i as f32 / 6.0), page((i + 1) as f32 / 6.0));
            // Both ends show the edges of the leaves: pale strokes that follow the swell.
            for (k, (z, face)) in [(z0 - 0.14, 1.0f32), (z1 + 0.14, -1.0)].into_iter().enumerate() {
                for j in 0..7 {
                    let (a, c) = (j as f32 / 7.0 * 0.62, (j + 1) as f32 / 7.0 * 0.62);
                    b.with(dab(if j % 2 == 0 { 0xfaf0d8 } else { 0xe2d3b2 }));
                    let down = |p: Vec2, t: f32| v3(e * p.x * (1.0 - t * 0.10), p.y - t * 1.05 - 0.02, z);
                    let o = [down(p, a), down(q, a), down(q, c), down(p, c)];
                    if (e > 0.0) == (face > 0.0) { b.quad(o[3], o[2], o[1], o[0]) } else { b.quad(o[0], o[1], o[2], o[3]) }
                }
                let _ = k;
            }
        }
        // The cover: boards under leather, brass on the corners, one line of gold all round.
        let (p, q) = (v2(0.10, top + 0.02), v2(half, eave));
        let along = (q - p).normalize();
        let up = v2(-along.y, along.x);
        let up = if up.y < 0.0 { -up } else { up };
        let on = |t: f32, o: f32, z: f32| { let c = p + (q - p) * t + up * o; v3(e * c.x, c.y, z) };
        let bow = |t: f32| 0.30 * (t * PI).sin();
        let n = 6;
        for i in 0..n {
            let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let slab = |b: &mut Builder, m: Mat, z: [f32; 2], o: [f32; 2]| {
                b.with(m);
                let (a, c) = ([on(t0, bow(t0) + o[1], z[0]), on(t1, bow(t1) + o[1], z[0]), on(t1, bow(t1) + o[1], z[1]), on(t0, bow(t0) + o[1], z[1])], [on(t0, bow(t0) + o[0], z[0]), on(t1, bow(t1) + o[0], z[0]), on(t1, bow(t1) + o[0], z[1]), on(t0, bow(t0) + o[0], z[1])]);
                if e > 0.0 { b.quad(a[0], a[1], a[2], a[3]) } else { b.quad(a[3], a[2], a[1], a[0]) }
                b.ao = 0.6;
                if e > 0.0 { b.quad(c[3], c[2], c[1], c[0]) } else { b.quad(c[0], c[1], c[2], c[3]) }
                b.ao = 1.0;
                // The two ends.
                if e > 0.0 { b.quad(c[0], c[1], a[1], a[0]) } else { b.quad(c[1], c[0], a[0], a[1]) }
                if e > 0.0 { b.quad(c[2], c[3], a[3], a[2]) } else { b.quad(c[3], c[2], a[2], a[3]) }
            };
            slab(b, Mat::hex(INDIGO, layer::LEATHER, 0.75).tint(1.25), [z0, z1], [0.0, 0.13]);
            for z in [z0 - 0.42, z1 + 0.42] {
                slab(b, dab(0xe6b652), [z + 0.035, z - 0.035], [0.12, 0.142]);
            }
        }
        for t in [0.90f32] {
            b.with(dab(0xe6b652));
            b.beam(on(t, bow(t) + 0.135, z0 - 0.42), on(t, bow(t) + 0.135, z1 + 0.42), 0.07, 0.02, up.extend(0.0) * v3(e, 1.0, 1.0), 0.0);
        }
        let edge = [on(1.0, 0.0, z0), on(1.0, 0.0, z1), on(1.0, 0.13, z1), on(1.0, 0.13, z0)];
        b.with(Mat::hex(INDIGO, layer::LEATHER, 0.75));
        if e > 0.0 { b.quad(edge[0], edge[1], edge[2], edge[3]) } else { b.quad(edge[3], edge[2], edge[1], edge[0]) }
        b.with(brass());
        for z in [z0, z1] {
            let s = (z1 - z0).signum() * if z == z0 { 1.0 } else { -1.0 };
            b.beam(on(0.86, bow(0.86) + 0.07, z + s * 0.24), on(1.0, 0.07, z + s * 0.24), 0.50, 0.17, up.extend(0.0) * v3(e, 1.0, 1.0), 0.0);
        }
    }
    // The spine with its five bands.
    let spine = |z: f32, r: f32, b: &mut Builder, m: Mat, l: f32| {
        b.with(m);
        b.tube(&[v3(0.0, top - 0.02, z), v3(0.0, top - 0.02, z - l)], &[r, r], 12, 0.72, Vec3::Y, true);
    };
    spine(z0 + 0.02, 0.36, b, Mat::hex(0x39467e, layer::LEATHER, 0.75).tint(1.2), z0 - z1 + 0.04);
    for i in 0..5 {
        let z = lerp(z0 - 0.35, z1 + 0.45, i as f32 / 4.0);
        spine(z, 0.42, b, Mat::hex(BRICK, layer::LEATHER, 0.75).tint(1.15), 0.15);
    }
    // A ribbon hangs out where she stopped reading.
    b.with(sailcloth(BRICK));
    for i in 0..5 {
        let at = |t: f32, x: f32| v3(x - 0.55 - 0.05 * (t * 6.0).sin(), lerp(8.6, 5.9, t), z0 - 0.10 + 0.05 * (t * 9.0).sin());
        let (t0, t1) = (i as f32 / 5.0, (i + 1) as f32 / 5.0);
        let q = [at(t1, -0.09), at(t1, 0.09), at(t0, 0.09), at(t0, -0.09)];
        b.quad(q[0], q[1], q[2], q[3]);
        b.quad(q[1], q[0], q[3], q[2]);
    }
    // ---- The press: a cheek on either side, two wooden screws across the front, turned as far as they go.
    b.with(beam_mat(0x8a5f3e));
    for e in [-1.0f32, 1.0] {
        for z in [0.36f32, -d - 0.2] {
            b.cube(v3(e * (w * 0.5 + 0.24), 3.15, z), v3(0.24, 3.55, 0.27), 0.05);
        }
        b.with(beam_mat(POST));
        for y in [0.55f32, 3.0, 6.1] {
            b.cube(v3(e * (w * 0.5 + 0.20), y, -d * 0.5), v3(0.17, 0.20, d * 0.5 + 0.35), 0.03);
        }
        b.with(beam_mat(0x8a5f3e));
    }
    for (y, turned) in [(3.05f32, 0.3f32), (6.15, 1.1)] {
        b.with(beam_mat(0xb98a5c));
        b.cylinder(v3(-w * 0.5 - 0.62, y, 0.36), v3(w * 0.5 + 0.72, y, 0.36), 0.115, 0.115, 12, true);
        // The thread.
        let turns = 15;
        let pts: Vec<Vec3> = (0..=turns * 8).map(|i| i as f32 / 8.0).map(|t| v3(lerp(-w * 0.5, w * 0.5, t / turns as f32), y + (t * TAU).cos() * 0.125, 0.36 + (t * TAU).sin() * 0.125)).collect();
        b.with(beam_mat(0x9a6f48));
        b.tube(&pts, &vec![0.030; pts.len()], 4, 1.0, Vec3::Y, false);
        b.with(beam_mat(0x8a5f3e));
        b.cylinder(v3(w * 0.5 + 0.50, y, 0.36), v3(w * 0.5 + 0.84, y, 0.36), 0.26, 0.26, 8, true);
        let a = v3(0.0, turned.cos(), turned.sin()) * 0.62;
        let c = v3(w * 0.5 + 0.68, y, 0.36);
        b.beam(c - a, c + a, 0.085, 0.085, Vec3::X, 0.01);
        b.cylinder(v3(-w * 0.5 - 0.80, y, 0.36), v3(-w * 0.5 - 0.48, y, 0.36), 0.24, 0.24, 8, true);
    }
    // ---- In the window: three books in vices, and the lamp that burns whatever the day.
    let sill = v3(0.62, 0.90, -0.36);
    let mut r = Rng::new(12);
    for (i, x) in [-0.50f32, -0.05, 0.42].into_iter().enumerate() {
        b.at(sill + v3(x, 0.0, r.s() * 0.05), turn(r.s() * 0.25));
        vice(b, [BRICK, 0x3c6a5e, OCHRE][i], 0.17 + 0.03 * i as f32);
        b.pop();
    }
    b.with(iron());
    b.beam(sill + v3(0.12, 1.58, 0.0), sill + v3(0.12, 1.30, 0.0), 0.016, 0.016, Vec3::X, 0.0);
    b.at(sill + v3(0.12, 1.32, 0.0), Quat::IDENTITY);
    lantern(b, 0.36, 8.0);
    b.pop();
    s.shine(sill + v3(0.1, 1.0, 0.35), 6.5, 6.0);
    // Four bars across, because books get about.
    let b = &mut s.b;
    b.with(dab(0x3c6a5e));
    for i in 0..4 {
        let x = 0.62 - 0.775 + 1.55 * (i as f32 + 0.5) / 4.0;
        b.cube(v3(x, 1.69, -0.05), v3(0.018, 0.81, 0.018), 0.0);
    }
    b.cube(v3(0.62, 1.69, -0.05), v3(0.775, 0.02, 0.022), 0.0);
    // Closed, and one sees that it is.
    b.at(v3(-0.88, 1.34, -0.20), tip(-0.05));
    b.with(dab(0x6a4a34));
    for e in [-1.0f32, 1.0] {
        b.beam(v3(e * 0.24, 0.16, 0.02), v3(0.0, 0.40, 0.0), 0.010, 0.010, Vec3::Z, 0.0);
    }
    board(b, &["CLOSED", "TILL", "THURSDAY"], 0.095, 0xf0e2c0, 0x8a2f24);
    b.pop();
    // What did not fit into the house.
    for (x, z, n, seed) in [(-1.62f32, 1.05f32, 7, 41u64), (1.55, 0.98, 9, 42), (1.98, 1.30, 4, 43)] {
        book_pile(&mut s.b, v3(x, 0.0, z), n, seed);
    }
    s.b.at(v3(-0.88, 0.0, 0.02), Quat::IDENTITY);
    book_pile(&mut s.b, v3(0.36, 0.015, 0.42), 3, 44);
    s.b.pop();
    // The sign over the street.
    let b = &mut s.b;
    b.with(iron());
    b.beam(v3(-w * 0.5 - 0.24, 5.05, 0.62), v3(-w * 0.5 - 0.24, 5.05, 1.62), 0.045, 0.045, Vec3::Y, 0.0);
    b.beam(v3(-w * 0.5 - 0.24, 4.60, 0.62), v3(-w * 0.5 - 0.24, 5.02, 1.25), 0.03, 0.03, Vec3::Y, 0.0);
    b.at(v3(-w * 0.5 - 0.24, 4.55, 1.18), turn(PI * 0.5));
    for e in [-1.0f32, 1.0] {
        b.with(iron());
        b.beam(v3(e * 0.26, 0.24, 0.0), v3(e * 0.26, 0.50, 0.0), 0.018, 0.018, Vec3::Z, 0.0);
        // A book standing open.
        b.with(Mat::hex(BRICK, layer::LEATHER, 0.8).tint(1.2));
        b.at(Vec3::ZERO, turn(-e * 0.42));
        b.cube(v3(e * 0.25, 0.0, 0.0), v3(0.25, 0.32, 0.025), 0.0);
        b.with(dab(0xfaf0d8));
        b.cube(v3(e * 0.24, 0.0, 0.045), v3(0.22, 0.28, 0.02), 0.0);
        b.pop();
    }
    b.pop();
    chimney(&mut s, v3(0.95, 8.9, -d + 0.9), 0.8, 45);
    s.ivy(&[(1.95, 0.4, -0.3, 0.42), (2.0, 1.1, -0.5, 0.42), (1.95, 1.8, -0.4, 0.36), (2.0, 0.9, -1.4, 0.5)], 46);
    s.pot(v3(-2.35, 0.0, 0.62), 0.42, 0, 47);
    s.block(v3(0.0, 3.5, -d * 0.5), v3(w * 0.5 + 0.50, 4.5, d * 0.5 + 0.02));
    for e in [-1.0f32, 1.0] {
        s.block(v3(e * (w * 0.5 + 0.24), 3.0, 0.36), v3(0.26, 4.0, 0.30));
    }
    settle(&mut s.b, 0, v2(0.010, 0.0), 0.05, 48);
    s.finish("bindery", 900.0)
}

/// A book of this colour standing in a small vice, `h` high.
fn vice(b: &mut Builder, c: u32, h: f32) {
    for e in [-1.0f32, 1.0] {
        b.with(plank_mat(0xa87a4e));
        b.cube(v3(e * 0.085, 0.10, 0.0), v3(0.022, 0.10, 0.17), 0.006);
        b.with(brass());
        b.cylinder(v3(-0.15, 0.13, e * 0.11), v3(0.17, 0.13, e * 0.11), 0.010, 0.010, 6, true);
        b.cylinder(v3(0.135, 0.13, e * 0.11), v3(0.165, 0.13, e * 0.11), 0.028, 0.028, 8, true);
    }
    b.with(Mat::hex(c, layer::LEATHER, 0.8).tint(1.25));
    b.cube(v3(0.0, h + 0.05, 0.0), v3(0.050, h, 0.125), 0.008);
    b.with(dab(0xfaf0d8));
    b.cube(v3(0.0, h + 0.06, 0.010), v3(0.036, h + 0.002, 0.120), 0.0);
    b.with(dab(0xe6b652));
    for y in [0.45f32, 0.95] {
        b.cube(v3(0.0, h * 2.0 * y, -0.003), v3(0.052, 0.006, 0.126), 0.0);
    }
}

pub fn book_pile(b: &mut Builder, at: Vec3, n: usize, seed: u64) {
    let mut r = Rng::new(seed);
    let mut y = 0.0;
    for _ in 0..n {
        let t = r.range(0.022, 0.048);
        let (w, d) = (r.range(0.13, 0.19), r.range(0.10, 0.14));
        b.at(at + v3(r.s() * 0.03, y + t, r.s() * 0.03), turn(r.f() * TAU));
        b.with(Mat::hex(*r.pick(&[BRICK, INDIGO, OCHRE, 0x3c6a5e, 0x6a4a6a, 0xcfc0a0]), layer::LEATHER, 0.8).tint(1.2));
        for e in [-1.0f32, 1.0] {
            b.cube(v3(0.0, e * (t - 0.004), 0.0), v3(w, 0.004, d), 0.0);
        }
        b.cube(v3(-w + 0.004, 0.0, 0.0), v3(0.005, t, d), 0.0);
        b.with(dab(0xfaf0d8));
        b.cube(v3(0.006, 0.0, 0.0), v3(w - 0.012, t - 0.008, d - 0.008), 0.0);
        b.pop();
        y += 2.0 * t;
    }
}

// ---------------------------------------------------------------- Corporal Pym

/// The keystone of the great arch. It came down on its point and has stood there since, and every blow the
/// Lamplighter has taken is scratched into it. There is still room for the other number.
pub fn keystone() -> Thing {
    let mut s = Site::new();
    let lean = 0.10f32;
    let (h, w0, w1, d) = (6.4f32, 1.95f32, 2.75f32, 2.1f32);
    s.b.at(v3(0.0, -0.5, 0.0), Quat::from_rotation_x(-lean) * tip(0.035));
    let slope = ((w1 - w0) / h).atan();
    let side = |e: f32| {
        let n = v3(e * slope.cos(), -slope.sin(), 0.0);
        (n, n.dot(v3(e * w0, 0.0, 0.0)))
    };
    let mut cuts = vec![(Vec3::NEG_Y, 0.0), (v3(0.03, 1.0, -0.02).normalize(), h), side(1.0), side(-1.0), (Vec3::Z, d), (Vec3::NEG_Z, d)];
    let chip = v3(0.8, 1.0, 0.7).normalize();
    cuts.push((chip, chip.dot(v3(w1, h, d)) - 0.85));
    let chip = v3(-0.9, 0.35, 0.8).normalize();
    cuts.push((chip, chip.dot(v3(-w0 - 0.2, 2.2, d)) + 0.42));
    let tones = [1.0f32, 1.02, 0.97, 0.99, 1.0, 0.96, 1.05, 1.04];
    s.b.hewn_worn(&cuts, 0.15, &|i, _, edge| giant(if edge { 1.10 } else { tones[i % 8] }));
    // A ring with rays: whatever it was for, it was at the top.
    let b = &mut s.b;
    let c = v3(0.0, 4.75, d + 0.02);
    b.with(giant(0.80));
    let disc: Vec<Vec3> = (0..24).map(|i| i as f32 / 24.0 * TAU).map(|a| c + v3(a.cos() * 1.02, a.sin() * 1.02, 0.0)).collect();
    b.facet(&disc, Vec3::Z);
    b.with(giant(1.08));
    for i in 0..24 {
        let at = |i: usize, r: f32| c + v3((i as f32 / 24.0 * TAU).cos() * r, (i as f32 / 24.0 * TAU).sin() * r, 0.05);
        b.beam(at(i, 1.05), at(i + 1, 1.05), 0.20, 0.16, Vec3::Z, 0.03);
    }
    b.blob(2, |q| c + q * v3(0.40, 0.40, 0.13));
    for i in 0..12 {
        // Three of the rays are gone.
        if [2, 7, 8].contains(&i) {
            continue;
        }
        let a = i as f32 / 12.0 * TAU + 0.13;
        let dir = v3(a.cos(), a.sin(), 0.0);
        b.beam(c + dir * 0.52 + Vec3::Z * 0.03, c + dir * 0.86 + Vec3::Z * 0.03, 0.11, 0.08, Vec3::Z, 0.02);
    }
    // The tally, in fives. Low down it is his, higher up he had a ladder.
    let marks = |b: &mut Builder, from: Vec2, to: Vec2, seed: u64, keep: &dyn Fn(Vec2) -> bool| {
        let mut r = Rng::new(seed);
        let (step, row) = (0.245f32, 0.235f32);
        let mut y = from.y;
        while y < to.y {
            let mut x = from.x + r.f() * 0.08;
            while x < to.x {
                let p = v2(x + r.s() * 0.012, y + r.s() * 0.012);
                if keep(p) {
                    b.with(giant(if r.chance(0.2) { 0.42 } else { 0.55 }));
                    let l = r.range(0.125, 0.155);
                    for k in 0..5 {
                        let (a, c) = if k < 4 {
                            let q = p.x + 0.036 * k as f32 + r.s() * 0.004;
                            (v2(q, p.y), v2(q + r.s() * 0.012, p.y + l))
                        } else {
                            (v2(p.x - 0.022, p.y + l * 0.22), v2(p.x + 0.13, p.y + l * 0.80))
                        };
                        let n = (c - a).perp().normalize() * 0.0055;
                        b.quad((a - n).extend(0.0), (a + n * -1.0 + n * 2.0).extend(0.0), (c + n).extend(0.0), (c - n).extend(0.0));
                    }
                }
                x += step;
            }
            y += row;
        }
    };
    let edge = |y: f32| lerp(w0, w1, y / h) - 0.26;
    b.at(Vec3::Z * (d + 0.006), Quat::IDENTITY);
    marks(b, v2(-2.4, 0.95), v2(2.4, 5.7), 71, &|p| p.x.abs() < edge(p.y) - 0.16 && (p - v2(0.07, 4.80)).length() > 1.32 && !(p.x < -1.35 && p.y < 2.75));
    b.pop();
    for e in [-1.0f32, 1.0] {
        b.at(v3(e * (w0 + 0.006), 0.0, 0.0), turn(e * PI * 0.5) * Quat::from_rotation_x(slope));
        marks(b, v2(-1.75, 0.95), v2(1.6, if e < 0.0 { 5.4 } else { 3.9 }), 72 + (e > 0.0) as u64, &|_| true);
        b.pop();
    }
    ladder(b, v3(1.45, 0.45, d + 1.05), v3(1.62, 5.6, d + 0.10), 0.46);
    s.b.pop();
    // His post: a desk to stand at, a book, a bell, a drum with numbers in it.
    s.b.at(v3(-1.05, 0.0, d + 1.15), turn(0.12));
    let b = &mut s.b;
    b.with(plank_mat(0x8a5f3e));
    b.cube(v3(0.0, 0.52, 0.0), v3(0.42, 0.52, 0.26), 0.01);
    b.at(v3(0.0, 1.10, 0.0), Quat::from_rotation_x(-0.22));
    b.cube(Vec3::ZERO, v3(0.50, 0.03, 0.34), 0.01);
    b.with(dab(0xfaf0d8));
    b.cube(v3(-0.10, 0.045, 0.0), v3(0.26, 0.016, 0.20), 0.01);
    b.with(dab(0x6a5a70));
    for k in 0..6 {
        b.cube(v3(-0.10, 0.063, -0.14 + 0.052 * k as f32), v3(0.21, 0.0006, 0.006), 0.0);
    }
    b.pop();
    b.with(beam_mat(POST));
    b.timber(v3(0.42, 1.04, -0.12), v3(0.42, 1.52, -0.12), 0.05);
    b.with(brass());
    b.at(v3(0.42, 1.46, 0.02), Quat::IDENTITY);
    b.lathe(&[(0.0, -0.02), (0.085, -0.10), (0.075, -0.05), (0.045, 0.02), (0.015, 0.045), (0.0, 0.05)], 10, false);
    b.pop();
    s.block(v3(0.0, 0.6, 0.0), v3(0.48, 0.8, 0.32));
    s.b.pop();
    // Two numbers. Only one of them ever has to be painted again.
    s.b.at(v3(-2.75, 0.0, d + 0.62), turn(0.42));
    let b = &mut s.b;
    b.with(beam_mat(POST));
    for x in [-0.72f32, 0.72] {
        b.timber(v3(x, -0.2, -0.05), v3(x, 2.05, -0.05), 0.09);
    }
    b.at(v3(0.0, 1.45, 0.0), Quat::IDENTITY);
    b.with(dab(SLATE));
    b.cube(Vec3::ZERO, v3(0.78, 0.55, 0.03), 0.01);
    b.with(beam_mat(0x8a5f3e));
    for e in [-1.0f32, 1.0] {
        b.beam(v3(-0.84, e * 0.56, 0.01), v3(0.84, e * 0.56, 0.01), 0.07, 0.08, Vec3::Z, 0.0);
        b.beam(v3(e * 0.80, -0.56, 0.01), v3(e * 0.80, 0.56, 0.01), 0.07, 0.08, Vec3::Z, 0.0);
    }
    b.with(dab(0xf6f0e0));
    for (y, t, k) in [(0.36f32, "STRUCK", 0.13f32), (0.12, "4,000,106", 0.18), (-0.14, "FELL", 0.13), (-0.37, "0", 0.18)] {
        b.at(v3(0.0, y, 0.0), Quat::IDENTITY);
        words(b, t, k, 0.036);
        b.pop();
    }
    b.pop();
    s.block(v3(0.0, 0.9, -0.05), v3(0.82, 1.1, 0.09));
    s.b.pop();
    s.block(v3(0.0, 3.0, -0.25), v3(2.25, 4.0, 2.25));
    s.finish("keystone", 900.0)
}

// ---------------------------------------------------------------- The notices

/// What is on a sheet of paper on the wall, besides writing.
#[derive(Clone, Copy, PartialEq)]
enum Picture {
    None,
    Blot,
    Crease,
    Hat,
    Bed,
    Key,
}

/// The wall with the bounties, five metres of it: whatever anybody wants killed, found, fixed or fetched.
pub fn notices() -> Thing {
    let mut s = Site::new();
    let b = &mut s.b;
    let half = 2.9f32;
    b.with(beam_mat(POST));
    for x in [-half - 0.08, 0.0, half + 0.08] {
        b.timber(v3(x, -0.2, 0.02), v3(x, 2.85, 0.02), 0.15);
    }
    b.with(plank_mat(0xa07850));
    for i in 0..5 {
        b.cube(v3(0.0, 0.68 + 0.36 * i as f32, 0.08), v3(half, 0.172, 0.03), 0.01);
    }
    awning(b, [-half - 0.15, half + 0.15], [3.12, 2.72], 1.05, [CREAM, CREAM]);
    b.at(v3(0.0, 2.52, 0.14), tip(-0.012));
    board(b, &["WANTED, ONE WAY OR ANOTHER"], 0.17, 0x4a3226, 0xffdf9a);
    b.pop();
    use Picture::*;
    let sheets: [(f32, f32, f32, f32, Picture, &str, bool); 17] = [
        (-2.45, 1.72, 0.30, 0.40, Blot, "BLOTS", false),
        (-1.72, 1.80, 0.24, 0.31, None, "LODGER", false),
        (-1.12, 1.66, 0.33, 0.43, Crease, "DOGEAR", false),
        (-0.36, 1.78, 0.25, 0.33, Bed, "FLAT FLOOR", false),
        (0.36, 1.70, 0.36, 0.46, Hat, "HIM", false),
        (1.13, 1.80, 0.25, 0.32, Key, "MY KEY", false),
        (1.78, 1.70, 0.29, 0.39, Blot, "BIG BLOT", true),
        (2.44, 1.78, 0.26, 0.33, None, "A FOURTH", false),
        (-2.52, 0.93, 0.24, 0.30, None, "SILENCE", false),
        (-1.90, 0.98, 0.27, 0.35, Crease, "CREASES", true),
        (-1.22, 0.90, 0.24, 0.29, Key, "CELLAR", false),
        (-0.62, 0.96, 0.24, 0.32, None, "DRUMMER", false),
        (0.04, 0.90, 0.25, 0.30, None, "TENOR", false),
        (0.72, 0.96, 0.28, 0.35, Blot, "BLOTS", true),
        (1.36, 0.92, 0.24, 0.30, Bed, "A PILLOW", false),
        (1.96, 0.97, 0.26, 0.34, None, "WITNESS", false),
        (2.54, 0.92, 0.22, 0.29, None, "CAT", false),
    ];
    let mut r = Rng::new(17);
    for (i, (x, y, w, h, what, title, paid)) in sheets.into_iter().enumerate() {
        b.at(v3(x, y, 0.118 + 0.003 * (i % 3) as f32), tip(r.s() * 0.09));
        paper(b, w, h, what, title, paid, &mut r);
        b.pop();
    }
    b.at(v3(-half - 0.08, 2.35, 0.10), Quat::IDENTITY);
    b.pop();
    wall_lamp(&mut s, v3(-1.45, 2.95, 0.20), 7.0, 8.0);
    s.block(v3(0.0, 1.4, 0.02), v3(half + 0.15, 1.6, 0.14));
    s.finish("notices", 140.0)
}

/// One notice: a sheet that curls at the foot, a word, a picture, lines of small print, a nail.
fn paper(b: &mut Builder, w: f32, h: f32, what: Picture, title: &str, paid: bool, r: &mut Rng) {
    let tone = *r.pick(&[0xf7ecd0u32, 0xefdfb8, 0xfbf4e2, 0xf1e4c4]);
    b.with(dab(tone).model(model::FOLIAGE));
    let v0 = b.mesh.verts.len();
    let z = |y: f32| 0.05 * smoothstep(-h * 0.2, -h, y).powi(2);
    for i in 0..4 {
        let (a, c) = (lerp(h, -h, i as f32 / 4.0), lerp(h, -h, (i + 1) as f32 / 4.0));
        b.quad(v3(-w, c, z(c)), v3(w, c, z(c)), v3(w, a, z(a)), v3(-w, a, z(a)));
        b.quad(v3(w, c, z(c) - 0.003), v3(-w, c, z(c) - 0.003), v3(-w, a, z(a) - 0.003), v3(w, a, z(a) - 0.003));
    }
    for v in &mut b.mesh.verts[v0..] {
        v.normal[3] = 0;
    }
    b.with(dab(INK));
    let k = (w * 1.75 / (title.chars().count() as f32 * 0.70)).min(0.115);
    b.at(v3(0.0, h * 0.74, 0.0), Quat::IDENTITY);
    words(b, title, k, 0.006);
    b.pop();
    let c = v3(0.0, h * 0.16, 0.008);
    let u = w * 0.52;
    let dark = dab(INK);
    match what {
        Picture::None => {}
        Picture::Blot => {
            b.with(dark);
            let o: Vec<Vec3> = (0..14).map(|i| (i as f32 / 14.0 * TAU, if i % 2 == 0 { 1.0 } else { 0.74 })).map(|(a, q)| c + v3(a.cos() * u * q, a.sin() * u * 0.8 * q, 0.0)).collect();
            b.facet(&o, Vec3::Z);
            b.with(dab(0xfff4d8));
            for e in [-1.0f32, 1.0] {
                b.facet(&(0..8).map(|i| i as f32 / 8.0 * TAU).map(|a| c + v3(e * u * 0.32 + a.cos() * u * 0.15, u * 0.15 + a.sin() * u * 0.19, 0.002)).collect::<Vec<_>>(), Vec3::Z);
            }
        }
        Picture::Crease => {
            for (i, (p, q, s)) in [((-1.0f32, -0.7f32), (0.1f32, -0.8f32), (-0.2f32, 0.9f32)), ((0.1, -0.8), (1.0, -0.3), (-0.2, 0.9)), ((-0.2, 0.9), (0.45, 0.35), (0.75, 1.1))].into_iter().enumerate() {
                b.with(dab([0x6a6278, 0x8d859a, 0x4a4258][i]));
                let at = |p: (f32, f32)| c + v3(p.0 * u, p.1 * u, 0.0);
                b.facet(&[at(p), at(q), at(s)], Vec3::Z);
            }
        }
        Picture::Hat => {
            // Everybody knows the hat, and the light under it.
            b.with(dark);
            b.facet(&[c + v3(-1.0, 0.30, 0.0) * u, c + v3(1.0, 0.30, 0.0) * u, c + v3(0.92, 0.46, 0.0) * u, c + v3(-0.92, 0.46, 0.0) * u], Vec3::Z);
            b.facet(&[c + v3(-0.48, 0.42, 0.0) * u, c + v3(0.48, 0.42, 0.0) * u, c + v3(0.42, 1.25, 0.0) * u, c + v3(-0.42, 1.25, 0.0) * u], Vec3::Z);
            b.facet(&[c + v3(-0.95, -1.0, 0.0) * u, c + v3(0.95, -1.0, 0.0) * u, c + v3(0.42, 0.10, 0.0) * u, c + v3(-0.42, 0.10, 0.0) * u], Vec3::Z);
            b.with(dab(0xe8a13a));
            for e in [-1.0f32, 1.0] {
                b.facet(&(0..6).map(|i| i as f32 / 6.0 * TAU).map(|a| c + v3(e * 0.18 + a.cos() * 0.09, 0.20 + a.sin() * 0.09, 0.02) * u).collect::<Vec<_>>(), Vec3::Z);
            }
        }
        Picture::Bed => {
            b.with(dark);
            for (p, q) in [((-1.0f32, -0.5f32), (-1.0f32, 0.7f32)), ((1.0, -0.5), (1.0, 0.25)), ((-1.0, -0.15), (1.0, -0.05)), ((-0.9, 0.12), (-0.35, 0.16))] {
                b.beam(c + v3(p.0, p.1, 0.0) * u, c + v3(q.0, q.1, 0.0) * u, 0.018, 0.004, Vec3::Z, 0.0);
            }
        }
        Picture::Key => {
            b.with(dark);
            let ring: Vec<Vec3> = (0..=10).map(|i| i as f32 / 10.0 * TAU).map(|a| c + v3(-0.55 + a.cos() * 0.35, a.sin() * 0.35, 0.0) * u).collect();
            for q in ring.windows(2) {
                b.beam(q[0], q[1], 0.016, 0.004, Vec3::Z, 0.0);
            }
            for (p, q) in [((-0.2f32, 0.0f32), (1.0f32, 0.0f32)), ((0.95, 0.0), (0.95, -0.35)), ((0.65, 0.0), (0.65, -0.28))] {
                b.beam(c + v3(p.0, p.1, 0.0) * u, c + v3(q.0, q.1, 0.0) * u, 0.018, 0.004, Vec3::Z, 0.0);
            }
        }
    }
    b.with(dab(0x8a7f8e));
    let from = if what == Picture::None { 0.46 } else { -0.34 };
    let n = if what == Picture::None { 7 } else { 3 };
    for k in 0..n {
        let y = h * (from - 0.17 * k as f32);
        let l = w * if k == n - 1 { r.range(0.2, 0.6) } else { r.range(0.68, 0.80) };
        b.quad(v3(-w * 0.8, y - 0.006, z(y) + 0.004), v3(-w * 0.8 + l * 2.0, y - 0.006, z(y) + 0.004), v3(-w * 0.8 + l * 2.0, y + 0.006, z(y) + 0.004), v3(-w * 0.8, y + 0.006, z(y) + 0.004));
    }
    if paid {
        b.at(v3(0.0, -h * 0.05, 0.016), tip(0.35));
        b.with(dab(0xd8402c));
        for e in [-1.0f32, 1.0] {
            b.cube(v3(0.0, e * 0.085, 0.0), v3(w * 0.84, 0.010, 0.002), 0.0);
            b.cube(v3(e * w * 0.84, 0.0, 0.0), v3(0.010, 0.095, 0.002), 0.0);
        }
        words(b, "PAID", 0.12, 0.002);
        b.pop();
    }
    b.with(iron());
    b.blob(0, |q| v3(0.0, h * 0.93, 0.012) + q * 0.016);
}
