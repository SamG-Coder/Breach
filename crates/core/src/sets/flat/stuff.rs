//! What things in the flat are made of, and how cloth, cords and leaves are cut.

use crate::math::*;
use crate::mesh::*;
use crate::sets::pen;
use glam::{Quat, Vec2, Vec3};

pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub fn w(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
pub fn yaw(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}

pub fn paint(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.8)
}
pub fn wood(c: u32) -> Mat {
    Mat::hex(c, layer::BEAM, 0.85).tint(1.30)
}
pub fn cloth(c: u32) -> Mat {
    Mat::hex(c, layer::CLOTH, 0.95).tint(1.18)
}
pub fn enamel(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.34)
}
pub fn steel(c: u32) -> Mat {
    Mat { metal: 0.75, ..Mat::hex(c, layer::NONE, 0.36) }
}

pub const PAPER: u32 = 0xf4ede0;
pub const STAMP: u32 = 0xff4b2e;
/// As dark as it gets by day. Black is kept for another room.
pub const DARK: u32 = 0x363a52;
pub const CARD: u32 = 0xc39a68;
/// The colours somebody with a small salary and good taste ends up with.
pub const TASTE: [u32; 9] = [0xb5563a, 0x3f6f73, 0xd3a24c, 0xefe4cc, 0x3d4d6e, 0x8ea58a, 0x8a3f3c, 0xd9917a, 0x6a5862];

// ---------------------------------------------------------------- Cloth

/// Cloth as a net of points. Every mesh of it has a colour of its own, and the light runs smoothly over
/// all of them. `up` says which side one sees; `lined` gives it the other one as well, a shade darker.
pub fn net(b: &mut Builder, p: &[Vec<Vec3>], up: &dyn Fn(Vec3) -> Vec3, lined: bool, mat: &dyn Fn(usize, usize) -> Mat) {
    let (n, m) = (p.len(), p[0].len());
    let at = |i: isize, j: isize| p[i.clamp(0, n as isize - 1) as usize][j.clamp(0, m as isize - 1) as usize];
    let slope = |i: usize, j: usize| {
        let (i, j) = (i as isize, j as isize);
        (at(i + 1, j) - at(i - 1, j)).cross(at(i, j + 1) - at(i, j - 1)).normalize_or(Vec3::Y)
    };
    let turned: f32 = (0..n * m).map(|k| slope(k / m, k % m).dot(up(p[k / m][k % m]))).sum();
    let s = if turned < 0.0 { -1.0 } else { 1.0 };
    // A fold is darker at its bottom than on its back.
    let deep = |i: usize, j: usize| {
        let (x, y) = (i as isize, j as isize);
        let around = (at(x + 2, y) + at(x - 2, y) + at(x, y + 2) + at(x, y - 2)) * 0.25;
        let wide = at(x + 2, y).distance(at(x - 2, y)).max(0.02);
        (around - at(x, y)).dot(slope(i, j) * s) / wide
    };
    let (du, dv) = (p[1][0].distance(p[0][0]), p[0][1].distance(p[0][0]));
    let before = b.ao;
    for side in 0..if lined { 2 } else { 1 } {
        let f = if side == 0 { s } else { -s };
        for i in 0..n - 1 {
            for j in 0..m - 1 {
                let c = mat(i, j);
                b.with(if side == 0 { c } else { c.tint(0.80) });
                let q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| {
                    let k = slope(i, j);
                    b.ao = before * (1.0 - (deep(i, j) * if side == 0 { 2.6 } else { -2.6 }).clamp(0.0, 0.55));
                    b.vert(p[i][j] - k * s * 0.004 * side as f32, k * f, w(i as f32 * du, j as f32 * dv))
                });
                if f > 0.0 {
                    b.quad_idx(q[0], q[1], q[2], q[3]);
                } else {
                    b.quad_idx(q[0], q[3], q[2], q[1]);
                }
            }
        }
    }
    b.ao = before;
}

/// Points along a bent line, all equally far apart.
pub fn even(path: &[Vec2], n: usize) -> Vec<Vec2> {
    let c: Vec<Vec3> = path.iter().map(|q| q.extend(0.0)).collect();
    let fine: Vec<Vec2> = (0..=240).map(|i| curve(&c, i as f32 / 240.0).truncate()).collect();
    let mut run = vec![0.0f32];
    for k in fine.windows(2) {
        run.push(run[run.len() - 1] + k[0].distance(k[1]));
    }
    let all = run[run.len() - 1];
    (0..=n)
        .map(|i| {
            let s = all * i as f32 / n as f32;
            let k = run.iter().position(|r| *r >= s).unwrap_or(fine.len() - 1).max(1);
            fine[k - 1].lerp(fine[k], saturate((s - run[k - 1]) / (run[k] - run[k - 1]).max(1e-6)))
        })
        .collect()
}

/// A blanket laid along a path that runs (z, y) from one hem to the other. `puff` is how far it stands
/// off, by the place along its width and along the path, both 0 to 1.
pub fn laid(path: &[Vec2], x: (f32, f32), nx: usize, ns: usize, puff: &dyn Fn(f32, f32) -> f32) -> Vec<Vec<Vec3>> {
    let line = even(path, ns);
    (0..=nx)
        .map(|i| {
            let u = i as f32 / nx as f32;
            (0..=ns)
                .map(|j| {
                    let t = (line[(j + 1).min(ns)] - line[j.saturating_sub(1)]).normalize_or(Vec2::X);
                    let q = line[j] + w(-t.y, t.x) * puff(u, j as f32 / ns as f32);
                    v(lerp(x.0, x.1, u), q.y, q.x)
                })
                .collect()
        })
        .collect()
}

/// A pillow, square with pulled corners and somewhat slept on.
pub fn pillow(b: &mut Builder, half: Vec3, seed: u32) {
    b.blob(3, |d| {
        let r = d.x.hypot(d.z);
        let (x, z) = if r > 1e-4 { (d.x / r, d.z / r) } else { (1.0, 0.0) };
        let out = lerp(1.0, 1.0 / x.abs().max(z.abs()), 0.86) * r.powf(0.72);
        let (x, z) = (x * out, z * out);
        let rim = (x.abs().max(z.abs()) * 0.72 + r * 0.28).min(1.0);
        let up = (1.0 - rim.powf(3.0)).max(0.0).powf(0.52);
        let crease = 0.10 * noise2(x * 2.1, z * 2.1, seed) + 0.05 * noise2(x * 5.0, z * 5.0, seed + 1);
        v(x * half.x, d.y.signum() * half.y * up * (1.0 + crease * 2.0), z * half.z)
    });
}

/// Something round and closed that hangs: rings from the top to the hem, `half` wide along Z and `thick`
/// along X at each height, with folds that open downwards.
pub fn hollow(b: &mut Builder, rings: &[(f32, f32, f32)], folds: f32, deep: f32, mat: &dyn Fn(usize, usize) -> Mat) {
    let n = 28;
    let rows: Vec<Vec<Vec3>> = rings
        .iter()
        .enumerate()
        .map(|(k, &(y, half, thick))| {
            let t = k as f32 / (rings.len() - 1) as f32;
            (0..=n)
                .map(|i| {
                    let a = i as f32 / n as f32 * TAU;
                    let wave = 1.0 + deep * t * (a * folds + 0.7 * (a * 2.0).sin()).cos();
                    v(a.sin() * thick * wave, y, a.cos() * half * (1.0 + 0.25 * (wave - 1.0)))
                })
                .collect()
        })
        .collect();
    net(b, &rows, &|p| v(p.x, 0.0, p.z * 0.2), true, mat);
}

/// A flat piece of cloth with any outline, on both sides of the local XY plane.
pub fn cut(b: &mut Builder, pts: &[Vec2], thick: f32) {
    b.at(Vec3::Z * thick, Quat::IDENTITY);
    pen::cut_out(b, pts);
    b.pop();
    let back: Vec<Vec2> = pts.iter().map(|p| w(-p.x, p.y)).collect();
    b.at(-Vec3::Z * thick, yaw(PI));
    pen::cut_out(b, &back);
    b.pop();
}

/// A bent rod or a cord.
pub fn rod(b: &mut Builder, pts: &[Vec3], r: f32) {
    let up = if (pts[1] - pts[0]).normalize_or(Vec3::Y).y.abs() > 0.9 { Vec3::Z } else { Vec3::Y };
    b.tube(pts, &vec![r; pts.len()], 7, 1.0, up, true);
}
/// A cord that sags between two ends.
pub fn cord(b: &mut Builder, p: Vec3, q: Vec3, sag: f32, r: f32) {
    let pts: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; p.lerp(q, t) - Vec3::Y * 4.0 * sag * t * (1.0 - t) }).collect();
    rod(b, &pts, r);
}

// ---------------------------------------------------------------- Paper and board

/// A book lying down, spine towards +Z.
pub fn book(b: &mut Builder, long: f32, thick: f32, deep: f32, c: u32) {
    let t = 0.0035;
    b.with(paint(c));
    b.cube(v(0.0, t * 0.5, 0.0), v(long * 0.5, t * 0.5, deep * 0.5), 0.0);
    b.cube(v(0.0, thick - t * 0.5, 0.0), v(long * 0.5, t * 0.5, deep * 0.5), 0.0);
    b.cube(v(0.0, thick * 0.5, deep * 0.5 - t * 0.5), v(long * 0.5, thick * 0.5, t * 0.5), 0.0);
    b.with(paint(0xe9dfc8)).cube(v(0.0, thick * 0.5, -0.002), v(long * 0.5 - 0.004, thick * 0.5 - t, deep * 0.5 - 0.004), 0.0);
    // Something on the spine.
    let ink = if c == 0xefe4cc { 0x8a3f3c } else { 0xefe4cc };
    b.with(paint(ink)).cube(v(-long * 0.10, thick * 0.5, deep * 0.5), v(long * 0.20, (thick * 0.18).min(0.006), 0.0008), 0.0);
}

/// Books in a pile, as high as they come. Returns the height.
pub fn pile(b: &mut Builder, r: &mut Rng, n: usize) -> f32 {
    let mut y = 0.0;
    for _ in 0..n {
        let (long, thick, deep) = (r.range(0.18, 0.27), r.range(0.014, 0.042), r.range(0.13, 0.19));
        b.at(v(r.s() * 0.014, y, r.s() * 0.014), yaw(r.s() * 0.22 + if r.chance(0.2) { PI } else { 0.0 }));
        book(b, long, thick, deep, *r.pick(&TASTE));
        b.pop();
        y += thick + 0.0005;
    }
    y
}

/// Books standing side by side from `x0` on, spines towards +Z, as many as fit before `x1`.
pub fn row(b: &mut Builder, r: &mut Rng, x0: f32, x1: f32, high: f32) {
    let mut x = x0;
    loop {
        let (t, h, d) = (r.range(0.014, 0.044), high * r.range(0.72, 1.0), r.range(0.13, 0.18));
        if x + t > x1 {
            break;
        }
        b.at(v(x + t, 0.0, 0.18 - d * 0.5 - r.f() * 0.02), Quat::from_rotation_z(PI * 0.5));
        b.at(v(h * 0.5, 0.0, 0.0), Quat::IDENTITY);
        book(b, h, t, d, *r.pick(&TASTE));
        b.pop();
        b.pop();
        x += t + 0.0008;
    }
}

/// A crate of slats, open at the front.
pub fn slats(b: &mut Builder, wide: f32, high: f32, deep: f32, c: u32) {
    let t = 0.009;
    for i in 0..3 {
        let y = high * (i as f32 + 0.5) / 3.0;
        let h = high / 6.0 - 0.004;
        b.with(wood(c).tint([1.0, 0.92, 1.06][i]));
        for s in [-1.0f32, 1.0] {
            b.cube(v(s * (wide * 0.5 - t), y, 0.0), v(t, h, deep * 0.5), 0.002);
        }
        b.cube(v(0.0, y, -deep * 0.5 + t), v(wide * 0.5, h, t), 0.002);
    }
    for i in 0..4 {
        let z = deep * ((i as f32 + 0.5) / 4.0 - 0.5);
        b.with(wood(c).tint([0.96, 1.05, 0.90, 1.0][i]));
        for y in [t, high - t] {
            b.cube(v(0.0, y, z), v(wide * 0.5, t, deep / 8.0 - 0.003), 0.002);
        }
    }
}

// ---------------------------------------------------------------- Plants

pub fn pot(b: &mut Builder, r: f32, h: f32, c: u32) {
    b.with(paint(c));
    b.lathe(&[(0.0, 0.0), (r * 0.72, 0.0), (r * 0.94, h * 0.86), (r, h * 0.87), (r, h), (r * 0.88, h), (r * 0.86, h * 0.9)], 18, false);
    b.with(paint(0x5b4234)).disc(h * 0.90, r * 0.88, 14, true);
}

/// Big glossy leaves up one stem.
pub fn rubber_plant(b: &mut Builder, r: &mut Rng, foot: Vec3, high: f32, n: usize) {
    let stem: Vec<Vec3> = (0..=6).map(|i| { let t = i as f32 / 6.0; foot + v(0.06 * (t * 2.6).sin(), high * t, 0.04 * (t * 3.1).sin()) }).collect();
    b.with(paint(0x7b6244)).tube(&stem, &[0.013, 0.012, 0.011, 0.010, 0.009, 0.007, 0.004], 7, 1.0, Vec3::X, true);
    for i in 0..n {
        let t = 0.16 + 0.84 * i as f32 / (n - 1) as f32;
        let a = i as f32 * 2.399 + r.s() * 0.3;
        let d = v(a.cos(), lerp(0.30, 1.15, t * t), a.sin());
        b.with(paint([0x4f7d4e, 0x3d6a4a, 0x5f8f55][i % 3]));
        b.tuft(curve(&stem, t), d, Vec3::Y, high * lerp(0.36, 0.22, t) * r.range(0.9, 1.1), high * 0.062, -0.30);
    }
}

/// Long thin leaves that fall out of the pot all round.
pub fn spider_plant(b: &mut Builder, r: &mut Rng, foot: Vec3, long: f32) {
    for i in 0..26 {
        let a = i as f32 * 2.399;
        let up = r.range(0.5, 1.7);
        b.with(paint([0x7fae62, 0xb9cf8a, 0x6a9a58][i % 3]));
        b.tuft(foot, v(a.cos(), up, a.sin()), v(-a.cos() * 0.3, 1.0, -a.sin() * 0.3), long * r.range(0.75, 1.1), 0.0085, -0.62);
    }
}

/// A vine with leaves on both sides, along a line of points.
pub fn vine(b: &mut Builder, r: &mut Rng, pts: &[Vec3], out: Vec3, step: f32) {
    b.with(paint(0x6f8a4a));
    let fine: Vec<Vec3> = (0..=pts.len() * 4).map(|i| curve(pts, i as f32 / (pts.len() * 4) as f32)).collect();
    rod(b, &fine, 0.0028);
    let long: f32 = fine.windows(2).map(|q| q[0].distance(q[1])).sum();
    let n = (long / step) as usize;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let (p, q) = (curve(pts, t), curve(pts, (t + 0.03).min(1.0)));
        let along = (q - p).normalize_or(Vec3::NEG_Y);
        let side = along.cross(out).normalize_or(Vec3::X) * if i % 2 == 0 { 1.0 } else { -1.0 };
        b.with(paint([0x5c9a5a, 0x7db36a, 0x4a8650][r.below(3)]));
        b.tuft(p, side * 0.8 + along * 0.6 + out * 0.5, out, 0.070 * r.range(0.8, 1.25) * lerp(1.1, 0.7, t), 0.0200, -0.25);
    }
}

pub fn cactus(b: &mut Builder, h: f32) {
    b.with(paint(0x5d8f6c));
    b.spun(&[(0.0, 0.0), (h * 0.26, h * 0.10), (h * 0.33, h * 0.45), (h * 0.27, h * 0.82), (0.0, h)], 12);
    b.with(paint(0xf3e9d2));
    for i in 0..36 {
        let (a, t) = (i as f32 * 2.399, (i as f32 + 0.5) / 36.0);
        let q = h * 0.335 * (1.0 - (2.0 * t - 0.95).powi(2) * 0.9).max(0.05).sqrt();
        b.cube(v(a.cos() * q, h * (0.06 + 0.88 * t), a.sin() * q), Vec3::splat(0.0026), 0.0);
    }
    b.with(paint(0xe8798a));
    b.blob(1, |d| v(h * 0.05, h * 1.02, 0.0) + d * h * 0.10);
}

pub fn mug(b: &mut Builder, c: u32) {
    b.with(enamel(c));
    b.lathe(&[(0.0, 0.0), (0.036, 0.0), (0.041, 0.010), (0.042, 0.092), (0.037, 0.092), (0.036, 0.020), (0.0, 0.016)], 18, false);
    b.with(paint(0x6a4632)).disc(0.076, 0.0375, 16, true);
    b.with(enamel(c));
    b.tube(&[v(0.040, 0.076, 0.0), v(0.066, 0.072, 0.0), v(0.072, 0.048, 0.0), v(0.060, 0.026, 0.0), v(0.040, 0.022, 0.0)], &[0.0062; 5], 7, 1.0, Vec3::Z, true);
}
