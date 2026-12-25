//! Where one arrives: the gate high up in the south wall, a stair with a red carpet, and at its foot the
//! hall in which everybody takes a number. The origin is the Archive's own.

use super::cross::{pierced, plate_up};
use super::parts::*;
use super::shelves::{self, storey, CARPET};
use crate::math::*;
use crate::mesh::*;
use glam::{Quat, Vec2, Vec3};

/// The foot and the head of the stair, going south, and how high the landing lies.
pub const STAIR: (f32, f32) = (11.0, 25.0);
pub const TOP: f32 = 7.0;
/// Half the width of the stair and of the landing.
pub const WIDE: f32 = 3.6;
pub const LANDING: f32 = 5.0;
/// The south wall.
pub const SOUTH: f32 = 34.0;
/// Where the counter stands, and half its width.
pub const BOOTH: (Vec3, f32) = (Vec3::new(-6.9, 0.0, 4.4), 1.75);
/// One arch of the side walls.
pub const ARCH: f32 = 6.8;

/// The stair with its cheeks, the landing, and the railing one looks down from.
pub fn stair() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(3);
    let n = 35;
    let (run, rise) = ((STAIR.1 - STAIR.0) / n as f32, TOP / n as f32);
    for i in 0..n {
        let (z, y) = (STAIR.0 + run * i as f32, rise * (i + 1) as f32);
        b.with(stone(1).tint(if i % 2 == 0 { 1.04 } else { 0.96 }));
        case(&mut b, v(-WIDE, y - rise, z), v(WIDE, y, z + run), "t");
        b.with(stone(2));
        case(&mut b, v(-WIDE, y - rise, z), v(WIDE, y, z + run), "b");
        b.with(stone(0));
        plate_up(&mut b, [-WIDE, WIDE, z, z + 0.055], y + 0.003);
        // A rod of brass holds the carpet in every step.
        b.with(brass());
        b.cylinder(v(-CARPET - 0.12, y + 0.028, z + run - 0.03), v(CARPET + 0.12, y + 0.028, z + run - 0.03), 0.016, 0.016, 6, false);
    }
    // The cheeks, with a coping one could slide down on. Nobody ever has.
    for s in [-1.0f32, 1.0] {
        let x = s * (WIDE + 0.20);
        let (z0, z1) = (STAIR.0 - 0.3, STAIR.1);
        let y = |z: f32| TOP * saturate((z - STAIR.0) / (STAIR.1 - STAIR.0)) + 0.86;
        let side = |b: &mut Builder, x: f32, out: f32, low: f32| {
            let p = [v(x, low, z0), v(x, low, z1), v(x, y(z1), z1), v(x, y(z0), z0)];
            if out > 0.0 { b.quad(p[1], p[0], p[3], p[2]) } else { b.quad(p[0], p[1], p[2], p[3]) }
        };
        b.with(ashlar(1));
        side(&mut b, x + 0.20, 1.0, 0.0);
        side(&mut b, x - 0.20, -1.0, 0.0);
        b.with(stone(0));
        b.beam(v(x, y(z0) + 0.05, z0), v(x, y(z1) + 0.05, z1), 0.56, 0.14, Vec3::Y, 0.0);
        b.with(brass());
        for k in [-1.0f32, 1.0] {
            b.beam(v(x + k * 0.285, y(z0) + 0.05, z0), v(x + k * 0.285, y(z1) + 0.05, z1), 0.012, 0.045, Vec3::Y, 0.0);
        }
        // Posts at both ends, to put a lamp on.
        for (z, y) in [(STAIR.0 - 0.45, 0.0), (STAIR.1 + 0.1, TOP)] {
            b.at(v(x, y, z), Quat::IDENTITY);
            b.with(stone(1));
            b.cube(v(0.0, 0.13 - if y > 0.0 { 0.5 } else { 0.0 }, 0.0), v(0.48, 0.13 + if y > 0.0 { 0.5 } else { 0.0 }, 0.48), 0.02);
            b.with(stone(0));
            b.cube(v(0.0, 0.88, 0.0), v(0.38, 0.64, 0.38), 0.03);
            for a in 0..4 {
                b.at(Vec3::ZERO, turn(a as f32 * PI * 0.5));
                raised(&mut b, [-0.26, 0.26, 0.42, 1.36], 0.38, 0.03, 0.04, stone(1));
                b.pop();
            }
            b.with(stone(1));
            b.cube(v(0.0, 1.58, 0.0), v(0.47, 0.07, 0.47), 0.02);
            b.pop();
        }
    }
    // The landing: its edge, its front on both sides of the stair, its sides.
    let (l, z) = (LANDING, STAIR.1);
    b.with(ashlar(1));
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = if s < 0.0 { (-l, -WIDE) } else { (WIDE, l) };
        case(&mut b, v(x0, 0.0, z), v(x1, TOP - 0.3, SOUTH), "b");
        let p = [v(s * l, 0.0, z), v(s * l, 0.0, SOUTH), v(s * l, TOP - 0.3, SOUTH), v(s * l, TOP - 0.3, z)];
        if s > 0.0 { b.quad(p[1], p[0], p[3], p[2]) } else { b.quad(p[0], p[1], p[2], p[3]) }
    }
    b.with(stone(0));
    for (x0, x1, z0, z1) in [(-l - 0.12, -WIDE - 0.3, z - 0.12, z + 0.5), (WIDE + 0.3, l + 0.12, z - 0.12, z + 0.5), (-l - 0.12, -l + 0.4, z + 0.5, SOUTH), (l - 0.4, l + 0.12, z + 0.5, SOUTH)] {
        b.cube(v((x0 + x1) * 0.5, TOP - 0.15, (z0 + z1) * 0.5), v((x1 - x0) * 0.5, 0.15, (z1 - z0) * 0.5), 0.02);
    }
    let (nx, nz) = (7, 7);
    for i in 0..nx {
        for j in 0..nz {
            let (w, d) = (l * 2.0 / nx as f32, (SOUTH - z) / nz as f32);
            let (x, y) = (-l + w * i as f32, z + d * j as f32);
            b.at(Vec3::Y * TOP, Quat::IDENTITY);
            shelves::tile(&mut b, [x, x + w, y, y + d], stone(1).tint(r.range(0.86, 1.04)));
            b.pop();
        }
    }
    b.finish()
}

/// Balusters of stone under a rail, along X, `w` long.
pub fn balustrade(w: f32) -> Mesh {
    let mut b = Builder::new();
    let n = (w / 0.36).round() as i32;
    for i in 0..n {
        b.with(stone(0).tint(0.95));
        b.at(v(-w * 0.5 + w * (i as f32 + 0.5) / n as f32, 0.0, 0.0), Quat::IDENTITY);
        b.lathe(&[(0.09, 0.10), (0.05, 0.18), (0.10, 0.38), (0.05, 0.66), (0.08, 0.84)], 8, false);
        b.pop();
    }
    b.with(stone(1));
    b.cube(v(0.0, 0.05, 0.0), v(w * 0.5, 0.05, 0.15), 0.01);
    b.with(stone(0));
    b.cube(v(0.0, 0.92, 0.0), v(w * 0.5, 0.08, 0.17), 0.02);
    b.finish()
}

/// The south wall with the gate one came through, seen from the hall: it looks towards −Z. Behind the gate
/// is a night without a moon, and nobody has ever oiled it.
pub fn gate(half: f32, high: f32) -> Mesh {
    let mut b = Builder::new();
    b.at(v(0.0, 0.0, SOUTH), turn(PI));
    let (w, spring) = (2.3, TOP + 3.0);
    let arch = |x: f32| spring + (w * w - x * x).max(0.0).sqrt();
    b.with(ashlar(1));
    pierced(&mut b, [-half, half, 0.0, high], &[[-w, w, TOP, spring + w]], 0.0);
    let xs = |i: i32| (i as f32 / 8.0 - 1.0) * w;
    for i in 0..16 {
        let (p, q) = (xs(i), xs(i + 1));
        b.with(ashlar(1));
        b.quad(v(p, arch(p), 0.0), v(q, arch(q), 0.0), v(q, spring + w, 0.0), v(p, spring + w, 0.0));
        // Two leaves of green lacquer, a hand's breadth behind the wall.
        b.with(lacquer(1).tint(if i % 2 == 0 { 0.92 } else { 1.05 }));
        b.quad(v(p, TOP, -0.35), v(q, TOP, -0.35), v(q, arch(q), -0.35), v(p, arch(p), -0.35));
        b.with(stone(2));
        b.quad(v(q, arch(q), 0.0), v(p, arch(p), 0.0), v(p, arch(p), -0.35), v(q, arch(q), -0.35));
    }
    b.with(stone(2));
    b.quad(v(-w, TOP, 0.0), v(-w, TOP, -0.35), v(-w, spring, -0.35), v(-w, spring, 0.0));
    b.quad(v(w, TOP, -0.35), v(w, TOP, 0.0), v(w, spring, 0.0), v(w, spring, -0.35));
    // Bands and studs, and the crack between the leaves.
    b.with(brass());
    for y in [TOP + 0.35, TOP + 1.55, TOP + 2.75, TOP + 3.95] {
        let l = if y < spring { w } else { (w * w - (y - spring) * (y - spring)).max(0.0).sqrt() } - 0.04;
        plate(&mut b, [-l, l, y - 0.07, y + 0.07], -0.33);
        for i in -5..=5 {
            let x = i as f32 * 0.42;
            if x.abs() < l - 0.05 {
                round(&mut b, v(x, y, -0.30), 0.045, 7);
            }
        }
    }
    b.with(Mat { emissive: 0.35, ..paint(0x9fc4ff) });
    plate(&mut b, [-0.014, 0.014, TOP, spring + w - 0.02], -0.325);
    b.with(brass());
    for s in [-1.0f32, 1.0] {
        let ring: Vec<Vec3> = (0..=16).map(|i| i as f32 / 16.0 * TAU).map(|a| v(s * 0.34 + a.sin() * 0.15, TOP + 1.18 + a.cos() * 0.15, -0.28)).collect();
        b.tube(&ring, &[0.022; 17], 6, 1.0, Vec3::Z, false);
    }
    // An archivolt in three steps.
    for (o, t, z, m) in [(0.16f32, 0.32f32, 0.16f32, stone(0)), (0.42, 0.20, 0.10, stone(1)), (0.56, 0.08, 0.14, brass())] {
        let q = w + o;
        let mut line = vec![Vec2::new(-q, TOP), Vec2::new(-q, spring)];
        line.extend((1..14).map(|i| PI - i as f32 / 14.0 * PI).map(|a| Vec2::new(a.cos() * q, spring + a.sin() * q)));
        line.extend([Vec2::new(q, spring), Vec2::new(q, TOP)]);
        b.with(m);
        for k in line.windows(2) {
            b.beam(k[0].extend(z * 0.5), k[1].extend(z * 0.5), z, t, (k[1] - k[0]).normalize_or(Vec2::Y).perp().extend(0.0), 0.0);
        }
    }
    b.with(paint(INK));
    b.at(v(0.0, spring + w + 1.35, 0.13), Quat::IDENTITY);
    let l = width("WAY OUT") * 0.62 * 0.5 + 0.3;
    b.with(brass());
    case(&mut b, v(-l - 0.05, -0.56, -0.13), v(l + 0.05, 0.56, 0.0), "ftulr");
    b.with(paper(2));
    plate(&mut b, [-l, l, -0.51, 0.51], 0.004);
    b.with(paint(INK));
    b.at(Vec3::Z * 0.008, Quat::IDENTITY);
    write(&mut b, "WAY OUT", 0.60);
    b.pop();
    b.pop();
    bands(&mut b, half);
    b.pop();
    b.finish()
}

/// Mouldings that run round the hall.
fn bands(b: &mut Builder, half: f32) {
    for (y0, y1, out, k) in [(0.0f32, 0.45f32, 0.12f32, 2usize), (14.6, 14.85, 0.20, 1), (14.85, 15.05, 0.34, 0)] {
        b.with(stone(k));
        case(b, v(-half, y0, 0.0), v(half, y1, out), "ftu");
    }
}

/// One arch of the side walls, with the overflow in it: what no longer fits into the streets.
pub fn arch(seed: u64, high: f32) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    let half = ARCH * 0.5;
    let (w, foot, spring) = (2.35, 1.0, 9.2);
    let top = |x: f32| spring + (w * w - x * x).max(0.0).sqrt();
    b.with(ashlar(1));
    pierced(&mut b, [-half, half, 0.0, high], &[[-w, w, foot, spring + w]], 0.0);
    for i in 0..12 {
        let x = |i: i32| (i as f32 / 6.0 - 1.0) * w;
        let (p, q) = (x(i), x(i + 1));
        b.with(ashlar(1));
        b.quad(v(p, top(p), 0.0), v(q, top(q), 0.0), v(q, spring + w, 0.0), v(p, spring + w, 0.0));
        b.with(stone(3));
        b.quad(v(q, top(q), 0.0), v(p, top(p), 0.0), v(p, top(p), -0.6), v(q, top(q), -0.6));
        // The round head has a fan of lacquer in it.
        b.with(lacquer(2).tint(if i % 2 == 0 { 0.9 } else { 1.15 }));
        b.quad(v(p, spring, -0.10), v(q, spring, -0.10), v(q, top(q), -0.10), v(p, top(p), -0.10));
    }
    b.with(brass());
    round(&mut b, v(0.0, spring + 0.62, -0.07), 0.36, 16);
    b.with(paper(0));
    round(&mut b, v(0.0, spring + 0.62, -0.06), 0.28, 16);
    storey(&mut b, &mut r, [-w - 0.10, w + 0.10, foot + 0.04, spring - 0.05], (6, 14), 1, false);
    b.with(stone(0));
    for s in [-1.0f32, 1.0] {
        let x = s * (w + 0.14);
        case(&mut b, v(x - 0.16, foot, 0.0), v(x + 0.16, spring, 0.18), "flr");
        b.with(stone(0));
    }
    case(&mut b, v(-w - 0.42, foot - 0.16, 0.0), v(w + 0.42, foot + 0.04, 0.34), "ftulr");
    let line: Vec<Vec3> = (0..=14).map(|i| i as f32 / 14.0 * PI).map(|a| v(-a.cos() * (w + 0.14), spring + a.sin() * (w + 0.14), 0.09)).collect();
    for k in line.windows(2) {
        b.beam(k[0], k[1], 0.18, 0.32, Vec3::Z.cross((k[1] - k[0]).normalize()), 0.0);
    }
    b.with(stone(1));
    b.prism(&[Vec2::new(-0.24, spring + w - 0.10), Vec2::new(0.24, spring + w - 0.10), Vec2::new(0.36, spring + w + 0.62), Vec2::new(-0.36, spring + w + 0.62)], 0.0, 0.30);
    // Half a pillar at each end.
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = if s < 0.0 { (-half, -half + 0.42) } else { (half - 0.42, half) };
        let sides = if s < 0.0 { "ftr" } else { "ftl" };
        b.with(stone(0).tint(0.94));
        case(&mut b, v(x0, 0.0, 0.0), v(x1, 14.6, 0.24), sides);
        b.with(stone(1));
        let o = if s < 0.0 { (0.0, 0.09) } else { (-0.09, 0.0) };
        case(&mut b, v(x0 + o.0, 0.0, 0.0), v(x1 + o.1, 0.70, 0.36), sides);
        case(&mut b, v(x0 + o.0, 13.9, 0.0), v(x1 + o.1, 14.6, 0.36), &format!("{sides}u"));
        b.with(brass());
        for (y, t) in [(0.70f32, 0.07f32), (13.78, 0.12)] {
            case(&mut b, v(x0 + o.0 * 0.4, y, 0.0), v(x1 + o.1 * 0.4, y + t, 0.29), &format!("{sides}u"));
        }
    }
    bands(&mut b, half);
    b.finish()
}

/// The counter where one takes a number: a round booth under a hat like that of the lamps. Nobody is in it.
pub fn booth() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(14);
    let at = |a: f32, q: f32, y: f32| v(a.sin() * q, y, a.cos() * q);
    b.with(stone(2));
    b.lathe(&[(1.72, 0.0), (1.72, 0.16), (1.60, 0.20)], 32, true);
    b.with(lacquer(2));
    b.lathe(&[(1.50, 0.18), (1.50, 1.08)], 32, true);
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU;
        b.at(at(a, 1.50 * (PI / 12.0).cos() + 0.02, 0.0), turn(a));
        raised(&mut b, [-0.34, 0.34, 0.28, 1.00], 0.0, 0.045, 0.04, lacquer(1));
        b.with(brass());
        b.quad(v(0.0, 0.50, 0.050), v(0.12, 0.64, 0.050), v(0.0, 0.78, 0.050), v(-0.12, 0.64, 0.050));
        b.pop();
    }
    b.with(lacquer(0));
    b.lathe(&[(1.55, 1.06), (1.74, 1.08), (1.76, 1.13), (1.70, 1.17), (1.18, 1.17), (1.18, 1.02)], 32, true);
    b.with(brass());
    b.lathe(&[(1.745, 1.085), (1.785, 1.095), (1.785, 1.120), (1.745, 1.130)], 32, true);
    for i in 0..6 {
        let a = (i as f32 + 0.5) / 6.0 * TAU;
        b.at(at(a, 1.40, 1.15), Quat::IDENTITY);
        b.with(brass());
        b.lathe(&[(0.07, 0.0), (0.045, 0.06), (0.032, 0.12), (0.032, 1.48), (0.055, 1.54), (0.07, 1.62)], 8, false);
        b.pop();
    }
    // The band with the writing on it, twice round.
    let (y0, y1, q) = (2.76, 3.26, 1.62);
    b.with(paper(2));
    b.lathe(&[(q, y0), (q, y1)], 40, true);
    b.with(brass());
    for y in [y0, y1] {
        b.lathe(&[(q - 0.02, y - 0.03), (q + 0.035, y - 0.03), (q + 0.035, y + 0.03), (q - 0.02, y + 0.03)], 40, true);
    }
    b.with(lacquer(2));
    b.lathe(&[(q - 0.03, y1), (q - 0.03, y0)], 32, true);
    let h = 0.30;
    for side in [0.0f32, PI] {
        let text = "TAKE A NUMBER";
        let mut x = -width(text) * h * 0.5;
        for c in text.chars() {
            let step = (width(&format!("{c}")) + 1.0 / 9.0) * h;
            let a = side + (x + step * 0.5) / (q + 0.01);
            b.with(paint(INK));
            b.at(at(a, q + 0.012, (y0 + y1) * 0.5), turn(a));
            write(&mut b, &format!("{c}"), h);
            b.pop();
            x += step;
        }
    }
    // The hat.
    b.with(Mat { rough: 0.25, ..lacquer(1).tint(1.12) });
    b.lathe(&[(2.18, 3.22), (2.12, 3.34), (1.40, 3.78), (0.62, 4.04), (0.0, 4.10)], 32, false);
    b.with(Mat { emissive: 0.62, ..paint(0xffd38a) });
    b.lathe(&[(0.0, 4.00), (0.62, 3.94), (1.40, 3.68), (2.18, 3.22)], 32, false);
    b.with(brass());
    b.lathe(&[(2.15, 3.185), (2.21, 3.20), (2.21, 3.245), (2.15, 3.26)], 32, true);
    b.at(v(0.0, 4.06, 0.0), Quat::IDENTITY);
    b.lathe(&[(0.12, 0.0), (0.06, 0.12), (0.17, 0.28), (0.17, 0.40), (0.05, 0.54), (0.0, 0.86)], 12, false);
    b.pop();
    // Its lamp, on a short stalk.
    b.with(brass());
    b.cylinder(v(0.0, 3.05, 0.0), v(0.0, 4.0, 0.0), 0.022, 0.022, 7, false);
    b.at(v(0.0, 2.84, 0.0), Quat::IDENTITY);
    b.lathe(&[(0.11, 0.24), (0.12, 0.30), (0.05, 0.38), (0.0, 0.40)], 10, false);
    b.with(Mat { emissive: 2.6, ..paint(AMBER) });
    shelves::pear(&mut b, 0.0, 1.5);
    b.pop();
    // The machine with the numbers, and the strip that has been coming out of it since the paper was put in.
    let a = 0.72;
    b.at(at(a, 1.46, 1.17), turn(a));
    b.with(Mat { rough: 0.3, ..paint(0xb02a26) });
    b.cube(v(0.0, 0.21, 0.0), v(0.16, 0.21, 0.15), 0.03);
    b.with(brass());
    b.cube(v(0.0, 0.20, 0.155), v(0.10, 0.022, 0.012), 0.004);
    round(&mut b, v(0.0, 0.32, 0.153), 0.045, 10);
    b.cylinder(v(0.17, 0.25, 0.0), v(0.24, 0.25, 0.0), 0.012, 0.012, 6, false);
    b.cylinder(v(0.24, 0.25, 0.0), v(0.24, 0.36, 0.02), 0.012, 0.012, 6, false);
    let strip: Vec<Vec3> = [v(0.0, 0.20, 0.16), v(0.0, 0.15, 0.27), v(0.0, -0.10, 0.37), v(0.01, -0.62, 0.36), v(0.02, -1.05, 0.40), v(0.03, -1.155, 0.56), v(0.10, -1.158, 0.86), v(-0.06, -1.158, 1.15), v(0.12, -1.158, 1.45), v(-0.02, -1.158, 1.80), v(0.30, -1.158, 2.06), v(0.16, -1.158, 2.40)].to_vec();
    let n = 60;
    let line: Vec<Vec3> = (0..=n).map(|i| curve(&strip, i as f32 / n as f32)).collect();
    for (i, w) in line.windows(2).enumerate() {
        let side = Vec3::X * 0.055;
        let up = (w[1] - w[0]).normalize_or(Vec3::Z).cross(Vec3::X);
        for (m, o) in [(paper(if i % 5 == 0 { 3 } else { 2 }), 0.0f32), (paint(0xd8cdb4), -0.002)] {
            let o = up * o;
            b.with(m);
            if o == Vec3::ZERO { b.quad(w[0] - side, w[1] - side, w[1] + side, w[0] + side) } else { b.quad(w[0] + side + o, w[1] + side + o, w[1] - side + o, w[0] - side + o) }
        }
    }
    b.pop();
    // Papers, a stamp, and a card that says all there is to say.
    for (a, h) in [(-0.35f32, 0.16f32), (-0.02, 0.30), (2.2, 0.22), (3.4, 0.36), (4.4, 0.18)] {
        b.at(at(a, 1.46, 1.17), turn(a));
        shelves::bundle(&mut b, &mut r, Vec3::ZERO, v(0.17, h, 0.14));
        b.pop();
    }
    b.at(at(0.33, 1.56, 1.17), turn(0.33) * Quat::from_rotation_x(-0.22));
    b.with(paper(2));
    b.cube(v(0.0, 0.13, 0.0), v(0.23, 0.13, 0.006), 0.0);
    b.with(paint(RED));
    b.at(v(0.0, 0.13, 0.009), Quat::IDENTITY);
    write(&mut b, "BACK SOON", 0.062);
    b.pop();
    b.pop();
    // A stool. It is still turned towards the door.
    b.with(lacquer(1));
    b.cylinder(v(0.2, 0.18, 0.1), v(0.2, 0.74, 0.1), 0.04, 0.04, 8, false);
    b.with(cloth(0x74262a));
    b.at(v(0.2, 0.74, 0.1), Quat::IDENTITY);
    b.lathe(&[(0.0, 0.0), (0.22, 0.0), (0.24, 0.04), (0.20, 0.09), (0.0, 0.10)], 14, false);
    b.pop();
    b.finish()
}

/// The board that says whose turn it is. It hangs from the ceiling, its middle at the origin.
pub fn board(chain: f32) -> Mesh {
    let mut b = Builder::new();
    let (w, h) = (2.35, 0.62);
    b.with(lacquer(2));
    b.cube(Vec3::ZERO, v(w, h, 0.10), 0.03);
    b.with(brass());
    for y in [-h, h] {
        b.cube(v(0.0, y, 0.0), v(w + 0.05, 0.035, 0.13), 0.01);
    }
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * w, 0.0, 0.0), v(0.035, h + 0.03, 0.13), 0.01);
        b.cylinder(v(s * 1.8, h, 0.0), v(s * 1.8, chain, 0.0), 0.016, 0.016, 5, false);
    }
    for yaw in [0.0f32, PI] {
        b.at(Vec3::ZERO, turn(yaw));
        b.with(paint(0x10221e));
        plate(&mut b, [-w + 0.12, w - 0.12, -h + 0.12, h - 0.12], 0.104);
        b.with(Mat { emissive: 1.25, ..paint(0xffc56a) });
        b.at(v(0.0, 0.0, 0.110), Quat::IDENTITY);
        write(&mut b, "NOW SERVING 3", 0.46);
        b.pop();
        b.pop();
    }
    b.finish()
}

/// A bench for people who have time. `hat`: somebody had.
pub fn bench(hat: bool) -> Mesh {
    let mut b = Builder::new();
    for i in 0..4 {
        b.with(lacquer(if i % 2 == 0 { 0 } else { 1 }).tint(1.05));
        b.cube(v(0.0, 0.46, -0.20 + 0.125 * i as f32), v(1.65, 0.022, 0.054), 0.008);
    }
    for i in 0..3 {
        b.with(lacquer(if i % 2 == 0 { 1 } else { 0 }).tint(1.05));
        b.cube(v(0.0, 0.62 + 0.15 * i as f32, -0.29 - 0.025 * i as f32), v(1.65, 0.062, 0.018), 0.008);
    }
    for x in [-1.55f32, 0.0, 1.55] {
        b.with(brass());
        b.beam(v(x, 0.0, 0.18), v(x, 0.46, 0.18), 0.045, 0.045, Vec3::Z, 0.0);
        b.beam(v(x, 0.0, -0.30), v(x, 1.06, -0.36), 0.045, 0.045, Vec3::Z, 0.0);
        b.beam(v(x, 0.42, -0.30), v(x, 0.42, 0.22), 0.045, 0.045, Vec3::Y, 0.0);
        b.beam(v(x, 0.68, -0.30), v(x, 0.68, 0.18), 0.050, 0.030, Vec3::Y, 0.0);
        b.beam(v(x, 0.46, 0.17), v(x, 0.68, 0.17), 0.035, 0.035, Vec3::Z, 0.0);
    }
    if hat {
        b.at(v(-0.62, 0.483, 0.0), turn(0.5));
        b.with(paint(0x2b2f3a));
        b.lathe(&[(0.0, 0.0), (0.20, 0.0), (0.215, 0.012), (0.125, 0.022), (0.118, 0.10), (0.085, 0.145), (0.0, 0.155)], 18, false);
        b.with(paint(0x7a2a2a));
        b.lathe(&[(0.126, 0.022), (0.122, 0.055)], 18, true);
        b.pop();
        b.with(paint(0x2b2f3a));
        b.cylinder(v(-0.28, 0.49, 0.12), v(0.52, 0.50, -0.08), 0.030, 0.012, 7, true);
        b.tube(&[v(-0.28, 0.49, 0.12), v(-0.42, 0.49, 0.155), v(-0.47, 0.49, 0.10), v(-0.42, 0.49, 0.06)], &[0.014; 4], 6, 1.0, Vec3::Y, true);
    }
    b.finish()
}

/// Everything that has ever been kept. It has nine drawers, and two of them are empty.
pub fn kept() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(2);
    b.with(stone(0));
    b.cube(v(0.0, 0.09, 0.0), v(0.80, 0.09, 0.50), 0.02);
    b.with(stone(1));
    b.cube(v(0.0, 0.52, 0.0), v(0.55, 0.36, 0.32), 0.03);
    b.with(stone(0));
    b.cube(v(0.0, 0.92, 0.0), v(0.72, 0.05, 0.42), 0.02);
    b.with(lacquer(1));
    b.cube(v(0.0, 1.36, -0.02), v(0.52, 0.39, 0.26), 0.015);
    for i in 0..3 {
        for j in 0..3 {
            let (x, y) = (-0.48 + 0.32 * i as f32, 1.00 + 0.24 * j as f32);
            drawer(&mut b, &mut r, [x, x + 0.32, y, y + 0.235], 0.24, 0);
        }
    }
    b.with(lacquer(0));
    b.cube(v(0.0, 1.78, 0.0), v(0.60, 0.035, 0.33), 0.012);
    b.with(brass());
    b.prism(&[Vec2::new(-0.40, 1.815), Vec2::new(0.40, 1.815), Vec2::new(0.40, 2.13), Vec2::new(0.0, 2.30), Vec2::new(-0.40, 2.13)], -0.03, 0.03);
    b.with(paper(2));
    plate(&mut b, [-0.36, 0.36, 1.85, 2.11], 0.034);
    b.with(paint(INK));
    b.at(v(0.0, 1.98, 0.038), Quat::IDENTITY);
    write(&mut b, "KEPT", 0.19);
    b.pop();
    b.finish()
}

/// A lamp on a stalk, for the posts of the stair. The origin is its light, the foot of the stalk 0.75 m below.
pub fn standing() -> Mesh {
    let mut b = Builder::new();
    b.with(brass());
    b.lathe(&[(0.20, -0.75), (0.19, -0.70), (0.07, -0.62), (0.045, -0.50), (0.075, -0.40), (0.05, -0.33), (0.10, -0.27), (0.11, -0.22)], 12, false);
    for s in [-1.0f32, 1.0] {
        b.tube(&[v(s * 0.05, -0.34, 0.0), v(s * 0.21, -0.26, 0.0), v(s * 0.24, -0.02, 0.0), v(s * 0.20, 0.16, 0.0)], &[0.013; 4], 6, 1.0, Vec3::Z, false);
    }
    b.with(Mat { rough: 0.25, ..lacquer(1).tint(1.15) });
    b.lathe(&[(0.36, 0.115), (0.345, 0.135), (0.20, 0.235), (0.085, 0.275), (0.0, 0.28)], 18, false);
    b.with(Mat { emissive: 0.75, ..paint(0xffd38a) });
    b.lathe(&[(0.0, 0.262), (0.085, 0.258), (0.20, 0.218), (0.36, 0.115)], 18, false);
    b.with(brass());
    b.lathe(&[(0.352, 0.100), (0.366, 0.107), (0.366, 0.120), (0.352, 0.127)], 18, true);
    b.at(v(0.0, 0.27, 0.0), Quat::IDENTITY);
    b.lathe(&[(0.05, 0.0), (0.03, 0.05), (0.06, 0.11), (0.0, 0.19)], 9, false);
    b.pop();
    b.with(Mat { emissive: 2.6, ..paint(AMBER) });
    shelves::pear(&mut b, 0.0, 1.0);
    b.finish()
}

/// Posts and red ropes for a queue: a line of points.
pub fn ropes(line: &[Vec3]) -> Mesh {
    let mut b = Builder::new();
    for p in line {
        b.at(*p, Quat::IDENTITY);
        b.with(brass());
        b.lathe(&[(0.0, 0.0), (0.17, 0.0), (0.165, 0.025), (0.05, 0.05), (0.026, 0.09), (0.024, 0.86), (0.045, 0.88), (0.050, 0.92), (0.030, 0.96), (0.0, 0.975)], 12, false);
        b.pop();
    }
    b.with(paint(RED));
    for w in line.windows(2) {
        let pts: Vec<Vec3> = (0..=10).map(|i| i as f32 / 10.0).map(|t| w[0].lerp(w[1], t) + Vec3::Y * (0.84 - 0.26 * (1.0 - (2.0 * t - 1.0).powi(2)))).collect();
        b.tube(&pts, &[0.022; 11], 6, 1.0, Vec3::Y, false);
    }
    b.finish()
}

/// Somebody brought a plant, a hundred years ago, and went home. It has climbed `h` metres since, towards
/// the light. It grows on z = 0.
pub fn plant(h: f32) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(77);
    b.with(paint(0xb05a3c));
    b.at(v(0.0, 0.0, 0.42), Quat::IDENTITY);
    b.lathe(&[(0.22, 0.0), (0.30, 0.40), (0.35, 0.42), (0.35, 0.50), (0.27, 0.50), (0.25, 0.40)], 14, true);
    b.with(paint(0x3b2a22));
    b.disc(0.44, 0.27, 14, true);
    b.pop();
    for k in 0..4 {
        let lean = r.s() * 0.5;
        let top = h * r.range(0.62, 1.0);
        let n = (top / 0.45) as usize;
        let line: Vec<Vec3> = (0..=n).map(|i| {
            let t = i as f32 / n as f32;
            let x = lean * 3.4 * t + 0.34 * (t * 7.0 + k as f32 * 1.9).sin() * t.sqrt();
            v(x, 0.42 + top * t, lerp(0.42, 0.10, saturate(t * 5.0)))
        }).collect();
        let thick: Vec<f32> = (0..=n).map(|i| lerp(0.030, 0.008, i as f32 / n as f32)).collect();
        b.with(paint(0x5d6b3a));
        b.tube(&line, &thick, 5, 1.0, Vec3::Z, false);
        for (i, w) in line.windows(2).enumerate() {
            for s in [-1.0f32, 1.0] {
                if r.chance(0.12) {
                    continue;
                }
                let p = w[0].lerp(w[1], r.f());
                let young = i as f32 / n as f32;
                b.with(paint(*r.pick(&[0x6fa843u32, 0x84bd4e, 0x5b9440])).tint(lerp(0.85, 1.15, young)));
                let d = v(s * r.range(0.6, 1.0), r.range(-0.7, 0.35), r.range(0.1, 0.4));
                b.tuft(p, d, Vec3::Z + Vec3::Y * 0.4, r.range(0.20, 0.34) * lerp(1.0, 0.7, young), r.range(0.06, 0.10), 0.25);
            }
        }
    }
    b.finish()
}
