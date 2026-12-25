//! What is carried at night: the weapons of the four disciplines in three steps, what friends and
//! strangers fight with, and things that give light.
//!
//! Modelled point up around the grip, which is the origin; +X is where the knuckles are. The three steps
//! tell their story from five metres away. The first is honest. The second comes from Joss Ferrow: red
//! and cream cord round the grip, the colours of the fire left in the steel, and her mark. The third is
//! Wicksteel: dark, with a line of light in it that can be turned up by a little wheel, like a lamp.

use crate::body::*;
use crate::cast::Gear;
use crate::math::*;
use crate::mesh::*;
use crate::people::haberdashery::*;
use crate::sdf::*;
use crate::tailor::*;
use glam::{Mat4, Quat, Vec2, Vec3};

/// Where the guard is and the blade begins.
const Y0: f32 = 0.075;

fn wood(c: u32) -> Mat {
    cloth(c)
}
fn iron() -> Mat {
    steel(0x7f7c7a, 0.50)
}
fn good() -> Mat {
    steel(0xb3bccd, 0.28)
}
fn keen() -> Mat {
    steel(0xeaeef6, 0.20)
}
fn dark() -> Mat {
    steel(0x343747, 0.34)
}
fn brass() -> Mat {
    steel(0xd9a441, 0.28)
}
/// The light in Wicksteel, in lamps and at the end of a wick.
fn wick() -> Mat {
    Mat::glow(0xffb648, 2.4)
}
/// The colours steel runs through in the fire, from the grip on: blue, plum, straw.
const TEMPER: [u32; 3] = [0x3f73b8, 0x86508a, 0xdaa64a];

// ---------------------------------------------------------------- What makes them a family

/// A blade that may bend: how far along, where its ridge lies, and how far the edges are to the left
/// and to the right of that. Otherwise like [`blade`].
fn bent(b: &mut Builder, y0: f32, len: f32, thick: f32, inner: f32, shape: &[(f32, f32, f32, f32)], flat: &dyn Fn(f32) -> Mat, edge: &dyn Fn(f32) -> Mat) {
    let wide = shape.iter().fold(0.0f32, |a, s| a.max(s.2 + s.3));
    let at = |s: &(f32, f32, f32, f32), u: f32, side: f32| {
        let x = s.1 + if u < 0.0 { u * s.2 } else { u * s.3 };
        let body = ((s.2 + s.3) / wide).max(0.0).sqrt();
        let z = if u.abs() > inner { (1.0 - u.abs()) / (1.0 - inner) } else { lerp(0.55, 1.0, u.abs() / inner) };
        v3(x, y0 + len * s.0, side * thick * 0.5 * body * z)
    };
    for side in [-1.0f32, 1.0] {
        for (rim, a, c) in [(true, -1.0f32, -inner), (false, -inner, 0.0), (false, 0.0, inner), (true, inner, 1.0)] {
            for w in shape.windows(2) {
                let t = (w[0].0 + w[1].0) * 0.5;
                b.with(if rim { edge(t) } else { flat(t) });
                let q = [at(&w[0], a, side), at(&w[0], c, side), at(&w[1], c, side), at(&w[1], a, side)];
                let q = if side > 0.0 { q } else { [q[1], q[0], q[3], q[2]] };
                if q[2].distance(q[3]) < 1e-4 {
                    b.tri3(q[0], q[1], q[2]);
                } else if q[0].distance(q[1]) < 1e-4 {
                    b.tri3(q[0], q[2], q[3]);
                } else {
                    b.quad(q[0], q[1], q[2], q[3]);
                }
            }
        }
    }
}

/// Steel by how far it lies from the grip: the first hand's breadth still has the colours of the fire.
fn tempered(t: f32, from: f32, step: f32) -> Mat {
    let i = ((t - from) / step).floor();
    if (0.0..3.0).contains(&i) { steel(TEMPER[i as usize], 0.30) } else { good() }
}

/// A grip wound with cord of two colours.
fn grip(b: &mut Builder, y0: f32, y1: f32, r: f32, under: Mat, cord: Mat) {
    b.with(under);
    b.push(Mat4::from_scale(v3(1.0, 1.0, 0.88)));
    b.cylinder(v3(0.0, y0, 0.0), v3(0.0, y1, 0.0), r, r, 10, true);
    let turns = ((y1 - y0) / 0.021).round().max(2.0);
    let n = turns as usize * 9;
    let line: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; let a = t * turns * TAU; v3(a.sin() * r, lerp(y0 + 0.004, y1 - 0.004, t), a.cos() * r) }).collect();
    b.with(cord);
    b.tube(&line, &vec![0.0052; n + 1], 5, 0.62, Vec3::Y, true);
    b.pop();
}
fn her_grip(b: &mut Builder, y0: f32, y1: f32, r: f32) {
    grip(b, y0, y1, r, cloth(0xefe4c8), cloth(0xb8382a));
}
fn dark_grip(b: &mut Builder, y0: f32, y1: f32, r: f32) {
    grip(b, y0, y1, r, leather(0x2b2833), cloth(0xe9dcc0));
}

/// The mark of Joss Ferrow on both sides: a round punch with a very small hammer in it.
fn mark(b: &mut Builder, c: Vec3, r: f32, off: f32) {
    for z in [-1.0f32, 1.0] {
        b.at(c + Vec3::Z * z * off, if z > 0.0 { Quat::IDENTITY } else { Quat::from_rotation_y(PI) });
        b.with(brass());
        b.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
        b.lathe(&[(0.0, r * 0.22), (r * 0.80, r * 0.22), (r, r * 0.10), (r, -r * 0.3)], 18, true);
        b.pop();
        b.with(Mat::hex(0x4a2c14, layer::NONE, 0.8));
        b.at(Vec3::Z * r * 0.24, Quat::from_rotation_z(-0.5));
        b.cube(v3(0.0, -r * 0.12, 0.0), v3(r * 0.085, r * 0.50, r * 0.06), 0.0);
        b.cube(v3(0.0, r * 0.36, 0.0), v3(r * 0.34, r * 0.15, r * 0.06), 0.0);
        b.pop();
        b.pop();
    }
}

/// The burner of a lamp round the root of a weapon, and the wheel that turns the wick up.
fn burner(b: &mut Builder, y: f32, r: f32) {
    b.with(brass());
    b.lathe(&[(r * 0.70, y - 0.020), (r * 1.20, y - 0.013), (r * 1.20, y - 0.005), (r * 0.98, y - 0.001), (r * 1.10, y + 0.008), (r * 1.36, y + 0.022), (r * 1.26, y + 0.022), (r * 0.80, y + 0.006)], 16, true);
    // A crown of prongs that would hold a glass.
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0 * TAU;
        let o = v3(a.sin(), 0.0, a.cos());
        b.tube(&[o * r * 1.28 + Vec3::Y * (y + 0.018), o * r * 1.40 + Vec3::Y * (y + 0.036), o * r * 1.24 + Vec3::Y * (y + 0.052)], &[0.0040, 0.0034, 0.0012], 5, 1.0, Vec3::Y, true);
    }
    b.cylinder(v3(-r, y - 0.009, 0.0), v3(-r - 0.030, y - 0.009, 0.0), 0.0034, 0.0034, 7, false);
    for x in [0.022f32, 0.030] {
        b.cylinder(v3(-r - x, y - 0.009, 0.0), v3(-r - x - 0.0065, y - 0.009, 0.0), 0.0150, 0.0150, 14, true);
    }
}

/// A flame that has stopped for a moment.
fn flame(b: &mut Builder, at: Vec3, h: f32) {
    b.at(at, Quat::IDENTITY);
    let w = h * 0.26;
    b.with(Mat::glow(0xff9a2e, 3.0));
    b.lathe(&rounded(&[(0.0, 0.0), (w * 0.72, h * 0.12), (w, h * 0.32), (w * 0.74, h * 0.56), (w * 0.34, h * 0.80), (0.0, h)], 14), 12, false);
    b.with(Mat::glow(0xffe7a6, 5.0));
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU;
        b.tuft(v3(a.sin(), 0.0, a.cos()) * w * 0.70 + Vec3::Y * h * 0.10, Vec3::Y, v3(a.sin(), 0.0, a.cos()), h * 0.56, w * 0.52, -0.04);
    }
    b.pop();
}

/// Turns a list of solids into something that can be carried.
fn cast(b: &mut Builder, f: &Field, voxel: f32, paint: &dyn Fn(Vec3) -> Mat) {
    let (pts, idx) = polygonize(f, voxel);
    let base = b.mesh.verts.len() as u32;
    for p in &pts {
        b.with(paint(*p));
        b.vert(*p, f.normal(*p, voxel * 0.5), Vec2::ZERO);
    }
    b.mesh.idx.extend(idx.iter().map(|i| i + base));
}

/// The notch in an edge: three lines in the outline of a blade, `d` deep on the right side.
fn notched(shape: &[(f32, f32, f32, f32)], at: f32, h: f32, d: f32) -> Vec<(f32, f32, f32, f32)> {
    let row = |t: f32| {
        let i = shape.windows(2).position(|w| t <= w[1].0).unwrap_or(shape.len() - 2);
        let (p, q) = (shape[i], shape[i + 1]);
        let k = saturate((t - p.0) / (q.0 - p.0).max(1e-6));
        (t, lerp(p.1, q.1, k), lerp(p.2, q.2, k), lerp(p.3, q.3, k))
    };
    let (lo, mid, hi) = (row(at - h), row(at), row(at + h * 0.62));
    let mut out: Vec<_> = shape.iter().filter(|s| s.0 < at - h - 1e-4).copied().collect();
    out.extend([lo, (mid.0, mid.1, mid.2, mid.3 - d), hi]);
    out.extend(shape.iter().filter(|s| s.0 > at + h * 0.62 + 1e-4).copied());
    out
}

/// Where his hook has been the steel is new and bright, and a crack runs on from there: one is meant to
/// find it again from the other side of a street. The edge is at `edge`, the notch `d` deep.
fn bitten(b: &mut Builder, edge: f32, y: f32, down: f32, up: f32, d: f32, thick: f32) {
    let deep = v3(edge - d, y, 0.0);
    b.with(steel(0xfbfcff, 0.14));
    b.beam(v3(edge, y - down, 0.0), deep, 0.0052, thick, Vec3::Z, 0.0);
    b.beam(deep, v3(edge, y + up, 0.0), 0.0052, thick, Vec3::Z, 0.0);
    b.with(Mat::hex(0x15131a, layer::NONE, 0.9));
    b.tube(&[deep, deep + v3(-0.010, 0.004, 0.0), deep + v3(-0.015, 0.019, 0.0), deep + v3(-0.026, 0.026, 0.0)], &[0.0022, 0.0016, 0.0012, 0.0003], 4, thick / 0.0032, Vec3::X, true);
}

// ---------------------------------------------------------------- Longblades

fn long(b: &mut Builder, step: usize, cut: bool) {
    let plain = |s: &[(f32, f32, f32)]| s.iter().map(|q| (q.0, 0.0, q.1, q.2)).collect::<Vec<_>>();
    let shaped = |s: &[(f32, f32, f32)], at: f32, d: f32| if cut { notched(&plain(s), at, 0.042, d) } else { plain(s) };
    match step {
        0 => {
            // The point broke off before anybody's time, and somebody has ground what was left.
            let s = shaped(&[(0.0, 0.027, 0.027), (0.17, 0.027, 0.027), (0.185, 0.021, 0.027), (0.20, 0.027, 0.027), (0.44, 0.026, 0.026), (0.455, 0.026, 0.019), (0.475, 0.026, 0.026), (0.71, 0.025, 0.025), (0.722, 0.018, 0.025), (0.74, 0.025, 0.025), (0.90, 0.024, 0.024), (1.0, 0.021, -0.009)], 0.585, 0.024);
            bent(b, Y0, 0.735, 0.013, 0.60, &s, &|_| steel(0x98948f, 0.46), &|_| steel(0xc3beb6, 0.38));
            if cut {
                bitten(b, 0.0255, Y0 + 0.735 * 0.585, 0.031, 0.019, 0.024, 0.0090);
            }
            // A dent somebody has knocked out again, nearly.
            b.with(steel(0x6d6965, 0.5));
            for z in [-1.0f32, 1.0] {
                b.tuft(v3(-0.004, Y0 + 0.235, z * 0.0040), v3(0.25, 1.0, 0.0), Vec3::Z * z, 0.052, 0.0058, 0.0);
            }
            // The guard is the strap of an old hinge, and one side of it has given way.
            b.with(iron());
            b.tube(&[v3(-0.118, Y0 - 0.026, 0.0), v3(-0.082, Y0 - 0.004, 0.0), v3(0.0, Y0, 0.0), v3(0.118, Y0 + 0.004, 0.0)], &[0.0100, 0.0125, 0.0155, 0.0120], 4, 0.72, Vec3::Z, true);
            for x in [-0.060f32, 0.060, 0.098] {
                b.with(steel(0x3c3836, 0.6));
                b.cylinder(v3(x, Y0 + if x < 0.0 { 0.001 } else { 0.003 }, -0.0105), v3(x, Y0 + if x < 0.0 { 0.001 } else { 0.003 }, 0.0105), 0.0042, 0.0042, 8, true);
            }
            grip(b, -0.082, Y0 - 0.008, 0.0135, cloth(0x6f5a44), cloth(0xb7a486));
            // And the pommel is a nut. It came with the hinge.
            b.with(iron());
            b.cylinder(v3(0.0, -0.112, 0.0), v3(0.0, -0.084, 0.0), 0.0245, 0.0245, 6, true);
            b.with(steel(0x4a4644, 0.6));
            b.cylinder(v3(0.0, -0.1205, 0.0), v3(0.0, -0.111, 0.0), 0.0125, 0.0125, 8, true);
        }
        1 => {
            let s = shaped(&[(0.0, 0.026, 0.026), (0.02, 0.034, 0.034), (0.060, 0.030, 0.030), (0.105, 0.030, 0.030), (0.150, 0.030, 0.030), (0.195, 0.030, 0.030), (0.80, 0.0285, 0.0285), (0.90, 0.0255, 0.0255), (1.0, 0.0, 0.0)], 0.585, 0.025);
            bent(b, Y0, 0.840, 0.015, 0.50, &s, &|t| tempered(t, 0.060, 0.045), &|t| if (0.060..0.195).contains(&t) { tempered(t, 0.060, 0.045).tint(1.2) } else { keen() });
            if cut {
                bitten(b, 0.0290, Y0 + 0.840 * 0.585, 0.035, 0.022, 0.025, 0.0100);
            }
            // A guard with room in it: two arms that rise like the bracket of a lamp, and catch.
            b.with(brass());
            for x in [-1.0f32, 1.0] {
                b.tube(&[v3(0.0, Y0 - 0.002, 0.0), v3(x * 0.052, Y0 - 0.006, 0.0), v3(x * 0.106, Y0 + 0.006, 0.0), v3(x * 0.140, Y0 + 0.036, 0.0), v3(x * 0.134, Y0 + 0.068, 0.0)], &[0.0165, 0.0120, 0.0110, 0.0100, 0.0020], 8, 0.80, Vec3::Z, true);
                b.at(v3(x * 0.134, Y0 + 0.070, 0.0), Quat::IDENTITY);
                b.blob(1, |d| d * 0.0078);
                b.pop();
            }
            her_grip(b, -0.092, Y0 - 0.010, 0.0138);
            b.with(brass());
            b.at(v3(0.0, -0.112, 0.0), Quat::from_rotation_x(PI * 0.5));
            b.lathe(&[(0.0, -0.013), (0.020, -0.011), (0.027, 0.0), (0.020, 0.011), (0.0, 0.013)], 20, false);
            b.pop();
            mark(b, v3(0.0, Y0 + 0.004, 0.0), 0.0205, 0.0125);
        }
        _ => {
            let s = shaped(&[(0.0, 0.024, 0.024), (0.05, 0.031, 0.031), (0.16, 0.0290, 0.0290), (0.62, 0.0310, 0.0310), (0.80, 0.0330, 0.0330), (0.90, 0.0260, 0.0260), (1.0, 0.0, 0.0)], 0.560, 0.0235);
            bent(b, Y0, 0.905, 0.017, 0.58, &s, &|_| dark(), &|_| steel(0x8a90a6, 0.24));
            // The wick runs up the middle and stands in a small flame below the point. Where his hook has
            // been, it shows.
            b.with(wick());
            for z in [-1.0f32, 1.0] {
                b.tuft(v3(0.0, Y0 + 0.040, z * 0.0042), Vec3::Y, Vec3::Z * z, 0.715, 0.0060, 0.0);
                b.tuft(v3(0.0, Y0 + 0.700, z * 0.0042), Vec3::Y, Vec3::Z * z, 0.110, 0.0125, 0.0);
            }
            if cut {
                b.with(Mat::glow(0xffe2a0, 4.0));
                b.cube(v3(0.0065, Y0 + 0.905 * 0.560, 0.0), v3(0.0050, 0.0035, 0.0046), 0.001);
            }
            burner(b, Y0 + 0.004, 0.0190);
            for x in [-1.0f32, 1.0] {
                b.with(dark());
                b.tube(&[v3(0.0, Y0 - 0.012, 0.0), v3(x * 0.070, Y0 - 0.016, 0.0), v3(x * 0.128, Y0 - 0.004, 0.0), v3(x * 0.150, Y0 + 0.030, 0.0)], &[0.0150, 0.0105, 0.0092, 0.0070], 6, 0.80, Vec3::Z, true);
                b.with(brass());
                b.at(v3(x * 0.152, Y0 + 0.036, 0.0), Quat::IDENTITY);
                b.blob(2, |d| d * 0.0098);
                b.pop();
            }
            dark_grip(b, -0.100, Y0 - 0.026, 0.0138);
            b.with(brass());
            b.lathe(&[(0.0, -0.132), (0.014, -0.128), (0.021, -0.116), (0.014, -0.102), (0.0, -0.099)], 12, true);
        }
    }
}

// ---------------------------------------------------------------- Twins

/// The bow round the knuckles that every one of the pair has: it used to be a pair of shears.
fn bow(b: &mut Builder, r: f32, m: Mat) {
    b.with(m);
    let line: Vec<Vec3> = [v3(0.0, 0.072, 0.0), v3(0.040, 0.066, 0.0), v3(0.066, 0.034, 0.0), v3(0.070, -0.012, 0.0), v3(0.054, -0.060, 0.0), v3(0.020, -0.086, 0.0), v3(0.0, -0.084, 0.0)].to_vec();
    let fine: Vec<Vec3> = (0..=24).map(|i| curve(&line, i as f32 / 24.0)).collect();
    b.tube(&fine, &[r; 25], 7, 0.86, Vec3::Z, true);
}

fn twin(b: &mut Builder, step: usize, cut: bool) {
    let shaped = |s: &[(f32, f32, f32, f32)], at: f32, d: f32| if cut { notched(s, at, 0.050, d) } else { s.to_vec() };
    match step {
        0 => {
            // Half of a pair of garden shears. The other half is in the other hand.
            let s = shaped(&[(0.0, 0.0, 0.017, 0.021), (0.10, 0.002, 0.018, 0.034), (0.32, 0.002, 0.017, 0.036), (0.345, 0.002, 0.017, 0.028), (0.37, 0.002, 0.017, 0.035), (0.70, 0.000, 0.014, 0.026), (0.90, -0.004, 0.009, 0.014), (1.0, -0.009, 0.002, 0.003)], 0.52, 0.020);
            bent(b, 0.108, 0.425, 0.011, 0.55, &s, &|_| steel(0x97938c, 0.46), &|_| steel(0xc6c1b8, 0.36));
            // The hole for the bolt that used to hold them together.
            b.with(iron());
            b.cylinder(v3(0.0, 0.098, -0.0085), v3(0.0, 0.098, 0.0085), 0.0220, 0.0220, 16, true);
            b.with(Mat::hex(0x1d1a1a, layer::NONE, 0.9));
            b.cylinder(v3(0.0, 0.098, -0.0092), v3(0.0, 0.098, 0.0092), 0.0095, 0.0095, 12, true);
            b.with(iron());
            b.cylinder(v3(0.0, -0.085, 0.0), v3(0.0, 0.085, 0.0), 0.0095, 0.0110, 8, true);
            // Red paint, where hands have not rubbed it off.
            bow(b, 0.0088, cloth(0xa8402e));
            b.with(iron());
            b.cylinder(v3(0.0665, 0.030, 0.0), v3(0.0695, -0.006, 0.0), 0.0091, 0.0091, 7, true);
            grip(b, -0.070, 0.062, 0.0125, cloth(0x6f5a44), cloth(0xb7a486));
        }
        1 => {
            let s = shaped(&[(0.0, 0.0, 0.016, 0.018), (0.07, 0.002, 0.018, 0.026), (0.15, 0.004, 0.018, 0.028), (0.23, 0.006, 0.018, 0.029), (0.31, 0.008, 0.018, 0.029), (0.55, 0.011, 0.017, 0.030), (0.75, 0.009, 0.015, 0.027), (0.90, 0.002, 0.011, 0.018), (1.0, -0.010, 0.001, 0.002)], 0.56, 0.021);
            bent(b, 0.086, 0.500, 0.012, 0.52, &s, &|t| tempered(t, 0.07, 0.08), &|t| if (0.07..0.31).contains(&t) { tempered(t, 0.07, 0.08).tint(1.2) } else { keen() });
            bow(b, 0.0080, brass());
            b.with(brass());
            b.lathe(&[(0.0100, 0.064), (0.0190, 0.068), (0.0205, 0.078), (0.0170, 0.088), (0.0080, 0.092)], 14, true);
            her_grip(b, -0.074, 0.064, 0.0125);
            b.with(brass());
            b.at(v3(0.0, -0.090, 0.0), Quat::IDENTITY);
            b.blob(2, |d| d * v3(0.0150, 0.0130, 0.0135));
            b.pop();
            mark(b, v3(0.0, 0.078, 0.0), 0.0165, 0.0150);
        }
        _ => {
            let s = shaped(&[(0.0, 0.0, 0.015, 0.017), (0.10, 0.004, 0.019, 0.027), (0.35, 0.013, 0.019, 0.030), (0.60, 0.016, 0.018, 0.031), (0.80, 0.010, 0.015, 0.026), (0.92, 0.000, 0.010, 0.016), (1.0, -0.014, 0.001, 0.002)], 0.53, 0.022);
            bent(b, 0.092, 0.530, 0.014, 0.55, &s, &|_| dark(), &|_| steel(0x8a90a6, 0.24));
            b.with(wick());
            for z in [-1.0f32, 1.0] {
                let line: Vec<(Vec3, Vec3)> = (0..=16).map(|i| { let t = lerp(0.03, 0.86, i as f32 / 16.0); let x = 0.016 * (t * PI * 0.92).sin() - 0.006; (v3(x, 0.092 + 0.530 * t, z * 0.0088), Vec3::Z * z) }).collect();
                let line: Vec<(Vec3, Vec3)> = if z > 0.0 { line } else { line.into_iter().rev().collect() };
                ink_line(b, &line, 0.0040);
            }
            burner(b, 0.078, 0.0165);
            bow(b, 0.0082, dark());
            dark_grip(b, -0.074, 0.056, 0.0125);
            b.with(brass());
            b.lathe(&[(0.0, -0.106), (0.010, -0.102), (0.0155, -0.092), (0.010, -0.080), (0.0, -0.078)], 10, true);
        }
    }
}

// ---------------------------------------------------------------- Gavels

/// What his hook has left in a head too thick to be cut: a dark V with bright lips.
fn bite(b: &mut Builder, at: Vec3, h: f32, d: f32, half: f32) {
    b.with(Mat::hex(0x120f12, layer::NONE, 0.9));
    b.at(at, Quat::IDENTITY);
    let v = |x: f32, y: f32| Vec2::new(x, y);
    b.prism(&[v(-h, 0.0012), v(0.0, -d), v(h, 0.0012)], -half, half);
    b.with(keen());
    for x in [-1.0f32, 1.0] {
        b.beam(v3(x * h * 1.02, 0.0016, -half), v3(x * h * 1.02, 0.0016, half), 0.0050, 0.0030, Vec3::Y, 0.0);
    }
    b.pop();
}

fn gavel(b: &mut Builder, step: usize, cut: bool) {
    let y = 0.880;
    match step {
        0 => {
            // The rail.
            b.with(wood(0x8f7556));
            let pts: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; v3(0.007 * (t * 6.0).sin(), lerp(-0.430, y + 0.050, t), 0.006 * (t * 4.0).cos()) }).collect();
            b.tube(&pts, &[0.0190, 0.0180, 0.0185, 0.0175, 0.0180, 0.0185, 0.0180, 0.0190, 0.0190], 7, 1.0, Vec3::Z, true);
            grip(b, -0.300, -0.170, 0.0205, cloth(0x7a6450), cloth(0xb7a486));
            grip(b, -0.062, 0.062, 0.0205, cloth(0x7a6450), cloth(0xb7a486));
            // The post. One end was the top and has a cap cut on it against the rain; the other end was in the
            // ground, for forty years, and still smells of it.
            let old = wood(0x9a8a76);
            b.with(old);
            b.cube(v3(0.0, y, 0.0), v3(0.150, 0.069, 0.069), 0.007);
            b.at(v3(0.150, y, 0.0), Quat::from_rotation_z(-PI * 0.5) * Quat::from_rotation_y(PI * 0.25));
            b.lathe(&[(0.0885, -0.002), (0.0, 0.046)], 4, true);
            b.pop();
            b.with(wood(0x5f4d3c));
            b.cube(v3(-0.158, y, 0.0), v3(0.028, 0.0705, 0.0705), 0.010);
            // Grain, a split, and the staple of a fence that is gone.
            b.with(wood(0x5a4a3c));
            for (yy, x0, x1) in [(0.032f32, -0.12f32, 0.09f32), (-0.004, -0.06, 0.135), (-0.036, -0.125, 0.03)] {
                for z in [-1.0f32, 1.0] {
                    b.beam(v3(x0, y + yy, z * 0.0692), v3(x1, y + yy - 0.004, z * 0.0692), 0.0040, 0.0020, Vec3::Z, 0.0);
                }
            }
            b.with(iron());
            for z in [-1.0f32, 1.0] {
                b.tube(&[v3(0.088, y + 0.020, z * 0.066), v3(0.088, y + 0.020, z * 0.080), v3(0.088, y - 0.020, z * 0.080), v3(0.088, y - 0.020, z * 0.066)], &[0.0036; 4], 5, 1.0, Vec3::X, false);
            }
            let wire: Vec<Vec3> = (0..=20).map(|i| { let t = i as f32 / 20.0; v3(0.088 + 0.030 * (t * 9.0).sin() * t, y - 0.010 - 0.110 * t, 0.082 + 0.014 * (t * 11.0).cos() * t) }).collect();
            b.tube(&wire, &[0.0022; 21], 5, 1.0, Vec3::Y, true);
            // Rope, crossed over it. It holds, which surprises everybody.
            b.with(cloth(0xc2a878));
            for s in [-1.0f32, 1.0] {
                for d in [0.0f32, 0.014, 0.028] {
                    let q = |x: f32, yy: f32, z: f32| v3(x + d * s - 0.014 * s, y + yy, z);
                    let l = [q(-0.044 * s, -0.076, 0.0), q(-0.040 * s, -0.076, 0.076), q(0.040 * s, 0.076, 0.076), q(0.044 * s, 0.078, 0.0), q(0.040 * s, 0.076, -0.076), q(-0.040 * s, -0.076, -0.076), q(-0.044 * s, -0.076, 0.0)];
                    b.tube(&l, &[0.0066; 7], 6, 1.0, Vec3::X, false);
                }
            }
            if cut {
                bite(b, v3(-0.082, y + 0.070, 0.0), 0.026, 0.050, 0.0705);
            }
        }
        1 => {
            b.with(wood(0xb58a58));
            b.lathe(&rounded(&[(0.0165, -0.420), (0.0180, -0.300), (0.0165, 0.0), (0.0175, 0.400), (0.0200, 0.700), (0.0240, y)], 16), 12, false);
            her_grip(b, -0.310, -0.170, 0.0190);
            her_grip(b, -0.066, 0.074, 0.0190);
            b.with(brass());
            b.lathe(&[(0.0, -0.446), (0.020, -0.440), (0.024, -0.424), (0.019, -0.408)], 12, true);
            // Turned oak, the way a judge has it, for a court with worse manners.
            b.at(v3(0.0, y, 0.0), Quat::from_rotation_z(PI * 0.5));
            b.with(wood(0x8a5630));
            b.lathe(&rounded(&[(0.066, -0.100), (0.081, -0.074), (0.074, -0.040), (0.070, 0.0), (0.074, 0.040), (0.081, 0.074), (0.066, 0.100)], 18), 30, false);
            for s in [-1.0f32, 1.0] {
                let q = |r: f32, t: f32| (r, s * t);
                let band = |b: &mut Builder, p: &[(f32, f32)]| { let mut p = p.to_vec(); if s < 0.0 { p.reverse(); } b.lathe(&p, 30, true) };
                b.with(steel(TEMPER[0], 0.30));
                band(b, &[q(0.0835, 0.066), q(0.0835, 0.082)]);
                b.with(good());
                band(b, &[q(0.060, 0.096), q(0.0800, 0.100), q(0.0860, 0.108), q(0.0860, 0.140), q(0.0800, 0.150), q(0.0, 0.156)]);
                b.with(steel(TEMPER[2], 0.30));
                band(b, &[q(0.0868, 0.116), q(0.0868, 0.124)]);
            }
            b.with(brass());
            b.lathe(&[(0.0700, -0.027), (0.0765, -0.024), (0.0765, 0.024), (0.0700, 0.027)], 30, true);
            b.pop();
            b.lathe(&[(0.0235, y - 0.094), (0.031, y - 0.088), (0.034, y - 0.070), (0.028, y - 0.062)], 14, true);
            b.lathe(&[(0.028, y + 0.066), (0.030, y + 0.078), (0.020, y + 0.090), (0.0, y + 0.092)], 14, true);
            mark(b, v3(0.0, y, 0.0), 0.0225, 0.0775);
            if cut {
                bite(b, v3(-0.124, y + 0.0850, 0.0), 0.0150, 0.034, 0.030);
            }
        }
        _ => {
            b.with(dark());
            b.lathe(&rounded(&[(0.0165, -0.470), (0.0175, -0.300), (0.0160, 0.0), (0.0175, 0.450), (0.0230, y)], 16), 10, false);
            dark_grip(b, -0.330, -0.180, 0.0188);
            dark_grip(b, -0.070, 0.080, 0.0188);
            b.with(brass());
            b.lathe(&[(0.0, -0.506), (0.012, -0.500), (0.022, -0.482), (0.020, -0.466), (0.014, -0.458)], 10, true);
            b.at(v3(0.0, y, 0.0), Quat::from_rotation_z(PI * 0.5));
            for s in [-1.0f32, 1.0] {
                let q = |r: f32, t: f32| (r, s * t);
                let band = |b: &mut Builder, p: &[(f32, f32)], n: u32| { let mut p = p.to_vec(); if s < 0.0 { p.reverse(); } b.lathe(&p, n, true) };
                b.with(dark());
                band(b, &[q(0.076, 0.0), q(0.079, 0.036), q(0.074, 0.040)], 10);
                band(b, &[q(0.072, 0.050), q(0.087, 0.056), q(0.090, 0.092), q(0.082, 0.098)], 10);
                band(b, &[q(0.078, 0.108), q(0.092, 0.114), q(0.095, 0.158), q(0.082, 0.176), q(0.060, 0.178)], 10);
                // The light runs round it in the grooves, and looks out at both ends.
                b.with(wick());
                band(b, &[q(0.072, 0.038), q(0.072, 0.054)], 20);
                band(b, &[q(0.077, 0.094), q(0.077, 0.112)], 20);
                band(b, &[q(0.060, 0.1765), q(0.052, 0.1790), q(0.0, 0.1800)], 20);
                b.with(dark());
                band(b, &[q(0.0400, 0.1780), q(0.0400, 0.1850), q(0.0, 0.1880)], 10);
            }
            b.pop();
            b.with(brass());
            b.lathe(&[(0.028, y + 0.064), (0.032, y + 0.080), (0.022, y + 0.094), (0.0, y + 0.096)], 12, true);
            burner(b, y - 0.108, 0.0250);
            if cut {
                bite(b, v3(-0.136, y + 0.0925, 0.0), 0.0165, 0.036, 0.026);
            }
        }
    }
}

// ---------------------------------------------------------------- Pikes

fn pike(b: &mut Builder, step: usize, cut: bool) {
    let shaped = |s: &[(f32, f32, f32, f32)], at: f32, d: f32| if cut { notched(s, at, 0.075, d) } else { s.to_vec() };
    let shaft = |b: &mut Builder, m: Mat, r: f32, wave: f32, n: u32| {
        b.with(m);
        let pts: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0; v3(wave * (t * 7.0).sin(), lerp(-0.950, 1.060, t), wave * 0.7 * (t * 5.0).cos()) }).collect();
        let radii: Vec<f32> = (0..=12).map(|i| r * (1.0 + if wave > 0.0 { 0.07 * ((i * 5) as f32).sin() } else { 0.0 })).collect();
        b.tube(&pts, &radii, n, 1.0, Vec3::Z, true);
    };
    match step {
        0 => {
            // A pole that has held up beans, a bread knife, and the hook the kettle hung from.
            shaft(b, wood(0xa07c52), 0.0150, 0.006, 7);
            b.with(wood(0x6b5236));
            for (y, a) in [(-0.62f32, 0.6f32), (-0.28, 2.6), (0.37, 4.4), (0.66, 1.4)] {
                b.at(v3(0.0, y, 0.0), Quat::from_rotation_y(a));
                b.blob(1, |d| d * v3(0.0105, 0.0125, 0.0190));
                b.pop();
            }
            grip(b, -0.080, 0.080, 0.0165, cloth(0x7a6450), cloth(0xb7a486));
            let s = shaped(&[(0.0, 0.0, 0.012, 0.020), (0.06, 0.0, 0.014, 0.027), (0.42, 0.0, 0.014, 0.028), (0.45, 0.0, 0.014, 0.021), (0.49, 0.0, 0.014, 0.028), (0.82, -0.002, 0.012, 0.022), (1.0, -0.013, 0.001, 0.003)], 0.66, 0.019);
            b.at(v3(0.0, 0.985, 0.0), Quat::from_rotation_z(-0.045));
            bent(b, 0.0, 0.360, 0.010, 0.55, &s, &|_| steel(0x9b9791, 0.44), &|_| steel(0xcac5bc, 0.36));
            b.pop();
            b.with(iron());
            let hook: Vec<Vec3> = [v3(-0.006, 0.860, 0.0), v3(-0.020, 0.960, 0.0), v3(-0.060, 1.000, 0.0), v3(-0.106, 0.976, 0.0), v3(-0.110, 0.928, 0.0), v3(-0.082, 0.905, 0.0)].to_vec();
            let fine: Vec<Vec3> = (0..=22).map(|i| curve(&hook, i as f32 / 22.0)).collect();
            b.tube(&fine, &(0..=22).map(|i| lerp(0.0078, 0.0050, i as f32 / 22.0)).collect::<Vec<_>>(), 6, 1.0, Vec3::Z, true);
            // Twine. More than looks good, and less than one would like.
            b.with(cloth(0xc2a878));
            for (y0, y1, n) in [(0.865f32, 0.925f32, 5usize), (0.985, 1.052, 6)] {
                let m = n * 9;
                let line: Vec<Vec3> = (0..=m).map(|i| { let t = i as f32 / m as f32; let a = t * n as f32 * TAU; v3(a.sin() * 0.0195, lerp(y0, y1, t), a.cos() * 0.0175) }).collect();
                b.tube(&line, &vec![0.0062; m + 1], 5, 0.8, Vec3::Y, true);
            }
            b.tube(&[v3(0.018, 0.988, 0.006), v3(0.034, 0.952, 0.010), v3(0.030, 0.905, 0.006), v3(0.040, 0.868, 0.0)], &[0.0042, 0.0040, 0.0034, 0.0012], 5, 1.0, Vec3::Z, true);
        }
        1 => {
            shaft(b, wood(0xb58a58), 0.0148, 0.0, 10);
            her_grip(b, -0.300, -0.170, 0.0165);
            her_grip(b, -0.070, 0.090, 0.0165);
            b.with(good());
            b.lathe(&[(0.0, -1.040), (0.011, -0.975), (0.018, -0.950), (0.0185, -0.900), (0.0155, -0.892)], 10, true);
            let s = shaped(&[(0.0, 0.0, 0.011, 0.011), (0.10, 0.0, 0.024, 0.024), (0.18, 0.0, 0.034, 0.034), (0.26, 0.0, 0.039, 0.039), (0.34, 0.0, 0.040, 0.040), (0.42, 0.0, 0.039, 0.039), (0.70, 0.0, 0.026, 0.026), (1.0, 0.0, 0.0, 0.0)], 0.56, 0.021);
            bent(b, 1.085, 0.360, 0.018, 0.46, &s, &|t| tempered(t, 0.10, 0.08), &|t| if (0.10..0.34).contains(&t) { tempered(t, 0.10, 0.08).tint(1.2) } else { keen() });
            b.with(brass());
            b.lathe(&[(0.0155, 0.952), (0.0215, 0.960), (0.0225, 0.990), (0.0190, 1.000), (0.0225, 1.012), (0.0225, 1.058), (0.0170, 1.076), (0.0095, 1.100)], 14, true);
            // The hook is a bracket now, with a scroll in it, and a lamp hangs from it without a sound.
            let hook: Vec<Vec3> = [v3(-0.016, 0.972, 0.0), v3(-0.052, 0.940, 0.0), v3(-0.105, 0.946, 0.0), v3(-0.142, 0.990, 0.0), v3(-0.150, 1.040, 0.0), v3(-0.124, 1.068, 0.0), v3(-0.100, 1.050, 0.0), v3(-0.108, 1.026, 0.0)].to_vec();
            let fine: Vec<Vec3> = (0..=34).map(|i| curve(&hook, i as f32 / 34.0)).collect();
            b.tube(&fine, &(0..=34).map(|i| lerp(0.0088, 0.0040, i as f32 / 34.0)).collect::<Vec<_>>(), 7, 0.9, Vec3::Z, true);
            mark(b, v3(0.0, 1.035, 0.0), 0.0190, 0.0215);
        }
        _ => {
            shaft(b, dark(), 0.0142, 0.0, 8);
            dark_grip(b, -0.310, -0.170, 0.0162);
            dark_grip(b, -0.075, 0.095, 0.0162);
            b.with(brass());
            b.lathe(&[(0.0, -1.060), (0.010, -0.985), (0.0185, -0.955), (0.0185, -0.905), (0.0150, -0.895)], 8, true);
            for y in [0.420f32, 0.740] {
                b.lathe(&[(0.0145, y - 0.010), (0.0190, y - 0.005), (0.0190, y + 0.005), (0.0145, y + 0.010)], 12, true);
            }
            // Two narrow blades with nothing between them but light.
            let one = |x: f32| -> Vec<(f32, f32, f32, f32)> { [(0.0f32, 0.012f32, 0.006f32, 0.010f32), (0.10, 0.019, 0.010, 0.021), (0.34, 0.020, 0.011, 0.025), (0.60, 0.016, 0.009, 0.017), (0.88, 0.006, 0.004, 0.007), (1.0, 0.000, 0.000, 0.001)].iter().map(|q| if x > 0.0 { (q.0, q.1, q.2, q.3) } else { (q.0, -q.1, q.3, q.2) }).collect() };
            bent(b, 1.098, 0.430, 0.016, 0.40, &shaped(&one(1.0), 0.40, 0.022), &|_| dark(), &|_| steel(0x8a90a6, 0.24));
            bent(b, 1.098, 0.430, 0.016, 0.40, &one(-1.0), &|_| dark(), &|_| steel(0x8a90a6, 0.24));
            b.with(wick());
            b.push(Mat4::from_scale(v3(1.0, 1.0, 0.8)));
            b.lathe(&[(0.0, 1.080), (0.0080, 1.100), (0.0092, 1.240), (0.0070, 1.370), (0.0020, 1.480), (0.0, 1.490)], 8, false);
            b.pop();
            burner(b, 1.062, 0.0200);
            b.with(dark());
            let hook: Vec<Vec3> = [v3(-0.014, 0.990, 0.0), v3(-0.060, 0.968, 0.0), v3(-0.116, 0.990, 0.0), v3(-0.146, 1.036, 0.0), v3(-0.136, 1.074, 0.0)].to_vec();
            let fine: Vec<Vec3> = (0..=24).map(|i| curve(&hook, i as f32 / 24.0)).collect();
            b.tube(&fine, &(0..=24).map(|i| lerp(0.0092, 0.0036, i as f32 / 24.0)).collect::<Vec<_>>(), 6, 0.85, Vec3::Z, true);
            // Somebody has left a lamp on it. It is no bigger than a plum.
            let c = v3(-0.104, 0.918, 0.0);
            b.with(brass());
            b.cylinder(c + Vec3::Y * 0.036, v3(-0.104, 0.982, 0.0), 0.0022, 0.0022, 5, false);
            b.at(c, Quat::IDENTITY);
            b.lathe(&[(0.0, 0.042), (0.012, 0.036), (0.020, 0.026), (0.016, 0.022)], 10, true);
            b.lathe(&[(0.015, -0.026), (0.018, -0.032), (0.0, -0.042)], 10, true);
            b.with(wick());
            b.lathe(&rounded(&[(0.013, -0.027), (0.025, -0.006), (0.022, 0.012), (0.014, 0.024)], 8), 12, false);
            b.pop();
        }
    }
}

// ---------------------------------------------------------------- The door, and what beats time on it

#[derive(Clone, Copy, PartialEq)]
enum Half {
    Both,
    /// With the 1, the knocker, and the strap.
    One,
    /// With the 4 and the handle.
    Four,
}

/// Number 14. It has a letter slot, a fanlight in which somebody has left the light on, and a piece
/// of the frame it was taken out of. Its front looks away from whoever wears it on the left arm.
fn door(b: &mut Builder, half: Half) {
    let teal = cloth(0x1f747c);
    let line = teal.tint(0.52);
    let cream = cloth(0xefe6cf);
    let raw = cloth(0xdcb98a);
    let gold = steel(0xe3ae44, 0.26);
    let lamp = Mat::glow(0xffc566, 1.25);
    // From here on as somebody sees it who has come to visit: x to the right, z towards them.
    b.push(Mat4::from_rotation_translation(Quat::from_rotation_y(PI), v3(-0.10, -0.060, -0.100)));
    let (y0, y1, w, t) = (-1.000f32, 0.500f32, 0.345f32, 0.046f32);
    // Where it will split, or has.
    const CRACK: [(f32, f32); 13] = [(-1.00, -0.050), (-0.84, -0.012), (-0.71, -0.070), (-0.55, -0.004), (-0.43, -0.052), (-0.29, 0.014), (-0.17, -0.040), (-0.05, 0.020), (0.06, -0.014), (0.17, 0.018), (0.28, -0.026), (0.39, 0.030), (0.50, -0.012)];
    let crack = |y: f32| { let i = CRACK.windows(2).position(|q| y <= q[1].0).unwrap_or(11); let (p, q) = (CRACK[i], CRACK[i + 1]); lerp(p.1, q.1, saturate((y - p.0) / (q.0 - p.0))) };
    let left = |y: f32| if half == Half::Four { crack(y) } else { -w };
    let right = |y: f32| if half == Half::One { crack(y) } else { w };
    let ys: Vec<f32> = if half == Half::Both { vec![y0, y1] } else { CRACK.iter().map(|c| c.0).collect() };
    for q in ys.windows(2) {
        let (a, c) = (q[0], q[1]);
        let (l0, l1, r0, r1) = (left(a), left(c), right(a), right(c));
        b.with(teal).quad(v3(l0, a, t), v3(r0, a, t), v3(r1, c, t), v3(l1, c, t));
        b.with(cream.tint(0.86)).quad(v3(r0, a, 0.0), v3(l0, a, 0.0), v3(l1, c, 0.0), v3(r1, c, 0.0));
        b.with(if half == Half::Four { raw } else { line }).quad(v3(l0, a, 0.0), v3(l0, a, t), v3(l1, c, t), v3(l1, c, 0.0));
        b.with(if half == Half::One { raw } else { line }).quad(v3(r0, a, t), v3(r0, a, 0.0), v3(r1, c, 0.0), v3(r1, c, t));
    }
    b.with(line);
    b.quad(v3(left(y1), y1, t), v3(right(y1), y1, t), v3(right(y1), y1, 0.0), v3(left(y1), y1, 0.0));
    b.quad(v3(left(y0), y0, 0.0), v3(right(y0), y0, 0.0), v3(right(y0), y0, t), v3(left(y0), y0, t));
    let has = |x: f32| match half { Half::Both => true, Half::One => x < 0.0, Half::Four => x > 0.0 };
    if half != Half::Both {
        // Splinters stand out of the break.
        b.with(raw.tint(1.08));
        for (i, c) in CRACK.iter().enumerate().skip(1).take(11) {
            let s = if half == Half::One { 1.0 } else { -1.0 };
            b.tuft(v3(c.1 - s * 0.012, c.0, t * 0.5), v3(s * 0.62, if i % 2 == 0 { 1.0 } else { -1.0 }, 0.0), Vec3::Z, 0.075 + 0.02 * (i % 3) as f32, 0.0125, 0.0);
        }
    }
    // Panels.
    for x in [-0.160f32, 0.160].into_iter().filter(|x| has(*x)) {
        let c = v3(x, -0.585, t);
        let (hw, hh) = (0.122, 0.288);
        b.with(line).cube(c, v3(hw, hh, 0.0020), 0.0);
        b.with(teal.tint(1.12)).cube(c + Vec3::Z * 0.006, v3(hw - 0.030, hh - 0.030, 0.0085), 0.0080);
        b.with(teal.tint(0.86));
        for s in [-1.0f32, 1.0] {
            b.beam(c + v3(s * (hw - 0.004), -hh, 0.004), c + v3(s * (hw - 0.004), hh, 0.004), 0.013, 0.013, Vec3::Z, 0.004);
            b.beam(c + v3(-hw, s * (hh - 0.004), 0.004), c + v3(hw, s * (hh - 0.004), 0.004), 0.013, 0.013, Vec3::Z, 0.004);
        }
    }
    // Something with three claws has been turned away here.
    if has(0.2) {
        b.with(raw);
        for i in 0..3 {
            let x = 0.105 + 0.036 * i as f32;
            b.tube(&[v3(x, -0.355 + 0.02 * i as f32, t + 0.012), v3(x + 0.030, -0.470, t + 0.0165), v3(x + 0.048, -0.585 - 0.03 * i as f32, t + 0.012)], &[0.0016, 0.0062, 0.0012], 4, 0.5, Vec3::Z, true);
        }
    }
    let span = |a: f32, c: f32, y: f32| (a.max(left(y) + 0.004), c.min(right(y) - 0.004));
    // Kick plate and letter slot.
    let (p, q) = span(-0.305, 0.305, -0.940);
    b.with(gold).cube(v3((p + q) * 0.5, -0.942, t), v3((q - p) * 0.5, 0.040, 0.0035), 0.0015);
    let (p, q) = span(-0.148, 0.148, -0.145);
    b.with(gold).cube(v3((p + q) * 0.5, -0.145, t), v3((q - p) * 0.5, 0.043, 0.0050), 0.0025);
    let (p, q) = span(-0.118, 0.118, -0.145);
    b.with(Mat::hex(0x101418, layer::NONE, 0.9)).cube(v3((p + q) * 0.5, -0.149, t + 0.0040), v3((q - p) * 0.5, 0.0230, 0.0020), 0.0);
    b.at(v3((p + q) * 0.5, -0.124, t + 0.0070), Quat::from_rotation_x(-0.42));
    b.with(gold.tint(1.1)).cube(v3(0.0, -0.018, 0.0), v3((q - p) * 0.5, 0.019, 0.0024), 0.001);
    b.pop();
    if half == Half::Both {
        // Today's paper. Nobody has got it any further yet.
        b.at(v3(0.028, -0.150, t + 0.050), Quat::from_rotation_y(0.16) * Quat::from_rotation_x(PI * 0.5 + 0.34));
        b.with(cloth(0xece6d8));
        b.cylinder(v3(0.0, -0.070, 0.0), v3(0.0, 0.105, 0.0), 0.0260, 0.0245, 12, true);
        b.with(cloth(0x8b8880));
        for (i, l) in [0.074f32, 0.052, 0.066, 0.040].into_iter().enumerate() {
            let a = 2.4 + 0.42 * i as f32;
            b.beam(v3(a.sin() * 0.0254, 0.094 - l, a.cos() * 0.0254), v3(a.sin() * 0.0254, 0.094, a.cos() * 0.0254), 0.0044, 0.0014, v3(a.sin(), 0.0, a.cos()), 0.0);
        }
        b.pop();
    }
    // The number.
    b.with(gold);
    for (s, x) in [("1", -0.045f32), ("4", 0.047)].into_iter().filter(|s| has(s.1)) {
        b.at(v3(x, 0.196, t + 0.0060), Quat::IDENTITY);
        b.tubes(s, 0.118, false, 0.0092, true);
        b.pop();
    }
    // The fanlight.
    let sun = v3(0.0, 0.292, t);
    let r = 0.182;
    let spoke = |i: usize, r: f32| { let a = i as f32 / 8.0 * PI; v3(-a.cos() * r, a.sin() * r, 0.0) };
    for side in [1.0f32, -1.0] {
        let z = if side > 0.0 { 0.0015 } else { -t - 0.0015 };
        for i in 0..8 {
            if !has(-((i as f32 + 0.5) / 8.0 * PI).cos()) {
                continue;
            }
            let (p, q) = (sun + spoke(i, r) + Vec3::Z * z, sun + spoke(i + 1, r) + Vec3::Z * z);
            let o = sun + Vec3::Z * z;
            b.with(if i % 2 == 0 { lamp } else { lamp.tint(0.92) });
            if side > 0.0 { b.tri3(o, q, p) } else { b.tri3(o, p, q) }
        }
    }
    b.with(cream);
    for z in [0.003f32, -t - 0.003] {
        let arch: Vec<Vec3> = (0..=24).map(|i| { let a = i as f32 / 24.0 * PI; sun + v3(-a.cos() * r, a.sin() * r, z) }).filter(|p| has(p.x) || half == Half::Both).collect();
        b.tube(&arch, &vec![0.0125; arch.len()], 6, 0.8, Vec3::Z, true);
        let hub: Vec<Vec3> = (0..=12).map(|i| { let a = i as f32 / 12.0 * PI; sun + v3(-a.cos() * 0.058, a.sin() * 0.058, z) }).filter(|p| has(p.x) || half == Half::Both).collect();
        b.tube(&hub, &vec![0.0062; hub.len()], 5, 0.8, Vec3::Z, true);
        for i in [2usize, 4, 6] {
            if i == 4 && half == Half::Four || i != 4 && !has(spoke(i, 1.0).x) {
                continue;
            }
            b.beam(sun + spoke(i, 0.058) + Vec3::Z * z, sun + spoke(i, r) + Vec3::Z * z, 0.0085, 0.0085, Vec3::Z, 0.002);
        }
        let (p, q) = (if has(-0.1) { -r } else { crack(0.292) }, if has(0.1) { r } else { crack(0.292) });
        b.beam(sun + v3(p, 0.0, z), sun + v3(q, 0.0, z), 0.0150, 0.0110, Vec3::Z, 0.002);
    }
    // The knocker, at the height where one would beat a drum.
    if half != Half::Four {
        let hang = if half == Half::Both { Mat4::from_translation(v3(0.0, 0.052, t)) } else { Mat4::from_rotation_translation(Quat::from_rotation_z(-0.42), v3(-0.058, 0.044, t)) };
        b.push(hang);
        b.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
        b.with(gold);
        b.lathe(&[(0.0, 0.026), (0.018, 0.024), (0.026, 0.014), (0.046, 0.009), (0.052, 0.0)], 24, true);
        b.pop();
        b.with(gold.tint(1.18));
        let ring: Vec<Vec3> = (0..=26).map(|i| { let a = i as f32 / 26.0 * TAU; v3(a.sin() * 0.060, -0.042 - a.cos() * 0.060, 0.026) }).collect();
        b.tube(&ring, &(0..=26).map(|i| lerp(0.0085, 0.0125, (0.5 + 0.5 * (i as f32 / 26.0 * TAU).cos()).powf(2.0))).collect::<Vec<_>>(), 9, 1.0, Vec3::Z, false);
        b.with(gold);
        b.cylinder(v3(0.0, -0.102, 0.0), v3(0.0, -0.102, 0.012), 0.0175, 0.0160, 14, true);
        b.pop();
    }
    if has(0.3) {
        // A handle nobody can turn from this side.
        b.with(gold);
        b.cube(v3(0.282, -0.150, t), v3(0.024, 0.078, 0.0040), 0.003);
        b.cylinder(v3(0.282, -0.118, t), v3(0.282, -0.118, t + 0.040), 0.0095, 0.0085, 10, false);
        b.at(v3(0.282, -0.118, t + 0.058), Quat::IDENTITY);
        b.blob(2, |d| d * v3(0.0300, 0.0300, 0.0230));
        b.pop();
        b.with(Mat::hex(0x101418, layer::NONE, 0.9));
        b.cylinder(v3(0.282, -0.178, t + 0.003), v3(0.282, -0.178, t + 0.0055), 0.0062, 0.0062, 10, true);
        b.cube(v3(0.282, -0.190, t + 0.0045), v3(0.0030, 0.0120, 0.0010), 0.0);
        // The chain on the inner side is still on its hook.
        b.with(gold);
        for i in 0..9 {
            let u = i as f32 / 8.0;
            let c = v3(lerp(0.300, 0.150, u), 0.120 - 0.085 * (u * PI).sin(), -0.008);
            let ring: Vec<Vec3> = (0..=8).map(|j| { let a = j as f32 / 8.0 * TAU; c + if i % 2 == 0 { v3(a.sin() * 0.0135, a.cos() * 0.0085, 0.0) } else { v3(a.sin() * 0.0135, 0.0, a.cos() * 0.0070) } }).collect();
            b.tube(&ring, &[0.0026; 9], 5, 1.0, Vec3::Z, false);
        }
    }
    if has(-0.3) {
        // Hinges, and the piece of the frame that came along.
        for y in [0.300f32, -0.640] {
            b.with(gold);
            b.cube(v3(-w - 0.010, y, t * 0.62), v3(0.034, 0.058, 0.0040), 0.002);
            b.cylinder(v3(-w - 0.006, y - 0.066, t), v3(-w - 0.006, y + 0.066, t), 0.0095, 0.0095, 10, true);
        }
        b.with(cream);
        b.at(v3(-w - 0.056, -0.600, t * 0.45), Quat::from_rotation_z(0.055));
        b.cube(Vec3::ZERO, v3(0.036, 0.165, 0.030), 0.005);
        b.with(raw);
        for (i, x) in [-0.022f32, -0.004, 0.014, 0.026].into_iter().enumerate() {
            for s in [-1.0f32, 1.0] {
                b.tuft(v3(x, s * 0.155, 0.0), v3(0.12 * (i as f32 - 1.5), s, 0.0), Vec3::Z, 0.060 + 0.030 * ((i * 2 + (s > 0.0) as usize) % 3) as f32, 0.0135, 0.0);
            }
        }
        b.with(iron());
        for y in [-0.060f32, 0.070] {
            b.tube(&[v3(-0.030, y, 0.006), v3(-0.064, y + 0.004, 0.008), v3(-0.082, y + 0.020, 0.010)], &[0.0042, 0.0040, 0.0010], 6, 1.0, Vec3::Z, true);
        }
        b.pop();
    }
    // Inside: a coat hook, a key on a ribbon, and what she puts her arm through.
    if has(-0.2) {
        b.with(gold);
        b.tube(&[v3(-0.200, 0.180, 0.0), v3(-0.200, 0.182, -0.030), v3(-0.200, 0.206, -0.046)], &[0.0060, 0.0056, 0.0062], 7, 1.0, Vec3::X, true);
        b.with(cloth(0xc8352a));
        b.tube(&[v3(-0.200, 0.186, -0.028), v3(-0.206, 0.130, -0.012), v3(-0.200, 0.078, -0.010)], &[0.0042; 3], 5, 0.5, Vec3::Z, true);
        b.with(gold.tint(0.8));
        let bow: Vec<Vec3> = (0..=12).map(|i| { let a = i as f32 / 12.0 * TAU; v3(-0.200 + a.sin() * 0.0130, 0.062 - a.cos() * 0.0130, -0.010) }).collect();
        b.tube(&bow, &[0.0034; 13], 6, 1.0, Vec3::Z, false);
        b.cylinder(v3(-0.200, 0.050, -0.010), v3(-0.200, -0.004, -0.010), 0.0036, 0.0036, 6, true);
        b.cube(v3(-0.192, 0.004, -0.010), v3(0.0080, 0.0048, 0.0024), 0.0);
    }
    if half != Half::Four {
        let hide = leather(0x7a4d2e);
        b.with(hide);
        b.tube(&[v3(-0.100, -0.082, 0.0), v3(-0.100, -0.074, -0.082), v3(-0.100, -0.048, -0.100), v3(-0.100, 0.048, -0.100), v3(-0.100, 0.074, -0.082), v3(-0.100, 0.082, 0.0)], &[0.0110, 0.0115, 0.0125, 0.0125, 0.0115, 0.0110], 8, 1.0, Vec3::X, true);
        if half == Half::Both {
            let band: Vec<Vec3> = [v3(0.050, -0.098, 0.0), v3(0.050, -0.088, -0.090), v3(0.050, 0.0, -0.146), v3(0.050, 0.088, -0.090), v3(0.050, 0.098, 0.0)].to_vec();
            b.tube(&(0..=16).map(|i| curve(&band, i as f32 / 16.0)).collect::<Vec<_>>(), &[0.0240; 17], 8, 0.22, Vec3::Z, true);
        }
    }
    b.pop();
}

/// The mace of a drum major. She found the head of it on the same door.
fn mace(b: &mut Builder) {
    let gold = steel(0xe3ae44, 0.24);
    let cane = Mat::hex(0x6e3222, layer::NONE, 0.40);
    let (white, red) = (cloth(0xf6f2e8), cloth(0xd42a20));
    b.with(cane);
    b.lathe(&rounded(&[(0.0100, -0.660), (0.0135, -0.500), (0.0165, 0.0), (0.0185, 0.360), (0.0205, 0.520)], 14), 12, false);
    // Cords, wound both ways, above the hand and below it.
    for (y0, y1, turns) in [(-0.600f32, -0.110f32, 5.0f32), (0.110, 0.500, 4.0)] {
        for (s, m) in [(1.0f32, white), (-1.0, red)] {
            let n = (turns * 12.0) as usize;
            let line: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; let a = s * t * turns * TAU; let r = lerp(0.0150, 0.0205, (lerp(y0, y1, t) + 0.66) / 1.18); v3(a.sin() * r, lerp(y0, y1, t), a.cos() * r) }).collect();
            b.with(m);
            b.tube(&line, &vec![0.0046; n + 1], 6, 0.8, Vec3::Y, true);
        }
    }
    b.with(gold);
    b.lathe(&[(0.0, -0.760), (0.010, -0.742), (0.0075, -0.700), (0.0165, -0.672), (0.0165, -0.640), (0.0120, -0.632)], 12, true);
    for y in [-0.106f32, 0.106] {
        b.lathe(&[(0.0165, y - 0.010), (0.0225, y - 0.005), (0.0225, y + 0.005), (0.0165, y + 0.010)], 14, true);
    }
    b.lathe(&rounded(&[(0.0200, 0.496), (0.0290, 0.506), (0.0250, 0.524), (0.0190, 0.540), (0.0330, 0.560), (0.0390, 0.576), (0.0220, 0.590)], 16), 18, false);
    // The plate it was screwed on with, a screw in every corner, seen from both sides.
    let c = v3(0.0, 0.672, 0.0);
    for z in [-1.0f32, 1.0] {
        b.at(c, Quat::from_rotation_x(z * PI * 0.5));
        b.with(gold);
        b.lathe(&[(0.078, 0.0), (0.078, 0.010), (0.064, 0.016), (0.052, 0.018), (0.040, 0.034), (0.0, 0.042)], 30, true);
        b.with(steel(0x6e4a18, 0.5));
        for i in 0..4 {
            let a = (i as f32 + 0.5) * PI * 0.5;
            b.cylinder(v3(a.sin() * 0.0655, 0.012, a.cos() * 0.0655), v3(a.sin() * 0.0655, 0.0185, a.cos() * 0.0655), 0.0056, 0.0050, 8, true);
        }
        b.pop();
    }
    // And the ring, turned upside down, with the ball on top that does the talking.
    b.with(gold.tint(1.18));
    let ring: Vec<Vec3> = (0..=34).map(|i| { let a = i as f32 / 34.0 * TAU; c + v3(a.sin() * 0.108, 0.022 - a.cos() * 0.108, 0.0) }).collect();
    b.tube(&ring, &(0..=34).map(|i| lerp(0.0170, 0.0110, 0.5 + 0.5 * (i as f32 / 34.0 * TAU).cos())).collect::<Vec<_>>(), 10, 1.0, Vec3::Z, false);
    b.with(gold);
    b.at(c + v3(0.0, 0.132, 0.0), Quat::IDENTITY);
    b.blob(2, |d| d * 0.0320);
    b.pop();
    // One cord ends in two tassels.
    b.with(white);
    for s in [-1.0f32, 1.0] {
        let line = [v3(s * 0.014, 0.548, 0.010), v3(s * 0.050, 0.500, 0.018), v3(s * 0.054, 0.440, 0.014), v3(s * 0.050, 0.410, 0.012)];
        b.with(white).tube(&line, &[0.0040; 4], 6, 1.0, Vec3::Z, false);
        tassel(b, line[3], v3(0.0, -1.0, 0.0), 0.078, 0.0135, if s > 0.0 { white } else { red });
    }
}

// ---------------------------------------------------------------- Kind Regards

/// A sword that signs. The point is the nib of a fountain pen, split and pierced, and there is ink on
/// it, always; the grip is the cap, clip and all.
fn pen(b: &mut Builder) {
    let lacquer = Mat::hex(0x15151c, layer::NONE, 0.24);
    let gold = steel(0xe2b45a, 0.20);
    let silver = steel(0xd5dae6, 0.18);
    let ink = Mat::hex(0x141834, layer::NONE, 0.16);
    // A long narrow blade that widens into the shoulders of a nib.
    let s = [(0.0, 0.0145, 0.0145), (0.04, 0.0125, 0.0125), (0.58, 0.0110, 0.0110), (0.640, 0.0120, 0.0120), (0.690, 0.0215, 0.0215), (0.735, 0.0275, 0.0275), (0.790, 0.0245, 0.0245), (0.880, 0.0120, 0.0120), (0.970, 0.0032, 0.0032), (1.0, 0.0, 0.0)];
    blade(b, Y0 + 0.030, 0.965, 0.0125, 0.46, &s, silver, steel(0xf5f7fb, 0.14));
    // The nib is gilt in the middle, as good ones are.
    let at = |t: f32| Y0 + 0.030 + 0.965 * t;
    for z in [-1.0f32, 1.0] {
        b.with(gold);
        let n = Vec3::Z * z;
        let half = [(0.655f32, 0.0050f32), (0.695, 0.0140), (0.735, 0.0190), (0.785, 0.0168), (0.850, 0.0088), (0.905, 0.0030)];
        for w in half.windows(2) {
            let ((t0, x0), (t1, x1)) = (w[0], w[1]);
            let q = [v3(-x0, at(t0), z * 0.0066), v3(x0, at(t0), z * 0.0066), v3(x1, at(t1), z * 0.0066), v3(-x1, at(t1), z * 0.0066)];
            if z > 0.0 { b.quad(q[0], q[1], q[2], q[3]) } else { b.quad(q[1], q[0], q[3], q[2]) }
        }
        // The breather hole, the slit that runs from it, and what has run back along the blade.
        b.with(ink.tint(0.6));
        b.at(v3(0.0, at(0.735), z * 0.0062), Quat::from_rotation_x(z * PI * 0.5));
        b.lathe(&[(0.0062, 0.0), (0.0062, 0.0016), (0.0, 0.0016)], 14, true);
        b.pop();
        b.beam(v3(0.0, at(0.740), z * 0.0068), v3(0.0, at(0.985), z * 0.0010), 0.0015, 0.0014, n, 0.0);
        b.with(ink);
        b.tuft(v3(0.0, at(0.700), z * 0.0050), Vec3::NEG_Y, n, 0.560, 0.0036, 0.0);
        for (y, x, r) in [(0.52f32, 0.0012f32, 0.0040f32), (0.38, -0.0010, 0.0046), (0.22, 0.0008, 0.0036)] {
            b.at(v3(x, at(y), z * 0.0046), Quat::IDENTITY);
            b.blob(1, |d| d * v3(r, r * 1.7, 0.0026));
            b.pop();
        }
    }
    b.with(ink);
    b.at(v3(0.0, at(1.0) + 0.004, 0.0), Quat::IDENTITY);
    b.blob(1, |d| d * v3(0.0030, 0.0062, 0.0030));
    b.pop();
    // The section and two rings are all the guard he needs. He does not intend to be hit.
    b.with(lacquer);
    b.lathe(&rounded(&[(0.0125, Y0 + 0.036), (0.0155, Y0 + 0.020), (0.0185, Y0 - 0.004), (0.0190, Y0 - 0.014)], 8), 16, false);
    b.with(gold);
    for (y, r) in [(Y0 - 0.018, 0.0225f32), (Y0 - 0.030, 0.0215), (-0.104, 0.0200)] {
        b.lathe(&[(r - 0.005, y - 0.0052), (r, y - 0.0040), (r, y + 0.0040), (r - 0.005, y + 0.0052)], 20, true);
    }
    b.with(lacquer);
    b.lathe(&rounded(&[(0.0168, -0.140), (0.0182, -0.100), (0.0178, 0.0), (0.0190, Y0 - 0.030)], 10), 16, false);
    b.with(gold);
    b.lathe(&[(0.0, -0.158), (0.0105, -0.155), (0.0150, -0.146), (0.0170, -0.138)], 16, true);
    // The clip, bent outwards by one parry in nine years.
    let clip = [v3(0.018, -0.140, 0.0), v3(0.034, -0.136, 0.0), v3(0.041, -0.112, 0.0), v3(0.042, -0.060, 0.0), v3(0.046, -0.020, 0.0)];
    let fine: Vec<Vec3> = (0..=14).map(|i| curve(&clip, i as f32 / 14.0)).collect();
    b.tube(&fine, &(0..=14).map(|i| lerp(0.0062, 0.0040, i as f32 / 14.0)).collect::<Vec<_>>(), 7, 0.6, Vec3::X, true);
    b.at(v3(0.0455, -0.014, 0.0), Quat::IDENTITY);
    b.blob(1, |d| d * 0.0072);
    b.pop();
}

/// He leaves one on everybody he beats. Good paper, no address. Read from the left, like everything one
/// holds in the hand.
fn card(b: &mut Builder) {
    b.at(v3(0.0, 0.026, 0.0), Quat::from_rotation_y(-PI * 0.5));
    b.with(Mat::hex(0xfbf8ef, layer::NONE, 0.7));
    b.cube(Vec3::ZERO, v3(0.0530, 0.0330, 0.0009), 0.0);
    let ink = Mat::hex(0x1a1b24, layer::NONE, 0.8);
    b.with(ink);
    b.at(v3(0.0, 0.0035, 0.0011), Quat::IDENTITY);
    b.tubes("KIND REGARDS", 0.0100, false, 0.00072, true);
    b.pop();
    b.beam(v3(-0.012, -0.0095, 0.0011), v3(0.012, -0.0095, 0.0011), 0.0008, 0.0004, Vec3::Z, 0.0);
    b.with(Mat::hex(0xb9b2a2, layer::NONE, 0.8));
    for (p, q) in [(v3(-0.0490, 0.0290, 0.0010), v3(0.0490, 0.0290, 0.0010)), (v3(-0.0490, -0.0290, 0.0010), v3(0.0490, -0.0290, 0.0010)), (v3(-0.0490, -0.0290, 0.0010), v3(-0.0490, 0.0290, 0.0010)), (v3(0.0490, -0.0290, 0.0010), v3(0.0490, 0.0290, 0.0010))] {
        b.beam(p, q, 0.0005, 0.0003, Vec3::Z, 0.0);
    }
    // On the back two words, by hand. "Nothing personal."
    b.at(Vec3::ZERO, Quat::from_rotation_y(PI));
    b.with(ink);
    scribble(b, 0.066, 0.015, 1, 0.00055, 4, &|x, y| Some((v3(x, y, 0.0012), Vec3::Z)));
    b.pop();
    b.pop();
}

/// The black glove, thrown down. It lies on its back with the fingers open, the cuff towards +Z; the
/// ground is at its origin, and up is +Y.
fn glove(b: &mut Builder) {
    let mut f = Field::default();
    let g = 0u8;
    f.block(g, v3(0.0, 0.0115, 0.010), v3(0.043, 0.0095, 0.048), Quat::from_rotation_z(0.05), 0.009, 0.020);
    // Fingers: root, tip, and how high the middle of each has stayed.
    for (i, (x, x1, z1, up)) in [(-0.031f32, -0.056f32, -0.104f32, 0.014f32), (-0.011, -0.017, -0.126, 0.024), (0.010, 0.020, -0.120, 0.012), (0.030, 0.056, -0.094, 0.020)].into_iter().enumerate() {
        let r = [0.0088, 0.0095, 0.0092, 0.0080][i];
        let (p, q) = (v3(x, 0.012, -0.030), v3(x1, 0.0095, z1));
        let m = p.lerp(q, 0.55) + Vec3::Y * up;
        f.limb(g, p, m, r + 0.0015, r, 0.010).limb(g, m, q, r, r * 0.86, 0.006);
    }
    f.limb(g, v3(-0.036, 0.013, 0.030), v3(-0.074, 0.018, 0.004), 0.0120, 0.0100, 0.014).limb(g, v3(-0.074, 0.018, 0.004), v3(-0.092, 0.0095, -0.022), 0.0100, 0.0088, 0.006);
    // The cuff has fallen in on itself.
    f.limb(g, v3(0.0, 0.0125, 0.050), v3(0.004, 0.0135, 0.120), 0.0110, 0.0110, 0.010);
    f.push(Solid::Ball { c: v3(0.002, 0.0130, 0.086), r: v3(0.046, 0.0125, 0.046), rot: Quat::IDENTITY }, g, 0.016, false);
    f.carve_block(v3(0.0, 0.0, 0.176), v3(0.2, 0.2, 0.05), Quat::from_rotation_y(0.10), 0.004);
    f.carve_block(v3(0.0, -0.20, 0.0), v3(0.4, 0.20, 0.4), Quat::IDENTITY, 0.003);
    let hide = leather(0x1d1c24);
    cast(b, &f, 0.0044, &|_| hide);
    // The dark inside of it, a seam, three darts and one small pearl button.
    b.with(Mat::hex(0x08080b, layer::NONE, 0.95));
    b.push(Mat4::from_scale_rotation_translation(v3(1.0, 0.24, 1.0), Quat::from_rotation_y(0.10), v3(0.001, 0.0130, 0.1255)));
    b.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
    b.disc(0.001, 0.0400, 18, true);
    b.pop();
    b.pop();
    b.with(leather(0x4a4858));
    for x in [-0.018f32, 0.0, 0.018] {
        let line: Vec<(Vec3, Vec3)> = (0..=6).map(|i| { let q = v3(x * lerp(1.0, 0.75, i as f32 / 6.0), 0.06, lerp(-0.026, 0.036, i as f32 / 6.0)); let (p, n) = project(&f, q); (p + n * 0.0007, n) }).collect();
        ink_line(b, &line, 0.0010);
    }
    b.with(Mat::hex(0xf4f0e6, layer::NONE, 0.3));
    let (p, _) = project(&f, v3(0.030, 0.06, 0.098));
    b.at(p, Quat::IDENTITY);
    b.blob(1, |d| d * v3(0.0044, 0.0030, 0.0044));
    b.pop();
}

// ---------------------------------------------------------------- The best in the world

/// Long, white, and not one line on it that could be left out: it begins with a flourish, runs on in
/// one breath, and ends in a full stop.
fn vantage(b: &mut Builder) {
    let gold = steel(0xeec05a, 0.18);
    let white = steel(0xf3f4fa, 0.16);
    let light = Mat::glow(0xffe3a0, 1.5);
    let y0 = 0.095;
    let len = 1.155;
    // One edge is straight, the other thinks about it.
    let s = [(0.0, 0.0, 0.0165, 0.0165), (0.03, 0.0, 0.0215, 0.0215), (0.10, 0.0005, 0.0180, 0.0185), (0.45, 0.0025, 0.0170, 0.0195), (0.75, 0.0015, 0.0160, 0.0190), (0.90, -0.0015, 0.0125, 0.0150), (1.0, -0.0070, 0.0, 0.0006)];
    bent(b, y0, len, 0.0125, 0.52, &s, &|_| white, &|_| steel(0xffffff, 0.10));
    // The sentence. It goes up one side of the blade and down the other, and says the same.
    b.with(light);
    for z in [-1.0f32, 1.0] {
        let n = 300;
        let line: Vec<(Vec3, Vec3)> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                let w = t * 25.0 * TAU;
                // Tall letters and short ones.
                let tall = 0.55 + 0.45 * ((t * 25.0).floor() * 2.4).sin().max(-0.4);
                let gap = 1.0 - 0.92 * smoothstep(0.86, 0.96, (t * 6.0).fract()) * smoothstep(1.0, 0.97, (t * 6.0).fract());
                let y = y0 + len * (0.085 + 0.725 * t) + 0.0165 * (w + 0.4).sin() * gap;
                let x = 0.0016 + 0.0074 * (w).cos() * tall * gap;
                (v3(x * z, y, z * 0.0058), Vec3::Z * z)
            })
            .collect();
        ink_line(b, &line, 0.00125);
        b.at(v3(0.0010 * z, y0 + len * 0.842, z * 0.0050), Quat::from_rotation_x(z * PI * 0.5));
        b.lathe(&[(0.0052, 0.0), (0.0040, 0.0016), (0.0, 0.0020)], 14, false);
        b.pop();
    }
    // The flourish: one line of gold, thick and thin, that crosses under the blade and comes back.
    let way = [v3(0.146, y0 + 0.046, 0.0), v3(0.118, y0 + 0.012, 0.004), v3(0.066, y0 - 0.002, 0.008), v3(0.010, y0 + 0.004, 0.011), v3(-0.046, y0 + 0.000, 0.004), v3(-0.104, y0 - 0.020, 0.0), v3(-0.134, y0 - 0.062, 0.0), v3(-0.108, y0 - 0.090, 0.0), v3(-0.084, y0 - 0.068, 0.0), v3(-0.098, y0 - 0.046, 0.0)];
    let fine: Vec<Vec3> = (0..=54).map(|i| curve(&way, i as f32 / 54.0)).collect();
    b.with(gold);
    b.tube(&fine, &(0..=54).map(|i| { let t = i as f32 / 54.0; 0.0016 + 0.0088 * (t * PI).sin().powf(1.6) + 0.0014 * (t * 19.0).sin() * smoothstep(0.6, 1.0, t) }).collect::<Vec<_>>(), 9, 0.8, Vec3::Z, true);
    b.with(gold);
    b.lathe(&rounded(&[(0.0120, y0 - 0.026), (0.0190, y0 - 0.014), (0.0205, y0), (0.0165, y0 + 0.014)], 10), 18, false);
    for z in [-1.0f32, 1.0] {
        b.with(Mat::glow(0x9fe9ff, 2.2));
        b.at(v3(0.0, y0 - 0.002, z * 0.0170), Quat::IDENTITY);
        b.blob(2, |d| d * v3(0.0075, 0.0110, 0.0050));
        b.pop();
    }
    b.with(leather(0xf4f1ea));
    let pts: Vec<Vec3> = (0..=16).map(|i| v3(0.0, lerp(-0.098, y0 - 0.022, i as f32 / 16.0), 0.0)).collect();
    b.tube(&pts, &(0..=16).map(|i| 0.0122 + 0.0022 * (i as f32 / 16.0 * PI).sin()).collect::<Vec<_>>(), 12, 0.86, Vec3::Z, false);
    b.with(gold);
    let n = 90;
    let wire: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; let a = t * 8.0 * TAU; let r = 0.0128 + 0.0022 * (t * PI).sin(); v3(a.sin() * r, lerp(-0.094, y0 - 0.028, t), a.cos() * r * 0.88) }).collect();
    b.tube(&wire, &vec![0.0013; n + 1], 4, 1.0, Vec3::Y, true);
    b.lathe(&[(0.0100, -0.094), (0.0160, -0.100), (0.0145, -0.110), (0.0090, -0.114)], 16, true);
    // And the full stop.
    b.with(Mat::hex(0xfdfbf6, layer::NONE, 0.12));
    b.at(v3(0.0, -0.128, 0.0), Quat::IDENTITY);
    b.blob(3, |d| d * 0.0185);
    b.pop();
}

// ---------------------------------------------------------------- What gives light

/// A candle on a stick, for somebody who reads in the dark. It has burnt since the first version of the
/// wiki and is not one finger shorter.
fn candlestaff(b: &mut Builder) {
    let stick = cloth(0x5b4230);
    let gold = steel(0xd9a441, 0.30);
    let wax = Mat::hex(0xf7ecd2, layer::NONE, 0.42);
    b.with(stick);
    let pts: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; v3(0.010 * (t * 8.0).sin(), lerp(-0.930, 0.560, t), 0.007 * (t * 6.0).cos() - 0.007) }).collect();
    b.tube(&pts, &(0..=14).map(|i| 0.0140 + 0.0018 * ((i * 7) as f32).sin()).collect::<Vec<_>>(), 8, 1.0, Vec3::Z, true);
    grip(b, -0.090, 0.090, 0.0160, cloth(0x2a3568), cloth(0xf0bd4a));
    // Strips of paper wound round it: the parts of the wiki that are proven.
    for (i, y) in [0.200f32, 0.262, 0.322, 0.390].into_iter().enumerate() {
        b.with(cloth([0xf1e7cc, 0xe8dab6][i % 2]));
        let n = 20;
        let line: Vec<Vec3> = (0..=n).map(|j| { let t = j as f32 / n as f32; let a = t * TAU * 1.15 + i as f32 * 1.9; v3(0.010 * ((lerp(0.0, 1.0, (y + 0.93) / 1.49)) * 8.0).sin() + a.sin() * 0.0178, y + 0.050 * t, a.cos() * 0.0170) }).collect();
        b.tube(&line, &vec![0.0150; n + 1], 4, 0.14, Vec3::Y, true);
    }
    // A saucer with a loop for a finger, like the one beside a bed.
    let c = v3(0.0, 0.562, 0.0);
    b.at(c, Quat::IDENTITY);
    b.with(gold);
    b.lathe(&rounded(&[(0.0150, -0.040), (0.0240, -0.026), (0.0180, -0.012), (0.0500, 0.000), (0.0860, 0.010), (0.0930, 0.024), (0.0880, 0.024), (0.0780, 0.014), (0.0300, 0.008)], 22), 26, false);
    let loop_: Vec<Vec3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; v3(0.108 + 0.0215 * a.cos(), 0.014 + 0.0215 * a.sin(), 0.0) }).collect();
    b.tube(&loop_, &[0.0048; 15], 7, 1.0, Vec3::Z, false);
    // The candle: fat, short, and it has run over the edge many times.
    b.with(wax);
    b.lathe(&rounded(&[(0.0330, 0.004), (0.0345, 0.050), (0.0330, 0.110), (0.0345, 0.136), (0.0300, 0.144), (0.0220, 0.134), (0.0, 0.130)], 18), 20, false);
    for (a, len, r) in [(0.3f32, 0.112f32, 0.0092f32), (1.5, 0.070, 0.0076), (2.5, 0.134, 0.0100), (3.7, 0.092, 0.0084), (4.7, 0.120, 0.0096), (5.6, 0.060, 0.0070)] {
        let o = v3(a.sin(), 0.0, a.cos());
        b.tube(&[o * 0.0315 + Vec3::Y * 0.140, o * 0.0350 + Vec3::Y * (0.140 - len * 0.5), o * 0.0350 + Vec3::Y * (0.140 - len)], &[r * 0.55, r * 0.75, r], 7, 1.0, o, true);
    }
    // One run has gone over the saucer and hangs there.
    b.tube(&[v3(-0.052, 0.012, 0.050), v3(-0.068, 0.026, 0.064), v3(-0.072, 0.004, 0.068), v3(-0.071, -0.050, 0.067)], &[0.0105, 0.0100, 0.0082, 0.0100], 7, 1.0, Vec3::X, true);
    b.with(Mat::hex(0x2c2018, layer::NONE, 0.9));
    b.cylinder(v3(0.0, 0.126, 0.0), v3(0.004, 0.158, 0.0), 0.0030, 0.0024, 5, true);
    flame(b, v3(0.004, 0.148, 0.0), 0.118);
    // A snuffer on a chain, which has never been used.
    b.with(gold);
    b.tube(&[v3(0.128, 0.004, 0.0), v3(0.132, -0.036, 0.004), v3(0.130, -0.072, 0.0)], &[0.0024; 3], 5, 1.0, Vec3::Z, false);
    b.at(v3(0.130, -0.072, 0.0), Quat::from_rotation_z(0.10));
    b.lathe(&[(0.0240, -0.046), (0.0250, -0.042), (0.0150, -0.018), (0.0040, -0.002), (0.0, 0.0)], 12, true);
    b.pop();
    b.pop();
}

/// A hand lantern. It hangs below the hand that holds it up.
fn hand_lantern(b: &mut Builder) {
    let frame = steel(0x3f434f, 0.40);
    let gold = steel(0xd9a441, 0.30);
    // The bail: over the hand and down to both sides.
    b.with(frame);
    let bail: Vec<Vec3> = [v3(0.0, 0.012, 0.0), v3(0.0, 0.004, -0.050), v3(0.0, -0.050, -0.088), v3(0.0, -0.128, -0.082)].to_vec();
    for z in [1.0f32, -1.0] {
        b.tube(&(0..=12).map(|i| curve(&bail, i as f32 / 12.0) * v3(1.0, 1.0, z)).collect::<Vec<_>>(), &[0.0044; 13], 6, 1.0, Vec3::X, true);
    }
    b.with(cloth(0x7a5236));
    b.cylinder(v3(0.0, 0.008, -0.044), v3(0.0, 0.008, 0.044), 0.0105, 0.0105, 9, true);
    b.at(v3(0.0, -0.232, 0.0), Quat::from_rotation_y(PI / 6.0));
    b.with(gold);
    b.lathe(&[(0.0, 0.146), (0.0170, 0.140), (0.0170, 0.128), (0.0280, 0.124), (0.0300, 0.114), (0.0200, 0.110)], 12, true);
    b.with(frame);
    b.lathe(&[(0.0260, 0.116), (0.0820, 0.080), (0.0880, 0.070), (0.0800, 0.066), (0.0, 0.066)], 6, true);
    b.lathe(&[(0.0, -0.096), (0.0800, -0.096), (0.0880, -0.090), (0.0880, -0.078), (0.0760, -0.072), (0.0, -0.072)], 6, true);
    b.with(Mat::glow(0xffc25e, 1.9));
    b.lathe(&[(0.0640, -0.074), (0.0690, 0.0), (0.0640, 0.068)], 6, true);
    b.with(frame);
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU;
        let o = v3(a.cos(), 0.0, a.sin());
        b.tube(&[o * 0.0760 - Vec3::Y * 0.080, o * 0.0790, o * 0.0760 + Vec3::Y * 0.072], &[0.0050; 3], 5, 1.0, o, false);
    }
    b.with(gold);
    b.lathe(&[(0.0725, -0.006), (0.0775, -0.004), (0.0775, 0.004), (0.0725, 0.006)], 6, true);
    // The flame itself is brighter than the glass.
    b.pop();
}

/// What is left of a candle, for the best player in the world.
fn stub(b: &mut Builder) {
    let wax = Mat::hex(0xf7ecd2, layer::NONE, 0.42);
    b.push(Mat4::from_scale(Vec3::splat(1.30)));
    b.with(wax);
    b.lathe(&rounded(&[(0.0, -0.050), (0.0190, -0.048), (0.0185, 0.0), (0.0195, 0.052), (0.0205, 0.070), (0.0165, 0.076), (0.0105, 0.070), (0.0, 0.068)], 18), 16, false);
    for (a, len, r) in [(0.5f32, 0.050f32, 0.0062f32), (2.1, 0.078, 0.0070), (3.4, 0.036, 0.0052), (4.6, 0.064, 0.0066)] {
        let o = v3(a.sin(), 0.0, a.cos());
        b.tube(&[o * 0.0180 + Vec3::Y * 0.072, o * 0.0210 + Vec3::Y * (0.072 - len * 0.5), o * 0.0205 + Vec3::Y * (0.072 - len)], &[r * 0.5, r * 0.75, r], 6, 1.0, o, true);
    }
    b.with(Mat::hex(0x2c2018, layer::NONE, 0.9));
    b.cylinder(v3(0.0, 0.066, 0.0), v3(0.003, 0.088, 0.0), 0.0022, 0.0018, 5, true);
    flame(b, v3(0.003, 0.080, 0.0), 0.088);
    b.pop();
}

/// For putting lights out: a bell on a long handle. It has a hinge, so that it always hangs straight.
fn snuff(b: &mut Builder) {
    let black = steel(0x3a3a46, 0.44);
    let gold = steel(0xb98a3c, 0.34);
    b.with(black);
    let way = [v3(0.0, -0.520, 0.0), v3(0.0, 0.0, 0.0), v3(0.0, 0.560, 0.0), v3(0.006, 0.840, 0.0), v3(0.060, 0.985, 0.0), v3(0.150, 1.010, 0.0), v3(0.196, 0.960, 0.0)];
    let fine: Vec<Vec3> = (0..=40).map(|i| curve(&way, i as f32 / 40.0)).collect();
    b.tube(&fine, &(0..=40).map(|i| lerp(0.0130, 0.0085, i as f32 / 40.0)).collect::<Vec<_>>(), 8, 1.0, Vec3::Z, true);
    // Twisted, like a poker, where one holds it.
    for s in 0..3 {
        let n = 40;
        let line: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; let a = t * 9.0 + s as f32 / 3.0 * TAU; v3(a.sin() * 0.0105, lerp(-0.180, 0.180, t), a.cos() * 0.0105) }).collect();
        b.tube(&line, &vec![0.0068; n + 1], 5, 1.0, Vec3::Y, true);
    }
    b.with(gold);
    b.lathe(&[(0.0, -0.560), (0.014, -0.552), (0.020, -0.534), (0.012, -0.518)], 10, true);
    for y in [-0.190f32, 0.190] {
        b.lathe(&[(0.0135, y - 0.010), (0.0205, y - 0.004), (0.0205, y + 0.004), (0.0135, y + 0.010)], 12, true);
    }
    b.at(v3(0.196, 0.956, 0.0), Quat::IDENTITY);
    b.with(gold);
    b.cylinder(v3(0.0, 0.0, -0.012), v3(0.0, 0.0, 0.012), 0.0120, 0.0120, 10, true);
    b.with(black);
    b.lathe(&rounded(&[(0.0040, -0.006), (0.0200, -0.016), (0.0380, -0.052), (0.0560, -0.110), (0.0760, -0.158), (0.0860, -0.166)], 16), 22, false);
    b.with(Mat::hex(0x0e0c10, layer::NONE, 0.95));
    b.lathe(&[(0.0850, -0.1662), (0.0700, -0.150), (0.0, -0.060)], 22, false);
    b.with(gold);
    let rim: Vec<Vec3> = (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; v3(a.sin() * 0.0860, -0.1660, a.cos() * 0.0860) }).collect();
    b.tube(&rim, &[0.0052; 25], 6, 1.0, Vec3::Y, false);
    // Soot, and the last thing it put out.
    b.with(Mat::hex(0xcfc6b4, layer::NONE, 0.9));
    b.tube(&[v3(0.016, -0.150, 0.010), v3(0.030, -0.205, 0.006), v3(0.012, -0.246, 0.0), v3(0.026, -0.290, 0.0)], &[0.0060, 0.0044, 0.0030, 0.0006], 5, 1.0, Vec3::Z, true);
    b.pop();
}

/// The Archive closes at six. The usual thing stands at the end of a pole, a blade and a spike; and
/// opposite to the blade a brass hand points at the way out.
fn halberd(b: &mut Builder) {
    let blue = cloth(0x2c3768);
    let gold = steel(0xd9a441, 0.28);
    b.with(blue);
    b.cylinder(v3(0.0, -0.980, 0.0), v3(0.0, 1.130, 0.0), 0.0175, 0.0165, 8, true);
    b.with(gold);
    b.lathe(&[(0.0, -1.040), (0.012, -1.020), (0.022, -0.990), (0.022, -0.950), (0.017, -0.940)], 8, true);
    for y in [-0.120f32, 0.120, 0.880] {
        b.lathe(&[(0.0170, y - 0.012), (0.0235, y - 0.006), (0.0235, y + 0.006), (0.0170, y + 0.012)], 12, true);
    }
    // Nails, in rows, as polished as everything here.
    for i in 0..8 {
        for (x, z) in [(0.0f32, 1.0f32), (0.0, -1.0)] {
            b.at(v3(x, 0.20 + 0.080 * i as f32, z * 0.0165), Quat::IDENTITY);
            b.blob(1, |d| d * 0.0052);
            b.pop();
        }
    }
    b.with(gold);
    b.lathe(&[(0.0165, 0.930), (0.0260, 0.945), (0.0260, 1.150), (0.0180, 1.170), (0.0120, 1.190)], 8, true);
    let s = [(0.0, 0.009, 0.009), (0.12, 0.022, 0.022), (0.30, 0.019, 0.019), (1.0, 0.0, 0.0)];
    blade(b, 1.170, 0.330, 0.018, 0.44, &s, good(), keen());
    // The blade: a crescent on the left.
    let v = |x: f32, y: f32| v3(-x, 1.045 + y, 0.0);
    let (inner, outer): (Vec<Vec3>, Vec<Vec3>) = ((0..=10).map(|i| { let a = lerp(-1.0, 1.0, i as f32 / 10.0); v(0.120 + 0.028 * (1.0 - a * a), a * 0.120) }).collect(), (0..=10).map(|i| { let a = lerp(-1.0, 1.0, i as f32 / 10.0); v(0.152 + 0.056 * (1.0 - a * a), a * 0.158) }).collect());
    let root = [v(0.020, -0.050), v(0.020, 0.050)];
    for z in [-1.0f32, 1.0] {
        let lift = |p: Vec3, t: f32| p + Vec3::Z * z * t;
        let mut tri = |p: Vec3, q: Vec3, r: Vec3| if ((q - p).cross(r - p).z > 0.0) == (z > 0.0) { b.tri3(p, q, r) } else { b.tri3(p, r, q) };
        for i in 0..10 {
            let u = i as f32 / 10.0;
            let (a, c) = (root[0].lerp(root[1], u), root[0].lerp(root[1], u + 0.1));
            tri(lift(a, 0.0100), lift(inner[i], 0.0060), lift(inner[i + 1], 0.0060));
            tri(lift(a, 0.0100), lift(inner[i + 1], 0.0060), lift(c, 0.0100));
        }
        b.with(keen());
        let mut tri = |p: Vec3, q: Vec3, r: Vec3| if ((q - p).cross(r - p).z > 0.0) == (z > 0.0) { b.tri3(p, q, r) } else { b.tri3(p, r, q) };
        for i in 0..10 {
            tri(lift(inner[i], 0.0060), outer[i], lift(inner[i + 1], 0.0060));
            tri(lift(inner[i + 1], 0.0060), outer[i], outer[i + 1]);
        }
        b.with(good());
    }
    // The hand, on the right, with a cuff: this way, please.
    let mut f = Field::default();
    let y = 1.050;
    let g = 0u8;
    f.limb(g, v3(0.020, y, 0.0), v3(0.066, y, 0.0), 0.0170, 0.0240, 0.010);
    f.block(g, v3(0.112, y, 0.0), v3(0.036, 0.033, 0.0140), Quat::IDENTITY, 0.012, 0.014);
    f.limb(g, v3(0.140, y + 0.021, 0.0), v3(0.232, y + 0.020, 0.0), 0.0110, 0.0088, 0.006);
    for i in 0..3 {
        let yy = y + 0.002 - 0.0185 * i as f32;
        f.limb(g, v3(0.136, yy, 0.006), v3(0.160 - 0.005 * i as f32, yy, 0.010), 0.0102, 0.0100, 0.004);
        f.limb(g, v3(0.160 - 0.005 * i as f32, yy, 0.010), v3(0.136, yy, 0.0195), 0.0098, 0.0088, 0.004);
    }
    f.limb(g, v3(0.094, y + 0.030, 0.004), v3(0.132, y + 0.047, 0.010), 0.0110, 0.0092, 0.008);
    cast(b, &f, 0.0056, &|_| gold);
    b.with(blue);
    b.cylinder(v3(0.050, y, 0.0), v3(0.076, y, 0.0), 0.0300, 0.0330, 14, true);
    b.with(cloth(0xf4f0e4));
    b.cylinder(v3(0.074, y, 0.0), v3(0.083, y, 0.0), 0.0290, 0.0300, 14, true);
}

// ---------------------------------------------------------------- Work

/// Joss Ferrow says that anybody can hit hard.
fn tiny_hammer(b: &mut Builder) {
    b.with(wood(0xb58a58));
    b.lathe(&rounded(&[(0.0, -0.062), (0.0105, -0.056), (0.0085, 0.0), (0.0062, 0.058), (0.0058, 0.092)], 12), 9, false);
    b.with(cloth(0xb8382a));
    b.lathe(&[(0.0100, -0.034), (0.0104, -0.030), (0.0098, -0.020), (0.0092, -0.016)], 9, true);
    b.at(v3(0.0, 0.092, 0.0), Quat::from_rotation_z(PI * 0.5));
    b.with(good());
    b.lathe(&[(0.0, -0.034), (0.0105, -0.034), (0.0118, -0.030), (0.0118, -0.022), (0.0078, -0.016), (0.0090, 0.0), (0.0078, 0.014), (0.0040, 0.030), (0.0, 0.034)], 12, true);
    b.pop();
    b.with(brass());
    b.lathe(&[(0.0, 0.1050), (0.0068, 0.1035), (0.0080, 0.0960)], 9, true);
}

/// A hand cart with everything on it that has to be somewhere else by morning. The carter stands at the
/// origin and pulls it behind him by the bar in his left hand; its wheels are at [`AXLE`].
fn cart(b: &mut Builder) {
    let (plank, beam) = (cloth(0x9b7448), cloth(0x6c4c2e));
    let black = steel(0x4a4c56, 0.46);
    let c = AXLE;
    // Bed: five boards on two beams, and an axle.
    for i in 0..5 {
        b.with(plank.tint([1.0, 0.90, 1.06, 0.94, 1.0][i]));
        b.cube(v3(c.x + (i as f32 - 2.0) * 0.128, 0.560, c.z), v3(0.061, 0.016, 0.560), 0.005);
    }
    b.with(beam);
    for x in [-0.240f32, 0.240] {
        b.cube(v3(c.x + x, 0.522, c.z), v3(0.030, 0.026, 0.600), 0.006);
    }
    b.cube(v3(c.x, 0.470, c.z), v3(0.330, 0.028, 0.032), 0.006);
    b.with(black);
    b.cylinder(v3(c.x - 0.430, c.y, c.z), v3(c.x + 0.430, c.y, c.z), 0.0150, 0.0150, 10, true);
    for x in [-0.250f32, 0.250] {
        b.cube(v3(c.x + x, (c.y + 0.48) * 0.5, c.z), v3(0.014, (0.48 - c.y) * 0.5 + 0.020, 0.030), 0.003);
    }
    // Sides: posts and one rail each.
    b.with(beam);
    for z in [-0.520f32, 0.0, 0.520] {
        for x in [-1.0f32, 1.0] {
            b.cube(v3(c.x + x * 0.326, 0.690, c.z + z), v3(0.016, 0.155, 0.022), 0.004);
        }
    }
    b.with(plank);
    for x in [-1.0f32, 1.0] {
        for y in [0.690f32, 0.800] {
            b.cube(v3(c.x + x * 0.346, y, c.z), v3(0.010, 0.036, 0.580), 0.004);
        }
    }
    // The shaft, and the bar at its end.
    b.with(beam);
    b.beam(v3(c.x, 0.540, c.z - 0.560), v3(BAR.x + 0.02, BAR.y - 0.030, BAR.z + 0.060), 0.046, 0.040, Vec3::Y, 0.006);
    b.cylinder(BAR - Vec3::X * 0.150, BAR + Vec3::X * 0.150, 0.0165, 0.0165, 9, true);
    b.with(black);
    b.cylinder(BAR + v3(0.004, -0.012, 0.022), BAR + v3(0.036, -0.012, 0.022), 0.0280, 0.0280, 10, true);
    // The load: a barrel, two crates, a sack, a chair upside down, and a roof of canvas over half of it.
    b.at(v3(c.x - 0.130, 0.576, c.z - 0.330), Quat::IDENTITY);
    b.with(plank.tint(0.86));
    b.lathe(&rounded(&[(0.150, 0.0), (0.182, 0.120), (0.188, 0.220), (0.182, 0.320), (0.150, 0.440)], 14), 16, false);
    b.disc(0.432, 0.150, 16, true);
    b.with(black);
    for (y, r) in [(0.060f32, 0.1690f32), (0.150, 0.1880), (0.290, 0.1880), (0.380, 0.1690)] {
        b.lathe(&[(r, y - 0.013), (r + 0.004, y - 0.011), (r + 0.004, y + 0.011), (r, y + 0.013)], 16, true);
    }
    b.pop();
    for (p, h, a, k) in [(v3(0.120, 0.724, 0.110), v3(0.165, 0.148, 0.190), 0.05f32, 1.0f32), (v3(-0.160, 0.700, 0.150), v3(0.110, 0.124, 0.180), -0.08, 0.9), (v3(0.090, 0.976, 0.120), v3(0.130, 0.104, 0.140), 0.32, 1.08)] {
        b.at(v3(c.x, 0.0, c.z) + p, Quat::from_rotation_y(a));
        b.with(plank.tint(k)).cube(Vec3::ZERO, h, 0.005);
        b.with(beam.tint(1.1));
        for x in [-1.0f32, 1.0] {
            for z in [-1.0f32, 1.0] {
                b.cube(v3(x * (h.x - 0.012), 0.0, z * (h.z + 0.003)), v3(0.015, h.y + 0.003, 0.006), 0.002);
            }
        }
        b.pop();
    }
    b.with(cloth(0xc7b48c));
    b.at(v3(c.x + 0.170, 0.690, c.z - 0.330), Quat::IDENTITY);
    b.blob(3, |d| { let e = |x: f32| x.abs().powf(0.7) * x.signum(); v3(e(d.x) * 0.125, e(d.y) * 0.125 + 0.010 * (d.x * 9.0).sin(), e(d.z) * 0.155) });
    b.tuft(v3(0.0, 0.105, 0.0), v3(0.25, 1.0, 0.1), Vec3::Z, 0.085, 0.036, 0.0);
    b.pop();
    b.with(cloth(0xa03a30));
    b.at(v3(c.x - 0.110, 1.020, c.z + 0.250), Quat::from_rotation_z(0.12) * Quat::from_rotation_x(PI * 0.94));
    b.cube(v3(0.0, 0.0, 0.0), v3(0.150, 0.014, 0.150), 0.005);
    for (x, z) in [(-0.130f32, -0.130f32), (0.130, -0.130), (-0.130, 0.130), (0.130, 0.130)] {
        b.cylinder(v3(x, -0.010, z), v3(x * 1.12, -0.270, z * 1.12), 0.0125, 0.0100, 7, true);
    }
    b.pop();
    // Rope over all of it. He tied that himself.
    b.with(cloth(0xd9c79a));
    for (z, peak) in [(-0.180f32, 1.045f32), (0.230, 1.100)] {
        let line = [v3(-0.352, 0.660, z), v3(-0.330, 0.900, z), v3(-0.120, peak, z), v3(0.150, peak + 0.012, z), v3(0.330, 0.900, z), v3(0.352, 0.660, z)].map(|p| p + v3(c.x, 0.0, c.z));
        b.tube(&(0..=24).map(|i| curve(&line, i as f32 / 24.0)).collect::<Vec<_>>(), &[0.0085; 25], 6, 1.0, Vec3::Z, true);
    }
}
/// Where the carter's left hand holds the bar of the cart, and the middle of its axle, seen from his feet.
pub const BAR: Vec3 = Vec3::new(-0.235, 0.905, 0.195);
pub const AXLE: Vec3 = Vec3::new(-0.235, 0.410, 1.420);
/// How far apart its wheels are.
pub const TRACK: f32 = 0.86;

/// A wheel of it, round the X axis, with its hub at the origin; one spoke is newer than the others.
fn wheel(b: &mut Builder) {
    let (rim, spoke) = (cloth(0x7c5732), cloth(0x9b7448));
    let r = AXLE.y;
    b.push(Mat4::from_rotation_z(PI * 0.5));
    b.with(steel(0x4a4c56, 0.46));
    b.lathe(&[(r - 0.012, -0.026), (r, -0.024), (r, 0.024), (r - 0.012, 0.026)], 40, true);
    b.with(rim);
    b.lathe(&[(r - 0.060, -0.020), (r - 0.010, -0.026), (r - 0.010, 0.026), (r - 0.060, 0.020), (r - 0.060, -0.020)], 40, true);
    b.lathe(&[(0.0, -0.062), (0.040, -0.060), (0.058, -0.030), (0.060, 0.030), (0.040, 0.060), (0.0, 0.062)], 14, true);
    for i in 0..10 {
        let a = i as f32 / 10.0 * TAU;
        let o = v3(a.sin(), 0.0, a.cos());
        b.with(if i == 3 { cloth(0xd8b074) } else { spoke });
        b.cylinder(o * 0.050, o * (r - 0.050), 0.0170, 0.0135, 7, false);
    }
    b.pop();
}

/// Builds one of them. False if it is not one of ours.
pub(crate) fn build(g: Gear, b: &mut Builder) -> bool {
    match g {
        Gear::Long0 => long(b, 0, false),
        Gear::Long0Cut => long(b, 0, true),
        Gear::Long1 => long(b, 1, true),
        Gear::Long2 => long(b, 2, true),
        Gear::Twin0 => twin(b, 0, false),
        Gear::Twin0Cut => twin(b, 0, true),
        Gear::Twin1 => twin(b, 1, true),
        Gear::Twin2 => twin(b, 2, true),
        Gear::Gavel0 => gavel(b, 0, false),
        Gear::Gavel0Cut => gavel(b, 0, true),
        Gear::Gavel1 => gavel(b, 1, true),
        Gear::Gavel2 => gavel(b, 2, true),
        Gear::Pike0 => pike(b, 0, false),
        Gear::Pike0Cut => pike(b, 0, true),
        Gear::Pike1 => pike(b, 1, true),
        Gear::Pike2 => pike(b, 2, true),
        Gear::Vantage => vantage(b),
        Gear::Pen => pen(b),
        Gear::Door => door(b, Half::Both),
        Gear::HalfDoor => door(b, Half::One),
        Gear::DoorPiece => door(b, Half::Four),
        Gear::Knocker => mace(b),
        Gear::Candlestaff => candlestaff(b),
        Gear::Halberd => halberd(b),
        Gear::Snuff => snuff(b),
        Gear::Lantern => hand_lantern(b),
        Gear::Stub => stub(b),
        Gear::Card => card(b),
        Gear::Glove => glove(b),
        Gear::Cart => cart(b),
        Gear::Wheel => wheel(b),
        Gear::TinyHammer => tiny_hammer(b),
        _ => return crate::people::crane::build(g, b),
    }
    true
}
