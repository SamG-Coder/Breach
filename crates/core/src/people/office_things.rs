//! What the people of the day have in their hands, on their heads, on their desks and on their lapels.
//!
//! In a hand everything stands point up around the grip: +Y goes out past the thumb, +X on from the
//! fingers, and the palm of a right hand looks along -Z, that of a left one along +Z.

use super::office_wear::*;
use crate::body::*;
use crate::math::*;
use crate::mesh::*;
use crate::tailor::grid;
use glam::{Mat4, Quat, Vec2, Vec3};

const INK: u32 = 0x14151f;
const PAPER: u32 = 0xf4ede0;
const STAMP: u32 = 0xff4b2e;
const AMBER: u32 = 0xffb648;

/// Lies down what stands up, so that its top looks along +Z.
fn faced(b: &mut Builder) {
    b.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
}
/// A circle in the plane one looks at.
fn hoop(c: Vec3, r: f32, n: usize) -> Vec<Vec3> {
    (0..=n).map(|i| { let a = i as f32 / n as f32 * TAU; c + v3(a.sin(), a.cos(), 0.0) * r }).collect()
}

// ---------------------------------------------------------------- Lettering

/// The strokes of the few letters that stand on things here, on a grid four wide and six high.
fn strokes(c: char) -> &'static str {
    match c {
        'A' => "0004264440 0242",
        'B' => "00063645443303 3342413000",
        'C' => "4536160501103041",
        'D' => "00063645413000",
        'E' => "46060040 0333",
        'H' => "0006 4046 0343",
        'K' => "0006 4602 1340",
        'L' => "060040",
        'O' => "100105163645413010",
        'R' => "00063645443303 2340",
        'S' => "453616050413334241301001",
        'T' => "0646 2620",
        'W' => "0610233046",
        'Y' => "062346 2320",
        '1' => "142620 1030",
        '4' => "30360242",
        '\'' => "2625",
        _ => "",
    }
}

/// A line of letters `h` high on the local XY plane, its middle at the origin, read from +Z.
fn write(b: &mut Builder, text: &str, h: f32, pen: f32) {
    let k = h / 6.0;
    let x0 = -(text.chars().count() as f32 * 0.86 - 0.19) * h * 0.5;
    for (i, c) in text.chars().enumerate() {
        let foot = Vec2::new(x0 + i as f32 * 0.86 * h, -h * 0.5);
        for s in strokes(c).split(' ') {
            let d: Vec<Vec2> = s.as_bytes().chunks_exact(2).map(|q| foot + Vec2::new((q[0] - b'0') as f32, (q[1] - b'0') as f32) * k).collect();
            for w in d.windows(2) {
                let along = (w[1] - w[0]).normalize_or(Vec2::X) * pen * h * 0.5;
                let side = Vec2::new(-along.y, along.x);
                let (p, q) = (w[0] - along * 0.9, w[1] + along * 0.9);
                b.quad((p - side).extend(0.0), (q - side).extend(0.0), (q + side).extend(0.0), (p + side).extend(0.0));
            }
        }
    }
}

// ---------------------------------------------------------------- On paper, on cloth

/// Six sides, sharpened at `tip`, chewed at the other end.
pub(crate) fn pencil(b: &mut Builder, tip: Vec3, end: Vec3, r: f32, c: u32) {
    let (d, len) = ((end - tip).normalize(), tip.distance(end));
    let at = |x: f32| tip + d * x;
    b.with(plain(0x2a2a30, 0.5));
    b.cylinder(at(r * 1.2), tip, r * 0.36, 0.0001, 6, false);
    b.with(plain(0xecca9c, 0.8));
    b.cylinder(at(r * 3.8), at(r * 1.2), r, r * 0.36, 6, false);
    b.with(plain(c, 0.4));
    b.cylinder(at(r * 3.8), at(len - r * 3.8), r, r, 6, true);
    b.with(chrome());
    b.cylinder(at(len - r * 3.8), at(len - r * 1.8), r * 1.10, r * 1.10, 8, true);
    b.with(plain(0xf0969c, 0.8));
    b.cylinder(at(len - r * 1.8), end, r * 1.02, r * 0.86, 8, true);
}

/// A sticky note that hangs from its upper edge at the origin, `half` its half width, and says
/// something short in a hurry. `seed` makes no two the same, `round` is one over the radius of what it
/// sticks to.
pub(crate) fn sticky(b: &mut Builder, c: u32, seed: u32, half: f32, round: f32) {
    let at = |u: f32, v: f32, lift: f32| { let x = (u * 2.0 - 1.0) * half; v3(x, -2.0 * half * v, half * 0.46 * v.powf(2.6) * lerp(0.7, 1.3, u) - 0.5 * round * x * x * (1.0 - v * v) + lift) };
    for (lift, m, out) in [(0.0f32, plain(c, 0.85), 1.0f32), (-0.010 * half, plain(c, 0.85).tint(0.66), -1.0)] {
        b.with(m);
        let net: Vec<Vec<Vec3>> = (0..=6).map(|j| (0..=4).map(|i| at(i as f32 / 4.0, j as f32 / 6.0, lift)).collect()).collect();
        grid(b, &net, &|_| Vec3::Z * out);
    }
    b.with(plain(0x2a3048, 0.8));
    let r = |q: u32| hash01(seed as i32, q as i32, 5);
    for i in 0..4 {
        let v = 0.19 + 0.185 * i as f32;
        let wide = if i == 3 { 0.30 } else { lerp(0.46, 0.74, r(i)) };
        let line: Vec<Vec3> = (0..=18).map(|k| { let t = k as f32 / 18.0; at(0.13 + wide * t, v + 0.030 * (t * wide * 46.0 + r(i + 9) * 6.0).sin() * (1.0 - 0.5 * r(k + 20)), 0.022 * half) }).collect();
        b.tube(&line, &[0.030 * half; 19], 4, 0.5, Vec3::Z, true);
    }
}

/// A round brass pin, `r` its radius: a door knocker, ring and all. +Z is up from the cloth. There is
/// a much larger one, at night, on somebody's front door.
pub(crate) fn knocker(b: &mut Builder, r: f32) {
    b.with(brass());
    faced(b);
    b.lathe(&[(0.0, 0.34), (0.52, 0.32), (0.70, 0.42), (0.88, 0.36), (1.0, 0.16), (1.02, 0.0)].map(|p| (p.0 * r, p.1 * r)), 24, false);
    b.pop();
    b.with(brass().tint(0.52));
    b.tube(&hoop(Vec3::Z * r * 0.345, r * 0.60, 24), &[r * 0.045; 25], 5, 1.0, Vec3::Z, false);
    b.with(brass().tint(1.12));
    b.at(v3(0.0, r * 0.42, r * 0.44), Quat::IDENTITY);
    b.blob(2, |d| d * v3(0.24, 0.20, 0.22) * r);
    b.pop();
    b.tube(&hoop(v3(0.0, -r * 0.06, r * 0.56), r * 0.46, 24), &[r * 0.105; 25], 7, 1.0, Vec3::Z, false);
    b.at(v3(0.0, -r * 0.54, r * 0.56), Quat::IDENTITY);
    b.blob(2, |d| d * v3(0.19, 0.17, 0.16) * r);
    b.pop();
}

/// A street lamp at night, in enamel.
pub(crate) fn lamp_badge(b: &mut Builder, r: f32) {
    b.with(brass());
    faced(b);
    b.lathe(&[(0.86, 0.16), (0.94, 0.20), (1.0, 0.12), (1.0, 0.0)].map(|p| (p.0 * r, p.1 * r)), 24, false);
    b.with(plain(0x262c52, 0.3));
    b.disc(0.14 * r, 0.90 * r, 24, true);
    b.with(Mat::glow(0xf2953a, 0.35));
    b.at(v3(0.0, 0.145 * r, -0.26 * r), Quat::IDENTITY);
    b.disc(0.0, 0.42 * r, 20, true);
    b.with(Mat::glow(AMBER, 1.1));
    b.disc(0.015 * r, 0.25 * r, 16, true);
    b.pop();
    b.pop();
    b.with(plain(PAPER, 0.5));
    b.cube(v3(0.0, -0.30, 0.17) * r, v3(0.045, 0.40, 0.035) * r, 0.0);
    b.cube(v3(0.0, -0.70, 0.17) * r, v3(0.17, 0.050, 0.040) * r, 0.0);
    b.cube(v3(0.0, 0.075, 0.18) * r, v3(0.15, 0.040, 0.040) * r, 0.0);
    b.prism(&[Vec2::new(-0.19, 0.49) * r, Vec2::new(0.19, 0.49) * r, Vec2::new(0.0, 0.66) * r], 0.14 * r, 0.22 * r);
}

/// The pins on Tam's ribbon, a dozen of them, `r` big. The first is a lamp; it was bought twice.
pub(crate) fn pin(b: &mut Builder, which: usize, r: f32) {
    let enamel = |c: u32| plain(c, 0.25);
    let round = |b: &mut Builder, c: u32, k: f32| {
        b.with(brass());
        faced(b);
        b.lathe(&[(0.84, 0.20), (0.94, 0.25), (1.0, 0.14), (1.0, 0.0)].map(|p| (p.0 * r * k, p.1 * r)), 18, false);
        b.with(enamel(c));
        b.disc(0.18 * r, 0.88 * r * k, 18, true);
        b.pop();
    };
    let dot = |b: &mut Builder, c: u32, x: f32, y: f32, k: f32| {
        b.with(enamel(c));
        b.at(v3(x, y, 0.20) * r, Quat::from_rotation_x(PI * 0.5));
        b.disc(0.0, k * r, 10, true);
        b.pop();
    };
    let p2 = |l: &[(f32, f32)]| -> Vec<Vec2> { l.iter().map(|q| Vec2::new(q.0, q.1) * r).collect() };
    match which % 12 {
        0 => lamp_badge(b, r * 1.22),
        1 => {
            b.with(enamel(0xffd23f));
            for i in 0..5 {
                b.at(Vec3::ZERO, Quat::from_rotation_z(i as f32 * TAU / 5.0));
                b.prism(&p2(&[(-0.38, 0.30), (0.0, -0.1), (0.38, 0.30), (0.0, 1.15)]), 0.0, 0.24 * r);
                b.pop();
            }
        }
        2 => {
            b.with(enamel(0xe8364f));
            for x in [-0.42f32, 0.42] {
                b.at(v3(x, 0.26, 0.10) * r, Quat::from_rotation_z(-x * 1.5));
                b.blob(2, |d| d * v3(0.56, 0.62, 0.22) * r);
                b.pop();
            }
            b.prism(&p2(&[(-0.86, 0.02), (0.0, -0.98), (0.86, 0.02), (0.0, 0.42)]), 0.0, 0.26 * r);
        }
        3 => {
            round(b, 0x23202c, 0.95);
            b.with(enamel(0x23202c));
            for x in [-1.0f32, 1.0] {
                b.prism(&p2(&if x > 0.0 { [(0.20, 0.70), (0.86, 0.40), (0.86, 1.22)] } else { [(-0.86, 0.40), (-0.20, 0.70), (-0.86, 1.22)] }), 0.02 * r, 0.20 * r);
                dot(b, 0x9be86a, x * 0.34, 0.10, 0.19);
            }
            dot(b, 0xff9fb0, 0.0, -0.22, 0.10);
        }
        4 => {
            b.with(enamel(0x8c62d8));
            b.at(Vec3::Z * 0.10 * r, Quat::IDENTITY);
            b.blob(2, |d| d * v3(0.76, 0.76, 0.30) * r);
            b.pop();
            b.with(enamel(0xffc04a));
            let ring: Vec<Vec3> = (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; Quat::from_rotation_z(0.42) * v3(a.sin() * 1.22, a.cos() * 0.34, 0.26 + 0.10 * -a.cos()) * r }).collect();
            b.tube(&ring, &[0.095 * r; 21], 5, 0.7, Vec3::Z, false);
        }
        5 => {
            for (i, c) in [0xe8483cu32, 0xffc83d, 0x3fb56a, 0x3c7ad8].into_iter().enumerate() {
                let q = 1.02 - 0.20 * i as f32;
                b.with(enamel(c));
                let arc: Vec<Vec3> = (0..=12).map(|k| { let a = lerp(-PI * 0.5, PI * 0.5, k as f32 / 12.0); v3(a.sin() * q, a.cos() * q - 0.42, 0.12) * r }).collect();
                b.tube(&arc, &[0.115 * r; 13], 5, 1.0, Vec3::Z, true);
            }
        }
        6 => {
            round(b, 0xfdfbf4, 1.0);
            b.with(enamel(0xe8483c));
            b.cube(v3(0.0, 0.22, 0.22) * r, v3(0.13, 0.36, 0.05) * r, 0.0);
            dot(b, 0xe8483c, 0.0, -0.42, 0.16);
        }
        7 => {
            b.with(enamel(0xf6ead0));
            b.prism(&p2(&[(-0.30, 0.0), (-0.38, -0.90), (0.38, -0.90), (0.30, 0.0)]), 0.0, 0.22 * r);
            b.with(enamel(0xe0402f));
            b.at(v3(0.0, 0.08, 0.10) * r, Quat::IDENTITY);
            b.blob(2, |d| v3(d.x, d.y.max(-0.12) * 0.86, d.z * 0.26) * r);
            b.pop();
            for (x, y, k) in [(-0.42f32, 0.34f32, 0.16f32), (0.10, 0.56, 0.19), (0.50, 0.20, 0.14)] {
                b.with(enamel(0xfffaf0));
                b.at(v3(x, y, 0.30) * r, Quat::IDENTITY);
                b.blob(1, |d| d * v3(1.0, 1.0, 0.4) * k * r);
                b.pop();
            }
        }
        8 => {
            b.with(enamel(0xfbf8f0));
            b.at(Vec3::Z * 0.10 * r, Quat::from_rotation_z(0.30));
            b.cube(Vec3::ZERO, v3(0.74, 0.74, 0.12) * r, 0.05 * r);
            for (x, y) in [(-0.38f32, 0.38f32), (0.38, -0.38), (0.0, 0.0), (-0.38, -0.38), (0.38, 0.38)] {
                b.with(enamel(0x20222e));
                b.at(v3(x, y, 0.125) * r, Quat::from_rotation_x(PI * 0.5));
                b.disc(0.0, 0.14 * r, 8, true);
                b.pop();
            }
            b.pop();
        }
        9 => {
            round(b, 0x2b4fa8, 1.0);
            b.with(enamel(0xffd23f));
            b.prism(&p2(&[(-0.36, -0.10), (0.16, -0.02), (0.30, 0.66)]), 0.18 * r, 0.26 * r);
            b.prism(&p2(&[(0.36, 0.10), (-0.16, 0.02), (-0.30, -0.66)]), 0.18 * r, 0.26 * r);
        }
        10 => {
            // Yellow, white, purple, black.
            b.with(brass());
            b.cube(v3(0.0, 0.0, 0.07) * r, v3(1.06, 0.76, 0.07) * r, 0.03 * r);
            for (i, c) in [0xfff04au32, 0xffffff, 0x9a5cd0, 0x26242c].into_iter().enumerate() {
                b.with(enamel(c));
                b.cube(v3(0.0, 0.50 - 0.333 * i as f32, 0.16) * r, v3(0.98, 0.166, 0.04) * r, 0.0);
            }
        }
        _ => {
            // Somebody who is no longer with us, and does not mind.
            b.with(enamel(0xf6f8ff));
            b.at(v3(0.0, 0.10, 0.08) * r, Quat::IDENTITY);
            b.blob(2, |d| v3(d.x * 0.74, d.y.max(-0.3) * 0.92, d.z * 0.24) * r);
            b.pop();
            for x in [-0.48f32, 0.0, 0.48] {
                b.prism(&p2(&[(x - 0.26, -0.10), (x - 0.22, -0.72), (x + 0.22, -0.72), (x + 0.26, -0.10)]), 0.0, 0.20 * r);
            }
            for x in [-0.26f32, 0.26] {
                b.with(enamel(0x22242e));
                b.at(v3(x, 0.26, 0.31) * r, Quat::IDENTITY);
                b.blob(1, |d| d * v3(0.10, 0.17, 0.05) * r);
                b.pop();
            }
        }
    }
}

// ---------------------------------------------------------------- Keys

/// A key that hangs from the origin, `len` long.
fn key(b: &mut Builder, len: f32, m: Mat, old: bool) {
    let r = if old { 0.0085 } else { 0.0075 };
    b.with(m);
    b.tube(&hoop(v3(0.0, -r, 0.0), r, 14), &[if old { 0.0020 } else { 0.0026 }; 15], 5, if old { 1.0 } else { 0.5 }, Vec3::Z, false);
    if old {
        b.cylinder(v3(0.0, -r * 2.0, 0.0), v3(0.0, -len, 0.0), 0.0021, 0.0021, 6, true);
        b.cube(v3(0.0065, -len + 0.0065, 0.0), v3(0.0058, 0.0055, 0.0012), 0.0);
        b.cube(v3(0.0080, -len + 0.0170, 0.0), v3(0.0040, 0.0022, 0.0012), 0.0);
    } else {
        b.cube(v3(0.0, -(len + r * 2.0) * 0.5, 0.0), v3(0.0026, (len - r * 2.0) * 0.5, 0.0011), 0.0);
        for (i, w) in [0.0022f32, 0.0036, 0.0018, 0.0030].into_iter().enumerate() {
            b.cube(v3(0.0024 + w * 0.5, -len + 0.0030 + 0.0052 * i as f32, 0.0), v3(w * 0.5, 0.0017, 0.0010), 0.0);
        }
    }
}

/// A clip, a ring, and every key of a house with fourteen floors that still needs one. +Z is away
/// from the hip.
pub(crate) fn keys(b: &mut Builder) {
    b.with(chrome());
    let clip: Vec<Vec3> = [(0.0f32, 0.030f32), (0.0095, 0.022), (0.0100, 0.000), (0.0, -0.010), (-0.0100, 0.000), (-0.0095, 0.022), (0.0, 0.030)].iter().map(|q| v3(q.0, q.1, 0.0130)).collect();
    b.tube(&clip, &[0.0026; 7], 6, 1.0, Vec3::Z, false);
    let c = v3(0.0, -0.0300, 0.0150);
    b.tube(&hoop(c, 0.0230, 22), &[0.0019; 23], 6, 1.0, Vec3::Z, false);
    let (old, gilt, steel_) = (steel(0x6e6258, 0.5), steel(0xd2a848, 0.32), chrome());
    for (i, (a, len, m, is_old)) in [(2.42f32, 0.040f32, steel_, false), (2.68, 0.047, gilt, false), (2.92, 0.043, steel_, false), (3.14, 0.066, old, true), (3.36, 0.045, gilt, false), (3.60, 0.041, steel_, false), (3.86, 0.052, gilt.tint(0.8), true)].into_iter().enumerate() {
        let p = c + v3(a.sin(), a.cos(), 0.0) * 0.0230;
        b.at(p + Vec3::Z * (0.0030 * (i % 3) as f32 - 0.0020), Quat::from_rotation_z((PI - a) * 0.52) * Quat::from_rotation_y(0.35 * (i as f32 - 3.0)));
        key(b, len, m, is_old);
        b.pop();
    }
}

/// The key to a front door, on a tag of its own: number 14. It lies on Nell's desk, flat, tag up.
pub(crate) fn keyring(b: &mut Builder) {
    b.with(chrome());
    let ring: Vec<Vec3> = (0..=22).map(|i| { let a = i as f32 / 22.0 * TAU; v3(a.sin() * 0.0140, 0.0022, a.cos() * 0.0140) }).collect();
    b.tube(&ring, &[0.0014; 23], 6, 1.0, Vec3::Y, false);
    b.at(v3(0.0115, 0.0016, -0.0070), Quat::from_rotation_y(-0.9) * Quat::from_rotation_x(-PI * 0.5));
    key(b, 0.052, brass(), true);
    b.pop();
    // The tag is a small front door, painted red.
    b.at(v3(-0.0290, 0.0030, 0.0130), Quat::from_rotation_y(0.42) * Quat::from_rotation_x(-PI * 0.5));
    b.with(plain(0x8c2f2a, 0.35));
    b.cube(Vec3::ZERO, v3(0.0150, 0.0230, 0.0026), 0.0012);
    b.with(plain(0x8c2f2a, 0.35).tint(0.66));
    for y in [-0.0110f32, 0.0035] {
        for x in [-0.0062f32, 0.0062] {
            b.cube(v3(x, y - 0.0010, 0.0027), v3(0.0044, 0.0056, 0.0004), 0.0);
        }
    }
    b.with(plain(0xfff2cc, 0.4));
    b.at(v3(0.0, 0.0155, 0.0032), Quat::IDENTITY);
    write(b, "14", 0.0100, 0.20);
    b.pop();
    b.pop();
    b.with(chrome());
    b.tube(&[v3(-0.0120, 0.0030, 0.0050), v3(-0.0155, 0.0052, 0.0075), v3(-0.0180, 0.0036, 0.0080)], &[0.0010; 3], 5, 1.0, Vec3::Y, true);
}

// ---------------------------------------------------------------- In the hand

/// WORLD'S OKAYEST BOSS. The coffee in it is worse. Held by the handle, the writing away from him.
pub(crate) fn mug(b: &mut Builder) {
    let china = plain(0xfbf8f0, 0.28);
    let (r, low, high) = (0.0400f32, -0.0480f32, 0.0500f32);
    b.at(v3(0.0, 0.0, -0.0660), Quat::IDENTITY);
    b.with(china);
    b.lathe(&[(0.0, low), (r * 0.90, low), (r * 0.99, low + 0.0045), (r, low + 0.012), (r, high - 0.002), (r - 0.0014, high + 0.0008), (r - 0.0036, high - 0.0006), (r - 0.0046, high - 0.012), (r - 0.0050, 0.020)], 32, false);
    b.with(plain(0x4a2c1c, 0.18));
    b.disc(high - 0.0130, r - 0.0040, 28, true);
    b.with(plain(0x7a5030, 0.3));
    let froth: Vec<Vec3> = (0..=28).map(|i| { let a = i as f32 / 28.0 * TAU; v3(a.sin() * (r - 0.0052), high - 0.0128, a.cos() * (r - 0.0052)) }).collect();
    b.tube(&froth, &[0.0011; 29], 4, 0.6, Vec3::Y, false);
    // Where he has drunk from it since nine.
    b.with(plain(0x8a5c38, 0.5));
    b.tube(&[v3(-0.6, 0.0, 0.8).normalize() * (r + 0.0002) + Vec3::Y * (high - 0.001), v3(-0.6, 0.0, 0.8).normalize() * (r + 0.0005) + Vec3::Y * (high - 0.016), v3(-0.58, 0.0, 0.81).normalize() * (r + 0.0003) + Vec3::Y * (high - 0.027)], &[0.0018, 0.0012, 0.0019], 5, 0.4, v3(-0.6, 0.0, 0.8), true);
    // Written flat, then wound round the mug.
    let mut text = Builder::new();
    for (words, y, h, c, pen) in [("WORLD'S", 0.0255f32, 0.0108f32, INK, 0.17f32), ("OKAYEST", 0.0090, 0.0118, 0xe0432a, 0.21), ("BOSS", -0.0165, 0.0225, INK, 0.21)] {
        text.with(plain(c, 0.5));
        text.at(Vec3::Y * y, Quat::IDENTITY);
        write(&mut text, words, h, pen);
        text.pop();
    }
    for v in &mut text.mesh.verts {
        let a = -v.pos[0] / r;
        let out = v3(a.cos(), 0.0, a.sin());
        v.pos = (out * (r + 0.0005) + Vec3::Y * v.pos[1]).into();
        v.normal = pack_normal(out, 0.0);
    }
    b.mesh.append(&text.finish(), b.xf);
    b.pop();
    b.with(china.tint(0.94));
    b.tube(&[v3(0.0, 0.0300, -0.0300), v3(0.0, 0.0340, -0.0140), v3(0.0, 0.0250, 0.0010), v3(0.0, 0.0040, 0.0050), v3(0.0, -0.0170, 0.0000), v3(0.0, -0.0270, -0.0140), v3(0.0, -0.0270, -0.0300)], &[0.0064, 0.0062, 0.0060, 0.0060, 0.0060, 0.0062, 0.0064], 8, 0.72, Vec3::X, false);
}

/// Everything the trolley has: held by its right end, the rest of it reaches over to the other hand.
pub(crate) fn tray(b: &mut Builder) {
    b.at(v3(0.0, 0.004, -0.2150), Quat::from_rotation_y(PI * 0.5));
    // From here on x runs along the tray and z across it.
    let (w, d) = (0.2150f32, 0.1450f32);
    let teal = plain(0x2f8f8a, 0.4);
    b.with(teal);
    b.cube(Vec3::ZERO, v3(w, 0.0040, d), 0.003);
    b.with(teal.tint(1.25));
    let rim: Vec<Vec3> = [(-1.0f32, -0.86f32), (-0.92, -1.0), (0.92, -1.0), (1.0, -0.86), (1.0, 0.86), (0.92, 1.0), (-0.92, 1.0), (-1.0, 0.86), (-1.0, -0.86)].iter().map(|q| v3(q.0 * w, 0.0130, q.1 * d)).collect();
    b.tube(&rim, &[0.0065; 9], 7, 1.0, Vec3::Y, false);
    b.with(teal.tint(0.8));
    for s in rim.windows(2) {
        b.beam(s[0] - Vec3::Y * 0.007, s[1] - Vec3::Y * 0.007, 0.0040, 0.0140, Vec3::Y, 0.0);
    }
    b.with(plain(0xf3ead6, 0.8));
    b.cube(v3(0.0, 0.0046, 0.0), v3(w * 0.90, 0.0010, d * 0.86), 0.0);
    // Three bags of crisps, leaning on each other.
    for (x, z, turn, lean, c, band) in [(-0.150f32, -0.058f32, 0.16f32, -0.30f32, 0xe0503au32, 0xfff0c8u32), (-0.086, -0.070, -0.10, -0.36, 0x3f7fcf, 0xfdf6e4), (-0.022, -0.062, 0.08, -0.28, 0x3fa368, 0xffe28a)] {
        b.at(v3(x, 0.054, z), Quat::from_rotation_y(turn) * Quat::from_rotation_x(lean));
        b.with(plain(c, 0.35));
        b.blob(3, |d| { let e = |x: f32, p: f32| x.abs().powf(p) * x.signum(); let (x, y) = (e(d.x, 0.5), e(d.y, 0.5)); v3(x * 0.0300, y * 0.0440, d.z * 0.0150 * (1.0 - y.abs().powi(4)).max(0.05)) });
        b.with(plain(c, 0.35).tint(0.7));
        for y in [-0.0455f32, 0.0455] {
            b.cube(v3(0.0, y, 0.0), v3(0.0300, 0.0040, 0.0010), 0.0);
        }
        b.with(plain(band, 0.5));
        b.at(v3(0.0, 0.006, 0.0140), Quat::from_rotation_z(0.10) * Quat::from_rotation_x(PI * 0.5));
        b.push(Mat4::from_scale(v3(1.0, 1.0, 0.72)));
        b.disc(0.0010, 0.0190, 18, true);
        b.pop();
        b.pop();
        b.pop();
    }
    // A doughnut that everybody is too polite to take.
    b.at(v3(0.062, 0.018, 0.050), Quat::from_rotation_x(0.08));
    let ring: Vec<Vec3> = (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; v3(a.sin() * 0.0240, 0.0, a.cos() * 0.0240) }).collect();
    b.with(plain(0xd9a05c, 0.7));
    b.tube(&ring, &[0.0140; 25], 10, 0.86, Vec3::Y, false);
    b.with(plain(0xf59ab4, 0.25));
    b.tube(&ring.iter().map(|p| *p + Vec3::Y * 0.0034).collect::<Vec<_>>(), &(0..=24).map(|i| 0.0128 + 0.0008 * (i as f32 * 1.9).sin()).collect::<Vec<_>>(), 10, 0.80, Vec3::Y, false);
    for i in 0..14 {
        let a = i as f32 * 2.4;
        let q = 0.0240 + 0.0060 * (i as f32 * 1.7).sin();
        b.with(plain([0xfff4d8, 0x3f7fcf, 0xffd23f, 0x3fa368][i % 4], 0.4));
        b.at(v3(a.sin() * q, 0.0140, a.cos() * q), Quat::from_rotation_y(a * 1.7));
        b.cube(Vec3::ZERO, v3(0.0028, 0.0009, 0.0009), 0.0);
        b.pop();
    }
    b.pop();
    // A banana, an apple, a carton with a straw.
    b.with(plain(0xf7cf3c, 0.5));
    let curve_: Vec<Vec3> = (0..=10).map(|i| { let a = lerp(-0.95, 0.95, i as f32 / 10.0); v3(-0.080 + a.sin() * 0.0640, 0.0200 + (1.0 - a.cos()) * 0.010, 0.092 - a.cos() * 0.0480) }).collect();
    b.tube(&curve_, &[0.0040, 0.0100, 0.0132, 0.0145, 0.0150, 0.0150, 0.0148, 0.0140, 0.0122, 0.0080, 0.0036], 6, 1.0, Vec3::Y, true);
    b.with(plain(0x5a4424, 0.7));
    b.cylinder(curve_[10], curve_[10] + (curve_[10] - curve_[9]).normalize() * 0.0090, 0.0036, 0.0030, 6, true);
    b.at(v3(0.142, 0.036, 0.060), Quat::from_rotation_z(0.10));
    b.with(plain(0xd43c36, 0.3));
    b.blob(3, |d| { let r = (d.x * d.x + d.z * d.z).sqrt(); v3(d.x * 0.0300, d.y * 0.0275 - 0.0070 * smoothstep(0.55, 0.0, r) * d.y.signum(), d.z * 0.0300) });
    b.with(plain(0x5a4424, 0.7));
    b.tube(&[v3(0.0, 0.018, 0.0), v3(0.002, 0.030, 0.0), v3(0.006, 0.038, 0.002)], &[0.0016, 0.0015, 0.0020], 5, 1.0, Vec3::Z, true);
    b.with(plain(0x6cae4a, 0.6));
    b.tuft(v3(0.002, 0.030, 0.0), v3(0.8, 0.5, 0.3), Vec3::Y, 0.0230, 0.0060, 0.1);
    b.pop();
    b.at(v3(0.094, 0.050, -0.066), Quat::from_rotation_y(-0.24));
    b.with(plain(0xfbf4e4, 0.5));
    b.cube(Vec3::ZERO, v3(0.0240, 0.0450, 0.0180), 0.001);
    b.with(plain(0xf08a3c, 0.5));
    b.cube(v3(0.0, -0.018, 0.0), v3(0.0243, 0.0220, 0.0183), 0.001);
    b.at(v3(0.0, 0.016, 0.0186), Quat::from_rotation_x(PI * 0.5));
    b.disc(0.0, 0.0125, 16, true);
    b.pop();
    b.with(plain(0xfdfdfb, 0.4));
    b.tube(&[v3(0.010, 0.044, -0.004), v3(0.012, 0.074, -0.004), v3(0.024, 0.084, -0.004)], &[0.0022; 3], 6, 1.0, Vec3::Z, true);
    b.pop();
    // Biscuits, stacked; the top one has been turned over by somebody who was looking for jam.
    for i in 0..5 {
        b.at(v3(0.164 + 0.002 * (i as f32 * 2.2).sin(), 0.0090 + 0.0076 * i as f32, -0.050 + 0.0020 * (i as f32 * 1.3).cos()), Quat::from_rotation_z(if i == 4 { 0.10 } else { 0.0 }));
        b.with(plain(if i == 4 { 0xc98a4a } else { 0xe2b070 }, 0.8));
        b.lathe(&[(0.0, -0.0034), (0.0230, -0.0034), (0.0250, 0.0), (0.0230, 0.0034), (0.0, 0.0040)], 18, false);
        b.pop();
    }
    b.pop();
}

/// An electric torch as heavy as they used to be: it shines past the thumb.
pub(crate) fn torch(b: &mut Builder, lit: bool) {
    let (paint, rubber) = (plain(0xd8452e, 0.3), plain(0x24242c, 0.7));
    b.with(paint);
    b.lathe(&[(0.0, -0.098), (0.0140, -0.098), (0.0168, -0.094), (0.0172, -0.086), (0.0172, 0.044), (0.0184, 0.052), (0.0235, 0.066)], 18, false);
    b.with(rubber);
    for y in [-0.088f32, 0.0] {
        b.lathe(&[(0.0170, y - 0.006), (0.0186, y - 0.004), (0.0186, y + 0.004), (0.0170, y + 0.006)], 18, false);
    }
    for i in 0..9 {
        // Something for the hand to hold on to.
        let a = i as f32 / 9.0 * TAU;
        b.cube(v3(a.cos() * 0.0172, -0.044, a.sin() * 0.0172), v3(0.0012, 0.0300, 0.0012), 0.0);
    }
    b.with(chrome());
    b.lathe(&[(0.0220, 0.062), (0.0285, 0.080), (0.0305, 0.092), (0.0312, 0.096), (0.0312, 0.108), (0.0290, 0.111), (0.0268, 0.108)], 22, false);
    b.with(if lit { Mat::glow(0xfff0c4, 3.2) } else { plain(0xdce8f0, 0.12) });
    b.disc(0.1075, 0.0272, 22, true);
    b.with(if lit { Mat::glow(0xffffff, 6.0) } else { plain(0xf7e8b0, 0.2) });
    b.disc(0.1080, 0.0080, 12, true);
    b.with(rubber.tint(1.4));
    b.cube(v3(0.0172, 0.022, 0.0), v3(0.0036, 0.0130, 0.0060), 0.002);
    b.with(plain(0xfbf4e4, 0.4));
    b.cube(v3(0.0208, 0.026, 0.0), v3(0.0014, 0.0050, 0.0036), 0.001);
    b.with(chrome());
    b.tube(&hoop(v3(0.0, -0.106, 0.0), 0.0085, 14), &[0.0014; 15], 5, 1.0, Vec3::Z, false);
}

/// A sticky note held up between two fingers, for whoever stands opposite.
pub(crate) fn note(b: &mut Builder) {
    b.at(v3(0.0060, 0.1020, 0.0), Quat::from_rotation_y(PI * 0.5) * Quat::from_rotation_z(0.06));
    sticky(b, 0xffe36a, 3, 0.0370, 4.0);
    b.pop();
}

/// Older than the carpet. The bristles stand on the floor when the hand is at the height of the chest.
pub(crate) fn broom(b: &mut Builder) {
    b.with(cloth(0xb98654));
    b.cylinder(v3(0.0, -0.800, 0.0), v3(0.0, 0.420, 0.0), 0.0135, 0.0125, 10, true);
    b.with(plain(0xd8452e, 0.4));
    b.lathe(&[(0.0128, 0.330), (0.0140, 0.334), (0.0142, 0.420), (0.0100, 0.436), (0.0, 0.438)], 10, false);
    b.with(cloth(0x8a5e38));
    b.tube(&[v3(0.0, -0.800, -0.110), v3(0.0, -0.792, 0.0), v3(0.0, -0.800, 0.110)], &[0.0200, 0.0260, 0.0200], 10, 0.9, Vec3::X, true);
    // Straw, in tufts, all leaning the way it has been pushed for forty years.
    for row in 0..2 {
        for i in 0..15 {
            let u = (i as f32 + 0.5 * row as f32) / 14.5 * 2.0 - 1.0;
            let j = hash01(i, row, 3) - 0.5;
            b.with(cloth([0xe8c070, 0xd8a850, 0xc99a48][(i as usize + row as usize) % 3]));
            b.tuft(v3(0.010 - 0.020 * row as f32, -0.806, u * 0.104), v3(0.16 + 0.10 * j, -1.0, u * 0.26 + 0.05 * j), v3(1.0 - 2.0 * row as f32, 0.0, 0.0), 0.176 + 0.010 * j, 0.0120, 0.04);
        }
    }
    b.with(plain(0xd8452e, 0.6));
    let bound: Vec<Vec3> = (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; v3(a.sin() * 0.0200, -0.846, a.cos() * 0.1190) }).collect();
    b.tube(&bound, &[0.0030; 25], 5, 1.0, Vec3::Y, false);
}

/// Held the way one is told off for as a child, and by somebody who stopped caring.
pub(crate) fn chopsticks(b: &mut Builder) {
    for (z, lean, roll) in [(-0.0045f32, 0.030f32, 0.0f32), (0.0060, -0.045, 0.5)] {
        b.at(v3(0.004, 0.0, z), Quat::from_rotation_x(lean) * Quat::from_rotation_y(roll));
        b.with(plain(0x7c2f26, 0.3));
        b.lathe(&[(0.0, -0.078), (0.0036, -0.077), (0.0038, -0.070), (0.0032, 0.040), (0.0018, 0.150), (0.0, 0.151)], 7, false);
        b.with(plain(0xf2c65a, 0.3));
        for y in [-0.060f32, -0.053] {
            b.lathe(&[(0.0037, y - 0.0016), (0.0041, y), (0.0037, y + 0.0016)], 7, false);
        }
        b.pop();
    }
}

/// The stamp of the department. It comes down with whoever holds it: face at the end of the fist.
pub(crate) fn stamp(b: &mut Builder) {
    b.with(plain(0x7a4a2c, 0.32));
    b.lathe(&[(0.0170, -0.062), (0.0130, -0.048), (0.0115, -0.030), (0.0135, 0.004), (0.0190, 0.030), (0.0235, 0.048), (0.0225, 0.064), (0.0140, 0.074), (0.0, 0.077)], 22, false);
    b.with(brass());
    b.lathe(&[(0.0165, -0.070), (0.0200, -0.068), (0.0205, -0.060), (0.0165, -0.057)], 22, false);
    b.lathe(&[(0.0140, -0.0480), (0.0152, -0.0455), (0.0140, -0.0430)], 18, false);
    b.with(plain(INK, 0.35));
    b.cube(v3(0.0, -0.0790, 0.0), v3(0.0290, 0.0095, 0.0560), 0.004);
    b.with(brass());
    for z in [-0.0520f32, 0.0520] {
        b.cube(v3(0.0, -0.0790, z), v3(0.0296, 0.0100, 0.0022), 0.001);
    }
    // Which stamp it is, for whoever has it in front of them.
    b.with(plain(PAPER, 0.7));
    b.cube(v3(0.0292, -0.0790, 0.0), v3(0.0006, 0.0070, 0.0400), 0.0);
    b.at(v3(0.0300, -0.0790, 0.0), Quat::from_rotation_y(PI * 0.5));
    b.with(plain(STAMP, 0.6));
    write(b, "BREACH", 0.0088, 0.21);
    b.pop();
    b.with(plain(0xc23a28, 0.6));
    b.cube(v3(0.0, -0.0915, 0.0), v3(0.0270, 0.0036, 0.0540), 0.001);
    // Under it the word in rubber, back to front, wet with ink.
    let mut face = Builder::new();
    face.with(Mat { emissive: 0.12, ..plain(STAMP, 0.3) });
    write(&mut face, "BREACH", 0.0165, 0.23);
    for h in [0.0215f32, -0.0215] {
        face.quad(v3(-0.0490, h - 0.0014, 0.0), v3(0.0490, h - 0.0014, 0.0), v3(0.0490, h + 0.0014, 0.0), v3(-0.0490, h + 0.0014, 0.0));
    }
    // Seen from below, with left and right exchanged: that turns every triangle over.
    let m = Mat4::from_cols(Vec3::Z.extend(0.0), Vec3::X.extend(0.0), Vec3::NEG_Y.extend(0.0), v3(0.0, -0.0957, 0.0).extend(1.0));
    let from = b.mesh.idx.len();
    b.mesh.append(&face.finish(), b.xf * m);
    b.mesh.idx[from..].chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
}

/// A hand lantern, lit. It hangs from the grip.
pub(crate) fn lantern(b: &mut Builder) {
    let (iron, gilt) = (steel(0x3a3c4c, 0.42), brass());
    b.with(cloth(0x5a3a26));
    b.cylinder(v3(0.0, 0.0, -0.030), v3(0.0, 0.0, 0.030), 0.0085, 0.0085, 10, true);
    b.with(iron);
    for z in [-1.0f32, 1.0] {
        b.tube(&[v3(0.0, 0.0, z * 0.028), v3(0.0, -0.010, z * 0.050), v3(0.0, -0.050, z * 0.058), v3(0.0, -0.092, z * 0.052)], &[0.0030; 4], 6, 1.0, Vec3::X, true);
    }
    b.lathe(&[(0.0, -0.046), (0.0070, -0.048), (0.0085, -0.056), (0.0160, -0.060), (0.0190, -0.070), (0.0420, -0.084), (0.0560, -0.098), (0.0575, -0.105), (0.0, -0.105)], 8, true);
    b.with(gilt);
    b.lathe(&[(0.0165, -0.057), (0.0205, -0.060), (0.0165, -0.064)], 14, false);
    b.lathe(&[(0.0570, -0.099), (0.0600, -0.1035), (0.0570, -0.108)], 8, true);
    b.with(iron);
    b.lathe(&[(0.0, -0.262), (0.0540, -0.262), (0.0580, -0.256), (0.0580, -0.246), (0.0500, -0.240), (0.0, -0.240)], 8, true);
    for i in 0..4 {
        let a = (i as f32 + 0.5) / 4.0 * TAU;
        let p = v3(a.cos(), 0.0, a.sin()) * 0.0500;
        b.cylinder(p - Vec3::Y * 0.103, p - Vec3::Y * 0.243, 0.0030, 0.0030, 6, false);
    }
    for y in [-0.150f32, -0.200] {
        let ring: Vec<Vec3> = (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; v3(a.sin() * 0.0500, y, a.cos() * 0.0500) }).collect();
        b.tube(&ring, &[0.0017; 25], 5, 1.0, Vec3::Y, false);
    }
    b.with(Mat::glow(0xffa030, 0.95));
    b.lathe(&[(0.0360, -0.240), (0.0420, -0.215), (0.0435, -0.180), (0.0390, -0.135), (0.0320, -0.106)], 16, false);
    // The flame one sees through the glass is drawn on it.
    b.with(Mat::glow(0xfff0b4, 3.4));
    b.at(v3(0.0, -0.182, 0.0), Quat::IDENTITY);
    b.blob(2, |d| { let up = d.y.max(0.0); v3(d.x * 0.0446 * (1.0 - 0.94 * up.powf(0.7)), d.y * if d.y > 0.0 { 0.0480 } else { 0.0260 }, d.z * 0.0446 * (1.0 - 0.94 * up.powf(0.7))) });
    b.pop();
}

// ---------------------------------------------------------------- On the head

/// The visor: a slim pale band and one curved sheet of dark glass with a hairline of another sky
/// across it. Modelled round the middle of a head of size one, a finger off its hair.
pub(crate) fn visor(b: &mut Builder) {
    let (shell, dark) = (plain(0xe9e6e0, 0.40), plain(0x0d0f19, 0.10));
    // Round the head at the height of the eyes; `a` from the front.
    let round = |a: f32, off: f32| {
        let (s, c) = a.sin_cos();
        let (rx, front, back) = (0.0905 + off, 0.1030 + off, 0.1180 + off);
        let n = 2.35;
        let k = ((s.abs() / rx).powf(n) + (c.abs() / if c > 0.0 { front } else { back }).powf(n)).powf(-1.0 / n);
        v3(s * k, 0.0, 0.0080 - c * k)
    };
    const WIDE: f32 = 1.24;
    let half = |u: f32| lerp(0.0295, 0.0125, u.abs().powf(2.6));
    let mid = |u: f32| lerp(-0.0060, 0.0005, u.abs().powf(1.6));
    let glass = |u: f32, v: f32, off: f32| round(u * WIDE, off + 0.0048 * (1.0 - v * v)) + Vec3::Y * (mid(u) + v * half(u));
    b.with(dark);
    let net: Vec<Vec<Vec3>> = (0..=10).map(|j| (0..=40).map(|i| glass(i as f32 / 20.0 - 1.0, j as f32 / 5.0 - 1.0, 0.0050)).collect()).collect();
    grid(b, &net, &|p| p * v3(1.0, 0.0, 1.0));
    b.with(plain(0x1a1c26, 0.8));
    let inside: Vec<Vec<Vec3>> = (0..=4).map(|j| (0..=28).map(|i| glass(i as f32 / 14.0 - 1.0, j as f32 / 2.0 - 1.0, -0.0035)).collect()).collect();
    grid(b, &inside, &|p| -p * v3(1.0, 0.0, 1.0));
    // The frame round it, and the band behind.
    b.with(shell);
    let mut rim: Vec<Vec3> = (0..=30).map(|i| glass(i as f32 / 15.0 - 1.0, 1.0, 0.0022)).collect();
    rim.extend((0..=6).map(|i| glass(1.0, 1.0 - i as f32 / 3.0, 0.0022)).skip(1));
    rim.extend((0..=30).rev().map(|i| glass(i as f32 / 15.0 - 1.0, -1.0, 0.0022)).skip(1));
    rim.extend((0..=6).map(|i| glass(-1.0, i as f32 / 3.0 - 1.0, 0.0022)).skip(1));
    let n = rim.len();
    b.tube(&rim, &vec![0.0036; n], 7, 1.0, Vec3::Y, false);
    let strap = |t: f32, v: f32, off: f32| { let a = lerp(WIDE - 0.05, TAU - WIDE + 0.05, t); let back = (t * PI).sin(); round(a, off) + Vec3::Y * (0.0005 + 0.0060 * back + v * lerp(0.0120, 0.0095, back)) };
    for (off, m, out) in [(0.0052f32, shell, 1.0f32), (0.0012, shell.tint(0.45), -1.0)] {
        b.with(m);
        let net: Vec<Vec<Vec3>> = (0..=4).map(|j| (0..=44).map(|i| { let v = j as f32 / 2.0 - 1.0; strap(i as f32 / 44.0, v, off - 0.0016 * v * v * out) }).collect()).collect();
        grid(b, &net, &|p| p * v3(1.0, 0.0, 1.0) * out);
    }
    for v in [-1.0f32, 1.0] {
        b.with(shell.tint(0.9));
        let edge: Vec<Vec3> = (0..=44).map(|i| strap(i as f32 / 44.0, v, 0.0024)).collect();
        b.tube(&edge, &[0.0022; 45], 6, 1.0, Vec3::Y, false);
    }
    // Over the ears a small grille, and on the right the one button it has.
    for x in [-1.0f32, 1.0] {
        let p = round(x * 1.56, 0.0060) + Vec3::Y * 0.0004;
        b.at(p, Quat::from_rotation_z(-x * PI * 0.5));
        b.with(shell.tint(0.86));
        b.lathe(&[(0.0, 0.0022), (0.0100, 0.0022), (0.0112, 0.0010), (0.0114, -0.0020)], 20, false);
        b.with(if x > 0.0 { Mat::glow(0x7fe6ff, 0.9) } else { plain(INK, 0.5) });
        b.disc(0.0026, if x > 0.0 { 0.0026 } else { 0.0062 }, 14, true);
        b.pop();
    }
    // The hairline: from the upper left down across both eyes, with splinters, cyan at one end and
    // violet at the other.
    let way = [(-0.830f32, 0.60f32), (-0.660, 0.30), (-0.585, 0.40), (-0.400, 0.02), (-0.300, 0.10), (-0.120, -0.22), (0.010, -0.10), (0.090, -0.30), (0.260, -0.16), (0.420, -0.44), (0.540, -0.36), (0.740, -0.66)];
    let hue = |u: f32| { let c = hex(0x7fe6ff).lerp(hex(0xa88cff), saturate(u * 0.6 + 0.5)); Mat { emissive: 2.3, ..Mat::new(c, layer::NONE, 0.5) } };
    let mut crack = |pts: &[(f32, f32)], r: f32| {
        for (i, w) in pts.windows(2).enumerate() {
            let k = 5;
            let line: Vec<Vec3> = (0..=k).map(|j| { let t = j as f32 / k as f32; glass(lerp(w[0].0, w[1].0, t), lerp(w[0].1, w[1].1, t), 0.0054) }).collect();
            let thick: Vec<f32> = (0..=k).map(|j| { let t = (i as f32 + j as f32 / k as f32) / (pts.len() - 1) as f32; r * (0.35 + 0.65 * (t * PI).sin().max(0.0).sqrt()) }).collect();
            b.with(hue((w[0].0 + w[1].0) * 0.5));
            b.tube(&line, &thick, 4, 0.5, line[0] * v3(1.0, 0.0, 1.0), true);
        }
    };
    crack(&way, 0.00075);
    for s in [[(-0.585f32, 0.40f32), (-0.520, 0.62), (-0.535, 0.80)], [(-0.400, 0.02), (-0.470, -0.22), (-0.450, -0.36)], [(-0.120, -0.22), (-0.150, -0.48), (-0.110, -0.62)], [(0.010, -0.10), (0.080, 0.14), (0.060, 0.32)], [(0.260, -0.16), (0.330, 0.06), (0.310, 0.18)], [(0.420, -0.44), (0.380, -0.62), (0.420, -0.76)]] {
        crack(&s, 0.00050);
    }
}

/// Nell's headphones, over the ears of a head of size one: big ones, and nothing gets past them.
pub(crate) fn headphones(b: &mut Builder) {
    let (teal, milk, dark) = (plain(0x1c7f88, 0.34), plain(0xf4ecdc, 0.6), plain(0x23252f, 0.6));
    let c = v3(0.0, -0.0240, 0.0150);
    let high = |a: f32| c + v3(a.sin() * 0.0960, a.cos() * 0.1400, 0.0);
    // A steel spring from side to side, and the padded part of it on top.
    b.with(chrome());
    let arc: Vec<Vec3> = (0..=30).map(|i| high(lerp(-1.46, 1.46, i as f32 / 30.0))).collect();
    b.tube(&arc, &[0.0030; 31], 6, 2.2, Vec3::Z, true);
    b.with(teal);
    let pad: Vec<Vec3> = (0..=24).map(|i| { let a = lerp(-0.86, 0.86, i as f32 / 24.0); high(a) - v3(a.sin(), a.cos(), 0.0) * 0.0020 }).collect();
    b.tube(&pad, &(0..=24).map(|i| { let t = i as f32 / 12.0 - 1.0; 0.0078 * (1.0 - t.powi(6)).max(0.10).sqrt() }).collect::<Vec<_>>(), 9, 1.7, Vec3::Z, true);
    b.with(milk);
    for t in [-0.72f32, 0.72] {
        let p = high(t) - v3(t.sin(), t.cos(), 0.0) * 0.0020;
        b.at(p, Quat::from_rotation_z(-t) * Quat::from_rotation_z(PI * 0.5));
        b.push(Mat4::from_scale(v3(1.0, 1.0, 1.7)));
        b.lathe(&[(0.0078, -0.0020), (0.0086, 0.0), (0.0078, 0.0020)], 14, false);
        b.pop();
        b.pop();
    }
    for x in [-1.0f32, 1.0] {
        // The fork, the cup, the cushion: nothing on it is flat.
        b.with(chrome());
        let fork: Vec<Vec3> = (0..=16).map(|i| { let a = lerp(-1.9, 1.9, i as f32 / 16.0); c + v3(x * (0.0955 + 0.0040 * a.cos()), a.cos() * 0.0365, a.sin() * 0.0330) }).collect();
        b.tube(&fork, &[0.0024; 17], 6, 1.0, Vec3::X, true);
        b.at(c + v3(x * 0.0800, 0.0, 0.0), Quat::from_rotation_z(-x * PI * 0.5));
        // From the ear outwards.
        b.push(Mat4::from_scale(v3(1.10, 1.0, 1.0)));
        b.with(milk);
        b.lathe(&[(0.0130, -0.0040), (0.0200, -0.0065), (0.0275, -0.0060), (0.0325, -0.0010), (0.0330, 0.0050), (0.0300, 0.0080)], 26, false);
        b.with(dark);
        b.disc(-0.0030, 0.0190, 20, false);
        b.with(teal);
        b.lathe(&[(0.0310, 0.0070), (0.0325, 0.0090), (0.0322, 0.0150), (0.0290, 0.0205), (0.0225, 0.0235), (0.0215, 0.0225)], 26, false);
        b.with(teal.tint(0.70));
        b.lathe(&[(0.0218, 0.0226), (0.0205, 0.0214), (0.0, 0.0214)], 26, true);
        b.with(brass());
        b.lathe(&[(0.0205, 0.0220), (0.0218, 0.0238), (0.0231, 0.0226)], 26, false);
        // On each a drum, seen from above, so small that one has to ask.
        b.lathe(&[(0.0064, 0.0216), (0.0076, 0.0232), (0.0088, 0.0216)], 16, false);
        b.with(milk);
        b.disc(0.0220, 0.0066, 14, true);
        b.pop();
        b.pop();
    }
}

// ---------------------------------------------------------------- Bigger things

/// Bea's crutch: a handle to hold, a cuff round the forearm, and a foot on the ground when the grip
/// is 0.966 above it. Made for the left hand.
pub(crate) fn crutch(b: &mut Builder) {
    let (tube, grip_) = (steel(0x9aa2b4, 0.32), plain(0xe2603f, 0.5));
    let back = -0.0560;
    b.with(grip_);
    b.tube(&[v3(0.0, back + 0.006, 0.0), v3(0.0, -0.030, 0.0), v3(0.0, 0.010, 0.0), v3(0.0, 0.046, 0.0), v3(0.0, 0.054, 0.0)], &[0.0120, 0.0145, 0.0155, 0.0140, 0.0080], 12, 1.0, Vec3::X, true);
    b.with(tube);
    // Down to the ground, with a row of holes nobody has touched since it was set.
    b.cylinder(v3(-0.030, back, 0.0), v3(0.700, back, 0.0), 0.0115, 0.0115, 12, true);
    b.with(tube.tint(1.25));
    b.cylinder(v3(0.600, back, 0.0), v3(0.930, back, 0.0), 0.0092, 0.0092, 12, true);
    b.with(plain(0x20222c, 0.6));
    for i in 0..6 {
        b.at(v3(0.460 + 0.028 * i as f32, back + 0.0112, 0.0), Quat::IDENTITY);
        b.disc(0.0006, 0.0028, 8, true);
        b.pop();
    }
    b.at(v3(0.930, back, 0.0), Quat::from_rotation_z(-PI * 0.5));
    b.lathe(&[(0.0100, -0.030), (0.0130, -0.026), (0.0140, 0.010), (0.0190, 0.026), (0.0200, 0.036), (0.0, 0.036)], 14, false);
    b.pop();
    // Up behind the forearm, and round it.
    b.with(tube);
    b.tube(&[v3(-0.020, back, 0.0), v3(-0.060, back - 0.010, -0.004), v3(-0.150, back - 0.034, -0.014), v3(-0.262, back - 0.064, -0.026)], &[0.0115; 4], 10, 1.0, Vec3::Z, true);
    let c = v3(-0.262, -0.0720, -0.0260);
    let axis = v3(0.955, 0.296, 0.0).normalize();
    let up = v3(-axis.y, axis.x, 0.0);
    let cuff = |a: f32, u: f32, k: f32| c + axis * u + (up * -a.cos() + Vec3::Z * a.sin()) * 0.0520 * k;
    for (k, m, out) in [(1.05f32, grip_, 1.0f32), (0.98, grip_.tint(0.5), -1.0)] {
        b.with(m);
        let net: Vec<Vec<Vec3>> = (0..=4).map(|j| (0..=20).map(|i| cuff(lerp(-2.25, 2.25, i as f32 / 20.0), lerp(-0.024, 0.024, j as f32 / 4.0), k)).collect()).collect();
        grid(b, &net, &|p| { let q = p - c; (q - axis * q.dot(axis)) * out });
    }
    b.with(grip_.tint(0.8));
    let mut edge: Vec<Vec3> = (0..=20).map(|i| cuff(lerp(-2.25, 2.25, i as f32 / 20.0), 0.024, 1.015)).collect();
    edge.extend((0..=20).rev().map(|i| cuff(lerp(-2.25, 2.25, i as f32 / 20.0), -0.024, 1.015)));
    edge.push(edge[0]);
    let n = edge.len();
    b.tube(&edge, &vec![0.0030; n], 6, 1.0, axis, false);
}

/// Dom's grey coat on a hook, which is where the origin is; one looks at it from +Z. From one of the
/// pockets hangs a black glove. There is only the one.
pub(crate) fn coat(b: &mut Builder) {
    let (grey, lining) = (cloth(0x7e8390), cloth(0x3a3e4c));
    // Round the coat: `a` from the front, `v` down from the shoulders.
    let at = |a: f32, v: f32, off: f32| {
        let (s, c) = a.sin_cos();
        let w = lerp(0.060, 0.205, smoothstep(0.0, 0.11, v)) + 0.045 * v;
        let d = lerp(0.034, 0.058, smoothstep(0.0, 0.2, v)) + 0.030 * v;
        let fold = 1.0 + 0.10 * smoothstep(0.12, 0.8, v) * ((a * 6.0 + 0.4).sin() + 0.4 * (a * 11.0 + v * 2.0).sin());
        v3(s.abs().powf(0.86) * s.signum() * (w + off), -0.052 - 1.020 * v - 0.062 * smoothstep(0.35, 1.0, s.abs()) * smoothstep(0.25, 0.0, v), c * (d * fold + off))
    };
    for (off, m, out) in [(0.0f32, grey, 1.0f32), (-0.0035, lining, -1.0)] {
        b.with(m);
        let net: Vec<Vec<Vec3>> = (0..=22).map(|j| (0..=56).map(|i| at(i as f32 / 56.0 * TAU, j as f32 / 22.0, off)).collect()).collect();
        grid(b, &net, &|p| p * v3(1.0, 0.0, 3.0) * out + Vec3::Y * 0.001);
    }
    let ink = grey.tint(0.40);
    b.with(ink);
    // Where it closes, and the folds it falls in.
    for (a0, a1, v0, v1, r) in [(0.10f32, 0.12f32, 0.02f32, 0.995f32, 0.0018f32), (0.62, 0.50, 0.98, 0.42, 0.0030), (-0.72, -0.60, 0.98, 0.50, 0.0030), (1.15, 1.02, 0.98, 0.38, 0.0026), (-0.36, -0.30, 0.98, 0.66, 0.0022), (-1.20, -1.10, 0.10, 0.52, 0.0026)] {
        let line: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; at(lerp(a0, a1, t), lerp(v0, v1, t), 0.0012) }).collect();
        b.tube(&line, &(0..=16).map(|i| r * (1.0 - (i as f32 / 16.0).powf(2.2) * if a0 == 0.10 { 0.0 } else { 0.95 })).collect::<Vec<_>>(), 5, 0.6, Vec3::Z, true);
    }
    // Collar and lapels.
    for x in [-1.0f32, 1.0] {
        b.with(grey.tint(1.12));
        let net: Vec<Vec<Vec3>> = (0..=8).map(|j| (0..=4).map(|i| { let (t, u) = (j as f32 / 8.0, i as f32 / 4.0); let w = 0.62 * smoothstep(-0.05, 0.25, t) * (1.0 - t).powf(0.7) + 0.05; at(x * (0.09 + 0.30 * (1.0 - t) + u * w), 0.015 + 0.300 * t, 0.0040 + 0.0050 * (1.0 - u)) }).collect()).collect();
        grid(b, &net, &|_| Vec3::Z);
    }
    b.with(grey.tint(0.90));
    let collar: Vec<Vec3> = (0..=20).map(|i| { let a = lerp(0.55, TAU - 0.55, i as f32 / 20.0); at(a, 0.012, 0.004) + Vec3::Y * 0.016 }).collect();
    b.tube(&collar, &[0.0180; 21], 8, 0.42, v3(0.0, 0.0, 1.0), true);
    b.with(lining);
    b.tube(&[v3(-0.012, -0.040, -0.030), v3(-0.006, -0.006, -0.010), v3(0.006, -0.006, -0.010), v3(0.012, -0.040, -0.030)], &[0.0026; 4], 6, 1.0, Vec3::Z, true);
    for i in 0..3 {
        b.with(plain(0x2a2c36, 0.35));
        b.at(at(0.24, 0.340 + 0.130 * i as f32, 0.002), Quat::from_rotation_x(PI * 0.5));
        b.lathe(&[(0.0, 0.0058), (0.0090, 0.0058), (0.0125, 0.0046), (0.0140, 0.0)], 16, false);
        b.pop();
    }
    // Empty sleeves, hanging in front of it a little.
    for x in [-1.0f32, 1.0] {
        let line = [v3(x * 0.176, -0.122, 0.004), v3(x * 0.226, -0.200, 0.014), v3(x * 0.243, -0.330, 0.024), v3(x * 0.240, -0.470, 0.030), v3(x * 0.234, -0.640, 0.036), v3(x * 0.230, -0.710, 0.038)];
        let pts: Vec<Vec3> = (0..=20).map(|i| curve(&line, i as f32 / 20.0)).collect();
        b.with(grey.tint(0.96));
        b.tube(&pts, &(0..=20).map(|i| { let t = i as f32 / 20.0; lerp(0.050, 0.042, t) + 0.0026 * (t * 23.0).sin() * smoothstep(0.2, 0.6, t) }).collect::<Vec<_>>(), 14, 0.72, Vec3::Z, false);
        b.with(lining.tint(0.5));
        b.at(pts[20] + v3(0.0, 0.004, 0.0), Quat::IDENTITY);
        b.push(Mat4::from_scale(v3(1.0, 1.0, 0.72)));
        b.disc(0.0, 0.0405, 14, false);
        b.pop();
        b.pop();
    }
    // Pockets with flaps, and what looks out of the right one.
    for x in [-1.0f32, 1.0] {
        let c = at(x * 0.74, 0.560, 0.004);
        b.at(c, Quat::from_rotation_y(x * 0.42) * Quat::from_rotation_z(-x * 0.05));
        b.with(grey.tint(0.84));
        b.cube(v3(0.0, 0.0, 0.0030), v3(0.0560, 0.0170, 0.0040), 0.002);
        if x > 0.0 {
            // Four fingers and a thumb, limp, very fine leather.
            let hide = plain(0x16161e, 0.34);
            for (i, (fx, len, bend)) in [(-0.026f32, 0.058f32, -0.10f32), (-0.009, 0.070, -0.03), (0.008, 0.066, 0.05), (0.024, 0.052, 0.14)].into_iter().enumerate() {
                b.with(hide.tint(1.0 + 0.10 * (i % 2) as f32));
                b.tube(&[v3(fx * 0.8, 0.010, 0.004), v3(fx * 0.95, 0.012, 0.015), v3(fx, -0.010, 0.020), v3(fx + bend * 0.03, -0.012 - len * 0.55, 0.017), v3(fx + bend * 0.07, -0.012 - len, 0.013)], &[0.0085, 0.0100, 0.0098, 0.0088, 0.0052], 8, 0.70, Vec3::Z, true);
            }
            b.with(hide);
            b.tube(&[v3(0.034, 0.008, 0.010), v3(0.046, 0.000, 0.018), v3(0.054, -0.022, 0.018), v3(0.052, -0.040, 0.014)], &[0.0090, 0.0098, 0.0088, 0.0050], 8, 0.72, Vec3::Z, true);
        }
        b.pop();
    }
}

/// A stepladder, folded: the grip is on its near rail when it stands on the floor, 1.300 up.
pub(crate) fn ladder(b: &mut Builder) {
    let (alu, foot) = (steel(0xb8bfca, 0.38), plain(0xf0a63a, 0.5));
    for (x, high) in [(0.0f32, 0.620f32), (-0.058, 0.560)] {
        for z in [0.0f32, 0.420] {
            // A little narrower at the top, as they are.
            let lean = if z > 0.0 { -0.030 } else { 0.030 };
            b.with(alu);
            b.beam(v3(x, -1.262, z), v3(x, high, z + lean), 0.0220, 0.0400, Vec3::X, 0.003);
            b.with(foot);
            b.beam(v3(x, -1.300, z), v3(x, -1.240, z + lean * 0.03), 0.0290, 0.0480, Vec3::X, 0.004);
        }
        b.with(alu.tint(if x == 0.0 { 1.10 } else { 0.86 }));
        for i in 0..if x == 0.0 { 6 } else { 3 } {
            let y = if x == 0.0 { -1.020 + 0.285 * i as f32 } else { -0.900 + 0.600 * i as f32 };
            let t = (y + 1.262) / 1.88;
            if x == 0.0 {
                b.cube(v3(x + 0.010, y, 0.210), v3(0.0400, 0.0085, 0.2020 - 0.030 * t), 0.002);
                b.with(plain(0x5b6072, 0.7));
                b.cube(v3(x + 0.010, y + 0.0090, 0.210), v3(0.0330, 0.0010, 0.1880 - 0.030 * t), 0.0);
                b.with(alu.tint(1.10));
            } else {
                b.cylinder(v3(x, y, 0.010 + 0.030 * t), v3(x, y, 0.410 - 0.030 * t), 0.0090, 0.0090, 8, false);
            }
        }
    }
    b.with(foot);
    b.cube(v3(-0.026, 0.632, 0.210), v3(0.0640, 0.0140, 0.2000), 0.006);
}
