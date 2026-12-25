//! What lies about in an office: letters, paper, mugs, plants, folders, chairs.
//!
//! Whatever has a front has it at +Z and stands on the origin; a chair is made for somebody who
//! looks along -Z, like everybody else.

use crate::math::*;
use crate::mesh::*;
use glam::{Mat4, Quat, Vec2, Vec3};

pub(super) fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
/// Paint, plastic, card: anything without a grain.
pub(super) fn paint(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.8)
}
/// The same with a shine on it.
pub(super) fn gloss(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.30)
}
pub(super) fn cloth(c: u32) -> Mat {
    Mat::hex(c, layer::CLOTH, 0.95).tint(1.18)
}
/// Furniture wood. By day it is paler than one remembers it.
pub(super) fn wood(c: u32) -> Mat {
    let k = hex(c);
    let grey = k.dot(Vec3::new(0.30, 0.60, 0.10));
    Mat::new(k.lerp(Vec3::new(1.10, 1.0, 0.80) * grey, 0.50) * Vec3::new(1.10, 1.16, 1.08), layer::NONE, 0.62)
}
/// Long strokes of grain on a board that lies `y` high: from, to along x and along z.
pub(super) fn grain(b: &mut Builder, x: (f32, f32), z: (f32, f32), y: f32, c: u32) {
    let (w, d) = (x.1 - x.0, z.1 - z.0);
    let mut r = Rng::new((w * 977.0 + d * 313.0 + x.0 * 71.0 + z.0 * 37.0).abs() as u64);
    let n = (w * d * 13.0).ceil().clamp(5.0, 60.0) as usize;
    for i in 0..n {
        b.with(wood(c).tint(if i % 3 == 0 { 1.08 } else { 0.87 }));
        let (long, wide) = (r.range(0.10, 0.34) * w.max(d).min(2.2), r.range(0.0022, 0.0055));
        let y = y + 0.0007 + 0.00002 * i as f32;
        let along = if w >= d { Vec3::X } else { Vec3::Z };
        let across = if w >= d { Vec3::NEG_Z } else { Vec3::X };
        let (l, s) = if w >= d { (w, d) } else { (d, w) };
        let c = v((x.0 + x.1) * 0.5, y, (z.0 + z.1) * 0.5) + along * r.s() * (l * 0.5 - long * 0.5 - 0.02).max(0.0) + across * r.s() * (s * 0.5 - 0.02);
        b.quad(c - along * long * 0.5, c - across * wide, c + along * long * 0.5, c + across * wide);
    }
}
/// Brushed steel, painted: no blotches, only a shine.
pub(super) fn steel(c: u32) -> Mat {
    Mat { metal: 0.30, ..Mat::hex(c, layer::NONE, 0.42) }
}
pub(super) const PAPER: u32 = 0xf4ede0;
pub(super) const INK: u32 = 0x2a3340;
pub(super) const RED: u32 = 0xff4b2e;
pub(super) const AMBER: u32 = 0xffb648;
pub(super) const MANILA: u32 = 0xe2c78c;
pub(super) const TEAL: u32 = 0x5f918f;
pub(super) const BIRCH: u32 = 0xdcbb8b;
/// By day nothing is black. This is as dark as a thing in the office gets.
pub(super) const DARK: u32 = 0x46545c;

// ---------------------------------------------------------------- Letters

/// A letter as one would dictate it to somebody with squared paper: every point is two digits,
/// 0 to 4 across and 0 to 8 up, and a dash lifts the pen.
fn strokes(c: char) -> &'static str {
    match c.to_ascii_uppercase() {
        'A' => "00 28 40-13 33",
        'B' => "00 08 38 47 45 34 04-34 43 41 30 00",
        'C' => "47 38 18 07 01 10 30 41",
        'D' => "00 08 28 46 42 20 00",
        'E' => "48 08 00 40-04 34",
        'F' => "48 08 00-04 34",
        'G' => "47 38 18 07 01 10 30 41 44 24",
        'H' => "00 08-40 48-04 44",
        'I' => "20 28",
        'J' => "48 41 30 10 01",
        'K' => "00 08-48 03-14 40",
        'L' => "08 00 40",
        'M' => "00 08 23 48 40",
        'N' => "00 08 40 48",
        'O' | '0' => "10 01 07 18 38 47 41 30 10",
        'P' => "00 08 38 47 44 33 03",
        'Q' => "10 01 07 18 38 47 41 30 10-22 40",
        'R' => "00 08 38 47 44 33 03-23 40",
        'S' => "47 38 18 07 05 14 34 43 41 30 10 01",
        'T' => "08 48-28 20",
        'U' => "08 01 10 30 41 48",
        'V' => "08 20 48",
        'W' => "08 10 25 30 48",
        'X' => "00 48-08 40",
        'Y' => "08 24 48-24 20",
        'Z' => "08 48 00 40",
        '1' => "06 28 20",
        '2' => "07 18 38 47 45 00 40",
        '3' => "07 18 38 47 45 34 14-34 43 41 30 10 01",
        '4' => "30 38 02 42",
        '5' => "48 08 05 35 44 41 30 10 01",
        '6' => "47 38 18 07 01 10 30 41 43 34 04",
        '7' => "08 48 10",
        '8' => "14 05 07 18 38 47 45 34 14 03 01 10 30 41 43 34",
        '9' => "01 10 30 41 47 38 18 07 05 14 44",
        '&' => "40 06 07 18 28 37 36 03 01 10 20 43",
        ':' => "21 22-25 26",
        '.' => "20 21",
        ',' => "21 10",
        '-' => "14 34",
        '+' => "04 44-22 26",
        '!' => "28 23-20 21",
        '?' => "07 18 38 47 45 24 23-20 21",
        '/' => "00 48",
        '\'' => "28 26",
        '>' => "04 44-26 44 22",
        '=' => "03 43-05 45",
        _ => "",
    }
}
/// How wide it is, in heights, without the air beside it.
fn broad(c: char) -> f32 {
    match c.to_ascii_uppercase() {
        'M' | 'W' => 0.62,
        'I' | '.' | ':' | ',' | '!' | '\'' => 0.10,
        '1' | 'J' => 0.40,
        ' ' => 0.22,
        _ => 0.50,
    }
}
const AIR: f32 = 0.19;
/// How long a line of writing is, in heights of a letter.
pub(super) fn long(text: &str) -> f32 {
    text.chars().map(|c| broad(c) + AIR).sum::<f32>() - AIR
}

/// A flat line with a nib `w` wide to either side, on the local XY plane, seen from +Z.
pub(super) fn line(b: &mut Builder, pts: &[Vec2], w: f32) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let round = n > 2 && pts[0].distance(pts[n - 1]) < 1e-5;
    let dir = |i: usize| (pts[i + 1] - pts[i]).normalize_or(Vec2::X);
    let side: Vec<Vec2> = (0..n)
        .map(|i| {
            let a = if i > 0 { dir(i - 1) } else if round { dir(n - 2) } else { dir(0) };
            let c = if i + 1 < n { dir(i) } else if round { dir(0) } else { dir(n - 2) };
            let m = (a.perp() + c.perp()).normalize_or(a.perp());
            m * w / m.dot(a.perp()).max(0.55)
        })
        .collect();
    for i in 0..n - 1 {
        let (mut p, mut q) = (pts[i], pts[i + 1]);
        if !round && i == 0 {
            p -= dir(0) * w;
        }
        if !round && i + 2 == n {
            q += dir(n - 2) * w;
        }
        b.quad((p - side[i]).extend(0.0), (q - side[i + 1]).extend(0.0), (q + side[i + 1]).extend(0.0), (p + side[i]).extend(0.0));
    }
}

/// Writes on the local XY plane, `h` high, the middle of the line at the origin. `w` is the width of
/// the nib in heights. With a `deep` the letters are cut out of something that thick.
pub(super) fn write(b: &mut Builder, text: &str, h: f32, w: f32, deep: f32) {
    let mut x = -long(text) * 0.5;
    for c in text.chars() {
        let k = broad(c);
        for s in strokes(c).split('-').filter(|s| !s.is_empty()) {
            let pts: Vec<Vec2> = s
                .split(' ')
                .map(|p| {
                    let p = p.as_bytes();
                    let across = (p[0] - b'0') as f32 / 4.0;
                    // A thin letter stands on its own middle.
                    let across = if k < 0.2 { 0.5 + (across - 0.5) * 2.0 } else { across };
                    Vec2::new(x + across * k, (p[1] - b'0') as f32 / 8.0 - 0.5) * h
                })
                .collect();
            if deep <= 0.0 {
                line(b, &pts, w * h * 0.5);
            } else {
                for q in pts.windows(2) {
                    let d = (q[1] - q[0]).normalize_or(Vec2::X) * w * h * 0.30;
                    b.beam((q[0] - d).extend(deep * 0.5), (q[1] + d).extend(deep * 0.5), w * h, deep, Vec3::Z, 0.0);
                }
                // Something round in every corner, so that none of them gapes.
                for q in &pts[1..pts.len() - 1] {
                    b.cylinder(q.extend(0.0), q.extend(deep * 1.002), w * h * 0.5, w * h * 0.5, 10, true);
                }
            }
        }
        x += k + AIR;
    }
}
/// Writes at a place on the local XY plane.
pub(super) fn write_at(b: &mut Builder, at: Vec3, text: &str, h: f32, w: f32) {
    b.at(at, Quat::IDENTITY);
    write(b, text, h, w, 0.0);
    b.pop();
}
/// A line in somebody's hand, too small to read. It begins at `at` and is `w` long.
pub(super) fn scrawl(b: &mut Builder, at: Vec3, w: f32, high: f32, r: &mut Rng) {
    let n = (w / (high * 0.9)).ceil().max(3.0) as usize;
    let mut pts = vec![];
    for i in 0..=n {
        // Words end now and then.
        if i > 1 && pts.len() > 2 && r.chance(0.20) {
            b.at(at, Quat::IDENTITY);
            line(b, &pts, high * 0.13);
            b.pop();
            pts.clear();
            continue;
        }
        pts.push(Vec2::new(w * i as f32 / n as f32, (if i % 2 == 0 { -0.3 } else { 0.45 } + r.s() * 0.25) * high));
    }
    b.at(at, Quat::IDENTITY);
    line(b, &pts, high * 0.13);
    b.pop();
}
/// Lines of print: grey bars, the last one short.
pub(super) fn print(b: &mut Builder, at: Vec3, w: f32, h: f32, lines: usize, c: u32) {
    b.with(paint(c));
    let step = h / lines as f32;
    for i in 0..lines {
        let k = if i + 1 == lines { 0.55 } else { 1.0 - 0.07 * ((i * 7) % 3) as f32 };
        let y = at.y + h * 0.5 - step * (i as f32 + 0.5);
        card(b, v(at.x - w * 0.5 + w * k * 0.5, y, at.z), w * k, step * 0.36);
    }
}

// ---------------------------------------------------------------- Upright faces

/// One side of something upright: a point at its foot in the middle, along it, and out of it.
#[derive(Clone, Copy)]
pub(super) struct Face {
    pub o: Vec3,
    pub x: Vec3,
    pub n: Vec3,
}
impl Face {
    pub fn new(o: Vec3, n: Vec3) -> Face {
        Face { o, x: Vec3::Y.cross(n), n }
    }
    pub fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.o + self.x * x + Vec3::Y * y + self.n * z
    }
    pub fn pane(&self, b: &mut Builder, x: (f32, f32), y: (f32, f32), z: f32) {
        b.quad(self.at(x.0, y.0, z), self.at(x.1, y.0, z), self.at(x.1, y.1, z), self.at(x.0, y.1, z));
    }
    /// Puts the pen on it: local X runs along it, Z out of it.
    pub fn pen(&self, b: &mut Builder, x: f32, y: f32, z: f32) {
        b.at(self.at(x, y, z), Quat::from_rotation_y(self.n.x.atan2(self.n.z)));
    }
}

// ---------------------------------------------------------------- Flat things

/// A rectangle that faces +Z.
pub(super) fn card(b: &mut Builder, c: Vec3, w: f32, h: f32) {
    b.quad(c + v(-w * 0.5, -h * 0.5, 0.0), c + v(w * 0.5, -h * 0.5, 0.0), c + v(w * 0.5, h * 0.5, 0.0), c + v(-w * 0.5, h * 0.5, 0.0));
}
/// A rectangle that lies on the floor, `y` high.
pub(super) fn mat(b: &mut Builder, x0: f32, x1: f32, z0: f32, z1: f32, y: f32) {
    b.quad(v(x0, y, z1), v(x1, y, z1), v(x1, y, z0), v(x0, y, z0));
}
/// A round thing that faces +Z.
pub(super) fn spot(b: &mut Builder, c: Vec3, r: f32, segs: u32) {
    b.at(c, Quat::from_rotation_x(PI * 0.5));
    b.disc(0.0, r, segs, true);
    b.pop();
}
/// A box by its borders.
pub(super) fn block(b: &mut Builder, x: (f32, f32), y: (f32, f32), z: (f32, f32), bevel: f32) {
    let (lo, hi) = (v(x.0, y.0, z.0), v(x.1, y.1, z.1));
    b.cube((lo + hi) * 0.5, (hi - lo) * 0.5, bevel);
}
/// Something stuffed: a box with all its corners rounded. `n` says how square it is.
pub(super) fn cushion(b: &mut Builder, c: Vec3, half: Vec3, n: f32, fine: u32) {
    b.blob(fine, |d| {
        let a = d.abs();
        let k = (a.x.powf(n) + a.y.powf(n) + a.z.powf(n)).powf(-1.0 / n);
        c + d * k * half
    });
}
/// Paper on a table, lying at `at`, turned by `yaw`, with something on it.
pub(super) fn sheet(b: &mut Builder, at: Vec3, yaw: f32, w: f32, h: f32, c: u32, lines: usize) {
    b.at(at, Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-PI * 0.5));
    b.with(paint(c));
    card(b, Vec3::ZERO, w, h);
    if lines > 0 {
        print(b, v(0.0, -h * 0.04, 0.0008), w * 0.74, h * 0.66, lines, 0x8b929a);
        card(b, v(-w * 0.14, h * 0.38, 0.0008), w * 0.44, h * 0.035);
    }
    b.pop();
}
/// A pile that has grown for years. Returns how high it is.
pub(super) fn pile(b: &mut Builder, at: Vec3, n: usize, neat: f32, r: &mut Rng) -> f32 {
    let mut y = 0.0;
    for _ in 0..n {
        let folder = r.chance(0.55);
        let t = if folder { r.range(0.010, 0.026) } else { r.range(0.004, 0.010) };
        let c = if folder { [MANILA, 0xd9b877, 0xe9d3a0, 0x8fb0ab, 0xc98f77, 0xe2c78c][r.below(6)] } else { [PAPER, 0xe9e4d6, 0xdfe5e6][r.below(3)] };
        b.with(paint(c));
        b.at(at + v(r.s() * 0.012 * neat, y + t * 0.5, r.s() * 0.012 * neat), Quat::from_rotation_y(r.s() * 0.09 * neat));
        let half = if folder { v(0.122, t * 0.5, 0.160) } else { v(0.105, t * 0.5, 0.148) };
        b.cube(Vec3::ZERO, half, 0.0);
        if folder && r.chance(0.6) {
            // The tab with the name of the case.
            b.cube(v(r.range(-0.06, 0.06), 0.0, half.z + 0.006), v(0.03, t * 0.3, 0.008), 0.0);
        }
        b.pop();
        y += t + 0.0008;
    }
    y
}
/// Lever arch files side by side, from `x0` to `x1` on a shelf, backs towards +Z.
pub(super) fn binders(b: &mut Builder, x0: f32, x1: f32, y: f32, z: f32, full: f32, r: &mut Rng) {
    const BACKS: [u32; 9] = [MANILA, 0xd9b877, 0xefe3c8, TEAL, 0x7ea6a1, 0xc4745c, 0x8d97a0, 0xe2c78c, 0x6f8894];
    let mut x = x0;
    let mut c = BACKS[r.below(9)];
    while x < x1 - 0.05 {
        let w = if r.chance(0.25) { 0.050 } else { 0.074 };
        if x + w > x1 {
            break;
        }
        if !r.chance(full) {
            x += w * 1.5;
            continue;
        }
        // Whoever orders these orders twelve at a time.
        if r.chance(0.38) {
            c = BACKS[r.below(9)];
        }
        let (h, d) = (0.30 + 0.012 * r.f(), 0.26);
        let cx = x + w * 0.5;
        b.with(paint(c));
        b.cube(v(cx, y + h * 0.5, z - d * 0.5), v(w * 0.5 - 0.002, h * 0.5, d * 0.5), 0.0);
        b.with(paint(PAPER));
        card(b, v(cx, y + h * 0.64, z + 0.001), w * 0.70, h * 0.36);
        b.with(paint(0x9aa0a6));
        for k in 0..2 {
            card(b, v(cx, y + h * (0.70 - 0.10 * k as f32), z + 0.002), w * 0.46, 0.007);
        }
        b.with(paint(DARK));
        spot(b, v(cx, y + h * 0.20, z + 0.002), w * 0.19, 7);
        x += w + 0.001;
    }
}
/// Books, law books mostly.
pub(super) fn books(b: &mut Builder, x0: f32, x1: f32, y: f32, z: f32, r: &mut Rng) {
    const BACKS: [u32; 7] = [0x8c4a42, 0x4c6a72, 0x9a7b4f, 0x5d7a62, 0x6b5a78, 0xb98a4a, 0x7a8790];
    let mut x = x0;
    while x < x1 - 0.03 {
        let w = r.range(0.022, 0.052);
        let (h, d) = (r.range(0.20, 0.27), r.range(0.15, 0.19));
        if x + w > x1 {
            break;
        }
        b.with(paint(BACKS[r.below(7)]));
        b.cube(v(x + w * 0.5, y + h * 0.5, z - d * 0.5), v(w * 0.5 - 0.001, h * 0.5, d * 0.5), 0.0);
        b.with(paint(0xe6cf94));
        for k in [0.78f32, 0.70, 0.16] {
            card(b, v(x + w * 0.5, y + h * k, z + 0.001), w * 0.78, 0.006);
        }
        x += w;
    }
}
/// A box for what nobody dares to throw away.
pub(super) fn archive_box(b: &mut Builder, at: Vec3, yaw: f32, name: &str) {
    b.at(at, Quat::from_rotation_y(yaw));
    let c = 0xc9a676;
    b.with(paint(c)).cube(v(0.0, 0.125, 0.0), v(0.195, 0.125, 0.15), 0.0);
    b.with(paint(c).tint(1.10)).cube(v(0.0, 0.236, 0.0), v(0.205, 0.032, 0.16), 0.004);
    b.with(paint(0x7d6547)).cube(v(0.0, 0.165, 0.150), v(0.042, 0.013, 0.002), 0.0);
    b.with(paint(PAPER));
    card(b, v(0.0, 0.085, 0.1515), 0.21, 0.085);
    b.with(paint(INK));
    write_at(b, v(0.0, 0.085, 0.153), name, 0.040, 0.17);
    b.pop();
}
/// A yellow note, or a pink one, on the local XY plane. The lower edge stands off a little.
pub(super) fn note(b: &mut Builder, at: Vec3, s: f32, c: u32, r: &mut Rng) {
    b.at(at, Quat::from_rotation_z(r.s() * 0.07));
    b.with(paint(c));
    let h = s * 0.5;
    b.quad(v(-h, -h * 0.4, 0.001), v(h, -h * 0.4, 0.001), v(h, h, 0.001), v(-h, h, 0.001));
    b.quad(v(-h, -h, 0.011), v(h, -h, 0.011), v(h, -h * 0.4, 0.001), v(-h, -h * 0.4, 0.001));
    b.quad(v(h, -h, 0.0105), v(-h, -h, 0.0105), v(-h, -h * 0.4, 0.0005), v(h, -h * 0.4, 0.0005));
    b.with(paint(INK));
    for k in 0..3 {
        if k < 2 || r.chance(0.5) {
            scrawl(b, v(-h * 0.72, h * (0.55 - 0.42 * k as f32), 0.0022), s * r.range(0.45, 0.72), s * 0.11, r);
        }
    }
    b.pop();
}
/// The same with something on it that can be read.
pub(super) fn note_with(b: &mut Builder, at: Vec3, s: f32, c: u32, lines: &[&str]) {
    b.at(at, Quat::IDENTITY);
    b.with(paint(c));
    let h = s * 0.5;
    b.quad(v(-h, -h * 0.6, 0.001), v(h, -h * 0.6, 0.001), v(h, h, 0.001), v(-h, h, 0.001));
    b.quad(v(-h, -h, 0.008), v(h, -h, 0.008), v(h, -h * 0.6, 0.001), v(-h, -h * 0.6, 0.001));
    b.with(paint(INK));
    let n = lines.len() as f32;
    let widest = lines.iter().map(|l| long(l)).fold(1.0, f32::max);
    let high = (s * 0.80 / widest).min(s * 0.62 / n);
    for (i, l) in lines.iter().enumerate() {
        write_at(b, v(0.0, ((n - 1.0) * 0.5 - i as f32) * high * 1.45 + s * 0.05, 0.0025), l, high, 0.16);
    }
    b.pop();
}

// ---------------------------------------------------------------- Cups and lamps

/// A mug with whatever is left in it. The handle points along +X before it is turned.
pub(super) fn mug(b: &mut Builder, at: Vec3, yaw: f32, c: u32, full: Option<u32>) {
    b.at(at, Quat::from_rotation_y(yaw));
    b.with(gloss(c));
    b.lathe(&[(0.0, 0.0), (0.036, 0.0), (0.040, 0.006), (0.041, 0.092), (0.0385, 0.095), (0.0355, 0.091), (0.0345, 0.012), (0.0, 0.010)], 12, true);
    let pts: Vec<Vec3> = (0..=6).map(|i| { let a = -1.25 + 2.5 * i as f32 / 6.0; v(0.038 + 0.026 * a.cos(), 0.050 + 0.029 * a.sin(), 0.0) }).collect();
    b.tube(&pts, &[0.0058; 7], 5, 1.0, Vec3::Z, false);
    if let Some(drink) = full {
        b.with(gloss(drink));
        b.disc(0.074, 0.0352, 12, true);
    }
    b.pop();
}
// ---------------------------------------------------------------- Plants

/// A leaf as it is drawn: broad in the middle, folded along its rib, pointed. `up` is its upper side.
pub(super) fn leaf(b: &mut Builder, base: Vec3, dir: Vec3, up: Vec3, len: f32, wide: f32, droop: f32, c: u32) {
    const RINGS: [(f32, f32); 6] = [(0.0, 0.10), (0.16, 0.66), (0.40, 1.0), (0.66, 0.80), (0.86, 0.40), (1.0, 0.0)];
    let d = dir.normalize_or(Vec3::Y);
    let u = (up - d * up.dot(d)).normalize_or(d.any_orthonormal_vector());
    let side = d.cross(u);
    let spine = |t: f32| base + d * len * (t - droop.abs() * t * t * 0.28) - Vec3::Y * len * droop * t * t;
    for (flip, k) in [(1.0f32, 1.0f32), (-1.0, 0.72)] {
        b.with(paint(c).tint(k));
        let start = b.mesh.verts.len() as u32;
        for (t, w) in RINGS {
            let (p, q) = (spine(t), spine((t + 0.04).min(1.04)));
            let along = (q - p).normalize_or(d);
            let n = side.cross(along).normalize_or(u);
            let n = if n.dot(u) < 0.0 { -n } else { n };
            for (s, lift, tilt) in [(-1.0f32, 0.16f32, 0.35f32), (0.0, 0.0, 0.0), (1.0, 0.16, -0.35)] {
                b.vert(p + side * s * w * wide * 0.5 + n * lift * w * wide * 0.5, (n + side * tilt * s.abs()).normalize() * flip, Vec2::new(s, t));
            }
        }
        for i in 0..RINGS.len() as u32 - 1 {
            for j in 0..2u32 {
                let a = start + i * 3 + j;
                if flip > 0.0 { b.quad_idx(a, a + 1, a + 4, a + 3); } else { b.quad_idx(a, a + 3, a + 4, a + 1); }
            }
        }
    }
}
/// A flower pot with earth in it, `h` high.
pub(super) fn pot(b: &mut Builder, r: f32, h: f32, c: u32) {
    b.with(paint(c));
    b.lathe(&[(0.0, 0.0), (r * 0.72, 0.0), (r * 0.94, h * 0.80), (r, h * 0.80), (r, h), (r * 0.88, h), (r * 0.86, h * 0.86)], 14, true);
    b.with(paint(0x6b4f3c));
    b.disc(h * 0.87, r * 0.88, 14, true);
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Green {
    /// Big round leaves up a stem: somebody waters it.
    Rubber,
    /// Upright blades. It cannot be killed, and people have tried.
    Snake,
    /// Thin leaves that hang over the edge, and its young on strings.
    Spider,
    Cactus,
    /// Leaves with holes, as big as a tray.
    Monstera,
    /// It was a fern until the summer party.
    Gone,
    /// Two leaves and a great deal of hope.
    Seedling,
}
/// A plant in its pot, with its foot on the origin. `s` is how high the whole of it stands.
pub(super) fn plant(b: &mut Builder, kind: Green, s: f32, pot_c: u32, seed: u64) {
    let mut r = Rng::new(seed);
    let (pr, ph) = match kind {
        Green::Cactus | Green::Seedling => (s * 0.30, s * 0.42),
        Green::Snake | Green::Spider | Green::Gone => (s * 0.22, s * 0.32),
        _ => (s * 0.14, s * 0.22),
    };
    pot(b, pr, ph, pot_c);
    let top = ph * 0.87;
    match kind {
        Green::Rubber => {
            for k in 0..2 {
                let a = r.f() * TAU;
                let lean = v(a.cos(), 0.0, a.sin()) * s * 0.07 * k as f32;
                let high = s * (1.0 - 0.28 * k as f32);
                let stem = |t: f32| v(0.0, top, 0.0).lerp(lean + v(0.0, high, 0.0), t);
                b.with(paint(0x7a6448));
                b.tube(&[stem(0.0), stem(0.5), stem(1.0)], &[s * 0.012, s * 0.010, s * 0.006], 6, 1.0, Vec3::Z, false);
                let n = 9 - 2 * k;
                for i in 0..n {
                    let t = 0.24 + 0.76 * i as f32 / (n - 1) as f32;
                    let a = i as f32 * 2.4 + a;
                    let out = v(a.cos(), 0.55 + 0.5 * t, a.sin());
                    leaf(b, stem(t), out, Vec3::Y - out.with_y(0.0) * 0.5, s * r.range(0.21, 0.27) * (1.15 - 0.35 * t), s * 0.125, 0.30, [0x4f8f5f, 0x5b9c68, 0x458055][i % 3]);
                }
            }
        }
        Green::Snake => {
            for i in 0..11 {
                let a = i as f32 * 2.4;
                let q = v(a.cos(), 0.0, a.sin()) * pr * 0.55 * (i as f32 / 11.0).sqrt();
                let out = q.normalize_or(Vec3::Z);
                let dir = Vec3::Y + out * r.range(0.06, 0.20);
                b.with(paint([0x5f9a6a, 0x74a86f, 0x4f8a60][i % 3]));
                b.tuft(q + Vec3::Y * top * 0.95, dir, out, (s - ph) * r.range(0.62, 1.05), s * 0.030, 0.03);
            }
        }
        Green::Spider => {
            for i in 0..26 {
                let a = i as f32 * 2.4;
                let out = v(a.cos(), 0.0, a.sin());
                let dir = Vec3::Y * r.range(0.7, 1.5) + out;
                b.with(paint([0x7fb56a, 0x9cc77c, 0x6aa562][i % 3]));
                b.tuft(out * pr * 0.25 + Vec3::Y * top, dir, -Vec3::Y, s * r.range(0.45, 0.72), s * 0.016, 0.55);
            }
        }
        Green::Cactus => {
            b.with(paint(0x6fa273));
            let tall = s - top;
            b.at(v(0.0, top, 0.0), Quat::IDENTITY);
            b.lathe(&rounded(&[(pr * 0.42, 0.0), (pr * 0.62, tall * 0.35), (pr * 0.56, tall * 0.75), (pr * 0.28, tall * 0.96), (0.0, tall)], 10), 9, true);
            b.pop();
            b.with(paint(0xf4ede0));
            for i in 0..18 {
                let a = i as f32 * 2.4;
                let y = top + tall * (0.12 + 0.70 * i as f32 / 18.0);
                let out = v(a.cos(), 0.15, a.sin());
                b.tube(&[v(0.0, y, 0.0) + out * pr * 0.52, v(0.0, y, 0.0) + out * pr * 0.80], &[0.0016 + s * 0.004, 0.0008], 3, 1.0, Vec3::Y, false);
            }
            b.with(paint(0xe8788a));
            b.at(v(pr * 0.10, s * 0.99, 0.0), Quat::IDENTITY);
            cushion(b, Vec3::ZERO, v(pr * 0.20, pr * 0.15, pr * 0.20), 2.0, 1);
            b.pop();
        }
        Green::Monstera => {
            for i in 0..11 {
                let a = i as f32 * 2.4 + r.f() * 0.3;
                let t = i as f32 / 10.0;
                let out = v(a.cos(), 0.0, a.sin());
                let tip = out * s * r.range(0.16, 0.34) * (1.15 - 0.5 * t) + v(0.0, s * (0.42 + 0.52 * t), 0.0);
                b.with(paint(0x6a9a62));
                let mid = out * s * 0.07 + v(0.0, (tip.y + top) * 0.55, 0.0);
                b.tube(&[v(0.0, top, 0.0), mid, tip], &[s * 0.010, s * 0.008, s * 0.006], 5, 1.0, Vec3::Z, false);
                let c = [0x4e9166, 0x5da271, 0x43815c][i % 3];
                // One leaf is five fingers with air between them.
                for (turn, size) in [(0.0f32, 1.0f32), (0.62, 0.86), (-0.62, 0.86), (1.25, 0.62), (-1.25, 0.62)] {
                    let d = Quat::from_rotation_y(turn) * out;
                    leaf(b, tip, d - Vec3::Y * 0.12, Vec3::Y, s * 0.24 * size, s * 0.115, 0.42, c);
                }
            }
        }
        Green::Gone => {
            for i in 0..12 {
                let a = i as f32 * 2.4;
                let out = v(a.cos(), 0.0, a.sin());
                b.with(paint([0xa58a5e, 0x8f7550, 0xb79c6c][i % 3]));
                let h = s * r.range(0.30, 0.55);
                let p = [v(0.0, top, 0.0), out * pr * 0.5 + v(0.0, top + h * 0.9, 0.0), out * pr * 1.25 + v(0.0, top + h * 0.72, 0.0), out * pr * 1.65 + v(0.0, top + h * 0.20, 0.0)];
                b.tube(&p, &[s * 0.007, s * 0.006, s * 0.004, s * 0.002], 4, 1.0, Vec3::Z, false);
                if i % 3 == 0 {
                    leaf(b, p[2], out - Vec3::Y, Vec3::Y + out, s * 0.14, s * 0.035, 0.6, 0xb79c6c);
                }
            }
        }
        Green::Seedling => {
            b.with(paint(0x8fbf72));
            b.tube(&[v(0.0, top, 0.0), v(s * 0.03, s * 0.72, 0.0)], &[s * 0.018, s * 0.014], 5, 1.0, Vec3::Z, false);
            for k in [-1.0f32, 1.0] {
                leaf(b, v(s * 0.03, s * 0.72, 0.0), v(k, 0.9, 0.2), Vec3::Y, s * 0.36, s * 0.17, 0.25, 0x8fc772);
            }
        }
    }
}

// ---------------------------------------------------------------- Chairs

/// A swivel chair for somebody who looks along -Z: they sit 0.46 high, a hand behind the origin.
pub(super) fn swivel(b: &mut Builder, c: u32) {
    b.at(v(0.0, 0.0, 0.07), Quat::IDENTITY);
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU + 0.31;
        let d = v(a.sin(), 0.0, a.cos());
        b.with(steel(0x8b979c));
        b.tube(&[v(0.0, 0.105, 0.0), d * 0.15 + v(0.0, 0.094, 0.0), d * 0.275 + v(0.0, 0.072, 0.0)], &[0.024, 0.019, 0.015], 6, 0.8, Vec3::Y, true);
        b.with(paint(DARK));
        let q = d * 0.280 + v(0.0, 0.029, 0.0);
        let s = v(d.z, 0.0, -d.x) * 0.020;
        b.cylinder(q - s, q + s, 0.029, 0.029, 8, true);
    }
    b.with(paint(DARK)).cylinder(v(0.0, 0.09, 0.0), v(0.0, 0.24, 0.0), 0.034, 0.030, 10, false);
    b.with(steel(0xa9b4b8)).cylinder(v(0.0, 0.24, 0.0), v(0.0, 0.38, 0.0), 0.020, 0.020, 8, false);
    b.with(paint(DARK)).cube(v(0.0, 0.378, 0.0), v(0.13, 0.016, 0.14), 0.008);
    b.cylinder(v(0.10, 0.375, 0.05), v(0.255, 0.365, 0.05), 0.007, 0.007, 5, true);
    b.with(cloth(c));
    cushion(b, v(0.0, 0.424, 0.0), v(0.235, 0.040, 0.225), 4.0, 3);
    // The back stands on a bent bar and leans by a hand's breadth.
    b.with(steel(0x8b979c));
    b.tube(&[v(0.0, 0.375, 0.10), v(0.0, 0.385, 0.25), v(0.0, 0.46, 0.300), v(0.0, 0.70, 0.312)], &[0.016; 4], 6, 0.7, Vec3::X, true);
    b.with(cloth(c));
    b.at(v(0.0, 0.765, 0.285), Quat::from_rotation_x(0.10));
    b.blob(3, |d| {
        let a = d.abs();
        let k = (a.x.powf(4.0) + a.y.powf(4.0) + a.z.powf(4.0)).powf(-0.25);
        let p = d * k * v(0.205, 0.190, 0.032);
        // Hollow like a hand.
        p - Vec3::Z * p.x * p.x * 0.75
    });
    b.pop();
    b.pop();
}
/// A plain chair on four steel legs, for meetings and for whoever waits. Seat 0.46 high.
pub(super) fn plain_chair(b: &mut Builder, c: u32) {
    b.at(v(0.0, 0.0, 0.07), Quat::IDENTITY);
    b.with(steel(0x9aa6aa));
    for s in [-1.0f32, 1.0] {
        b.tube(&[v(s * 0.205, 0.0, -0.215), v(s * 0.200, 0.42, -0.195), v(s * 0.200, 0.425, 0.160), v(s * 0.198, 0.62, 0.232), v(s * 0.196, 0.86, 0.268)], &[0.011; 5], 6, 1.0, Vec3::X, true);
        b.tube(&[v(s * 0.205, 0.0, 0.265), v(s * 0.200, 0.42, 0.170)], &[0.011; 2], 6, 1.0, Vec3::X, true);
    }
    b.with(cloth(c));
    cushion(b, v(0.0, 0.442, -0.015), v(0.215, 0.022, 0.205), 4.0, 2);
    b.at(v(0.0, 0.755, 0.246), Quat::from_rotation_x(0.14));
    b.blob(2, |d| {
        let a = d.abs();
        let k = (a.x.powf(4.0) + a.y.powf(4.0) + a.z.powf(4.0)).powf(-0.25);
        let p = d * k * v(0.205, 0.125, 0.018);
        p - Vec3::Z * p.x * p.x * 0.6
    });
    b.pop();
    b.pop();
}

// ---------------------------------------------------------------- On a desk

/// A screen on its foot, looking along +Z, `w` wide. What it shows is put on by whoever has power.
pub(super) fn monitor(b: &mut Builder, at: Vec3, yaw: f32, w: f32, body: u32) {
    let h = w * 0.62;
    b.at(at, Quat::from_rotation_y(yaw));
    b.with(paint(body));
    b.cube(v(0.0, 0.008, -0.02), v(0.115, 0.008, 0.085), 0.006);
    b.cube(v(0.0, 0.12, -0.050), v(0.030, 0.115, 0.012), 0.005);
    b.cube(v(0.0, 0.10 + h * 0.5 + 0.02, 0.0), v(w * 0.5 + 0.014, h * 0.5 + 0.014, 0.014), 0.006);
    b.cube(v(0.0, 0.10 + h * 0.5 + 0.02, -0.024), v(w * 0.30, h * 0.30, 0.018), 0.010);
    b.with(gloss(0x55666e));
    card(b, v(0.0, 0.10 + h * 0.5 + 0.02, 0.0145), w, h);
    b.pop();
}
/// Where the picture on such a screen goes: puts the pen on the middle of the glass.
pub(super) fn on_screen(b: &mut Builder, at: Vec3, yaw: f32, w: f32) {
    b.at(at + Quat::from_rotation_y(yaw) * v(0.0, 0.12 + w * 0.31, 0.0160), Quat::from_rotation_y(yaw));
}
pub(super) fn keyboard(b: &mut Builder, at: Vec3, yaw: f32, c: u32) {
    b.at(at, Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.05));
    b.with(paint(c)).cube(v(0.0, 0.010, 0.0), v(0.205, 0.009, 0.068), 0.005);
    b.with(paint(c).tint(0.72));
    mat(b, -0.196, 0.110, -0.058, 0.060, 0.0195);
    mat(b, 0.120, 0.196, -0.058, 0.060, 0.0195);
    b.with(paint(c).tint(1.12));
    for row in 0..5 {
        let z = -0.047 + 0.0232 * row as f32;
        let n = 13;
        for i in 0..n {
            // The last row is mostly one long key.
            if row == 4 && (3..9).contains(&i) {
                continue;
            }
            let x = -0.184 + 0.0232 * i as f32;
            mat(b, x - 0.0098, x + 0.0098, z - 0.0098, z + 0.0098, 0.0225);
        }
        for i in 0..3 {
            let x = 0.134 + 0.0232 * i as f32;
            mat(b, x - 0.0098, x + 0.0098, z - 0.0098, z + 0.0098, 0.0225);
        }
    }
    mat(b, -0.124, 0.008, 0.036, 0.0556, 0.0225);
    b.pop();
}
pub(super) fn mouse(b: &mut Builder, at: Vec3, yaw: f32, c: u32) {
    b.at(at, Quat::from_rotation_y(yaw));
    b.with(paint(c));
    cushion(b, v(0.0, 0.014, 0.0), v(0.030, 0.017, 0.052), 2.6, 2);
    b.with(paint(c).tint(0.7)).cube(v(0.0, 0.029, -0.026), v(0.003, 0.004, 0.010), 0.0);
    b.pop();
}
/// A telephone with a cord that has known better days.
pub(super) fn phone(b: &mut Builder, at: Vec3, yaw: f32, c: u32) {
    b.at(at, Quat::from_rotation_y(yaw));
    b.with(paint(c));
    b.at(Vec3::ZERO, Quat::from_rotation_y(-PI * 0.5));
    b.prism(&[Vec2::new(-0.10, 0.0), Vec2::new(0.105, 0.0), Vec2::new(0.105, 0.020), Vec2::new(-0.10, 0.062)], -0.10, 0.10);
    b.pop();
    // Keys, on the slope.
    b.at(v(0.028, 0.0415, 0.004), Quat::from_rotation_x(0.202));
    b.with(paint(0xf0e9da));
    for i in 0..3 {
        for k in 0..4 {
            b.cube(v(-0.022 + 0.026 * i as f32, 0.003, -0.030 + 0.024 * k as f32), v(0.0095, 0.004, 0.0080), 0.0);
        }
    }
    b.with(paint(0x9fb7ae)).cube(v(0.004, 0.002, -0.068), v(0.044, 0.003, 0.013), 0.0);
    b.pop();
    b.with(paint(c).tint(0.86));
    b.at(v(-0.062, 0.062, 0.0), Quat::from_rotation_x(0.20));
    b.tube(&[v(0.0, 0.004, -0.098), v(0.0, 0.020, -0.066), v(0.0, 0.022, 0.066), v(0.0, 0.004, 0.098)], &[0.026, 0.017, 0.017, 0.026], 8, 0.8, Vec3::Y, true);
    b.pop();
    let cord: Vec<Vec3> = (0..=40).map(|i| { let t = i as f32 / 40.0; let a = t * TAU * 10.0; v(-0.062 - 0.05 * (t * PI).sin() + 0.008 * a.cos(), 0.010 + 0.008 * a.sin(), 0.10 + 0.11 * (t * PI).sin() * 0.7 - 0.02 * t) }).collect();
    b.tube(&cord, &[0.0032; 41], 4, 1.0, Vec3::Y, false);
    b.pop();
}
/// Three trays of wire: in, out, and perhaps.
pub(super) fn trays(b: &mut Builder, at: Vec3, yaw: f32, c: u32, r: &mut Rng) {
    b.at(at, Quat::from_rotation_y(yaw));
    for k in 0..3 {
        let y = 0.012 + 0.082 * k as f32;
        b.with(paint(c)).cube(v(0.0, y, 0.0), v(0.128, 0.004, 0.165), 0.0);
        for s in [-1.0f32, 1.0] {
            b.cube(v(s * 0.128, y + 0.020, 0.0), v(0.003, 0.022, 0.165), 0.0);
        }
        b.cube(v(0.0, y + 0.020, -0.165), v(0.128, 0.022, 0.003), 0.0);
        let n = [7, 4, 2][k];
        pile(b, v(0.0, y + 0.005, 0.0), n, 0.8, r);
    }
    b.with(paint(c));
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        b.cube(v(x * 0.128, 0.105, z * 0.160), v(0.004, 0.105, 0.004), 0.0);
    }
    b.pop();
}
/// Pens in something that was not made for pens.
pub(super) fn pens(b: &mut Builder, at: Vec3, c: u32, n: usize, r: &mut Rng) {
    b.at(at, Quat::IDENTITY);
    b.with(paint(c));
    b.lathe(&[(0.0, 0.0), (0.034, 0.0), (0.036, 0.095), (0.032, 0.095), (0.030, 0.010), (0.0, 0.010)], 10, true);
    for i in 0..n {
        let a = i as f32 * 2.4;
        let d = v(a.cos(), 0.0, a.sin());
        let c = [0xe0a63c, 0x4f7f9a, 0xc4544a, 0x5f918f, INK, 0xe8d9b8][r.below(6)];
        b.with(paint(c));
        let (p, q) = (d * -0.012 + v(0.0, 0.012, 0.0), d * 0.030 + v(0.0, r.range(0.135, 0.165), 0.0));
        b.cylinder(p, q, 0.0042, 0.0042, 5, true);
    }
    b.pop();
}
/// A lamp on two arms with a shade like a bell. The bulb is not part of it.
pub(super) fn arm_lamp(b: &mut Builder, at: Vec3, yaw: f32, c: u32) -> Vec3 {
    let turn = Quat::from_rotation_y(yaw);
    b.at(at, turn);
    b.with(gloss(c));
    b.lathe(&[(0.0, 0.0), (0.085, 0.0), (0.083, 0.014), (0.030, 0.026), (0.0, 0.028)], 16, true);
    let (e, h) = (v(0.0, 0.26, -0.10), v(0.0, 0.42, 0.075));
    b.with(steel(0xb9b9ae));
    b.cylinder(v(0.0, 0.02, 0.0), e, 0.0065, 0.0065, 6, true);
    b.cylinder(e, h, 0.0065, 0.0065, 6, true);
    b.with(gloss(c));
    cushion(b, e, Vec3::splat(0.016), 2.0, 1);
    b.at(h, Quat::from_rotation_x(-0.42));
    b.lathe(&rounded(&[(0.078, -0.105), (0.068, -0.062), (0.030, -0.020), (0.018, 0.022), (0.0, 0.026)], 8), 16, false);
    b.with(paint(0xfaf4e6));
    b.lathe(&rounded(&[(0.0, -0.030), (0.034, -0.036), (0.062, -0.070), (0.076, -0.104)], 6), 16, false);
    b.pop();
    b.pop();
    at + turn * (h + v(0.0, -0.075, 0.03))
}
/// Two rows of sockets and whatever has been plugged into them since 1998. It lies along Z.
pub(super) fn power_strip(b: &mut Builder) {
    b.with(paint(0xefe9da)).cube(v(0.0, 0.018, 0.0), v(0.046, 0.018, 0.150), 0.006);
    b.with(paint(0xd9574a)).cube(v(0.0, 0.037, 0.130), v(0.012, 0.004, 0.010), 0.0);
    for i in 0..8 {
        let s = if i % 2 == 0 { -1.0f32 } else { 1.0 };
        let (x, z) = (s * 0.022, 0.092 - 0.060 * (i / 2) as f32);
        b.with(paint(0x8a969a));
        b.at(v(x, 0.0365, z), Quat::IDENTITY);
        b.disc(0.0, 0.016, 10, true);
        b.pop();
        if i % 3 != 2 {
            b.with(paint([0xefe9da, 0x6b777d][i % 2])).cube(v(x, 0.050, z), v(0.014, 0.014, 0.017), 0.004);
            // All of them go north, close to the strip, and over the edge of whatever it lies on.
            let k = (i / 2) as f32;
            let way = [
                v(x, 0.060, z), v(x + s * 0.010, 0.088, z - 0.012), v(x + s * 0.030, 0.062, z - 0.050), v(s * (0.052 + 0.004 * k), 0.012, z - 0.090),
                v(s * (0.054 + 0.006 * k), 0.005, -0.150), v(s * (0.058 + 0.010 * k), -0.026, -0.190), v(s * (0.070 + 0.020 * k), -0.041, -0.270),
                v(s * (0.150 - 0.030 * k), -0.041, -0.420), v(s * (0.030 + 0.050 * k), -0.041, -0.600), v(0.10 + s * 0.05, -0.041, -0.900),
            ];
            let way: Vec<Vec3> = (0..=30).map(|q| curve(&way, q as f32 / 30.0)).collect();
            b.tube(&way, &[0.0042; 31], 6, 1.0, Vec3::Y, true);
        }
    }
}

/// A pigeon that has come about the crumbs.
pub(super) fn pigeon(b: &mut Builder, tilt: f32) {
    let grey = paint(0x9aa9b4);
    b.at(v(0.0, 0.105, 0.0), Quat::from_rotation_x(-0.18));
    b.with(grey);
    b.push(Mat4::from_scale(v(0.058, 0.062, 0.105)));
    b.blob(2, |d| d);
    b.pop();
    for s in [-1.0f32, 1.0] {
        b.with(paint(0xb9c4cb));
        cushion(b, v(s * 0.046, 0.012, -0.030), v(0.018, 0.040, 0.092), 2.2, 2);
        b.with(paint(0x5d6c78));
        for k in 0..2 {
            b.cube(v(s * 0.064, 0.004, -0.040 - 0.030 * k as f32), v(0.002, 0.030, 0.008), 0.0);
        }
    }
    b.with(paint(0x7d8c98)).cube(v(0.0, 0.004, -0.130), v(0.026, 0.006, 0.055), 0.003);
    b.pop();
    b.at(v(0.0, 0.155, 0.075), Quat::from_rotation_x(tilt));
    b.with(paint(0x6fa39a));
    b.tube(&[v(0.0, -0.030, -0.016), v(0.0, 0.022, 0.004), v(0.0, 0.055, 0.010)], &[0.036, 0.024, 0.021], 8, 1.0, Vec3::Z, false);
    b.with(paint(0x8595a2));
    cushion(b, v(0.0, 0.070, 0.016), v(0.024, 0.024, 0.028), 2.0, 2);
    b.with(paint(0xe0a89a));
    b.cylinder(v(0.0, 0.066, 0.040), v(0.0, 0.058, 0.066), 0.007, 0.002, 5, true);
    b.with(paint(0xf08a3c));
    for s in [-1.0f32, 1.0] {
        cushion(b, v(s * 0.021, 0.076, 0.026), Vec3::splat(0.0055), 2.0, 1);
    }
    b.pop();
    b.with(paint(0xe0776a));
    for s in [-1.0f32, 1.0] {
        b.cylinder(v(s * 0.022, 0.055, 0.005), v(s * 0.024, 0.004, 0.012), 0.005, 0.005, 5, true);
        b.cube(v(s * 0.024, 0.003, 0.024), v(0.010, 0.003, 0.018), 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_on_the_walls_can_be_written() {
        for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789&:.,-+!?/'>=".chars() {
            assert!(!strokes(c).is_empty(), "nobody knows how to write {c}");
            for p in strokes(c).split(['-', ' ']) {
                let b = p.as_bytes();
                assert!(b.len() == 2 && (b'0'..=b'4').contains(&b[0]) && (b'0'..=b'8').contains(&b[1]), "{c}: {p}");
            }
        }
    }
    #[test]
    fn small_things_face_outwards() {
        let mut b = Builder::new();
        let mut r = Rng::new(1);
        mug(&mut b, Vec3::ZERO, 0.0, PAPER, Some(DARK));
        swivel(&mut b, TEAL);
        plain_chair(&mut b, TEAL);
        for k in [Green::Rubber, Green::Snake, Green::Spider, Green::Cactus, Green::Monstera, Green::Gone, Green::Seedling] {
            plant(&mut b, k, 0.6, TEAL, 4);
        }
        phone(&mut b, Vec3::ZERO, 0.3, PAPER);
        arm_lamp(&mut b, Vec3::ZERO, 0.3, PAPER);
        pigeon(&mut b, 0.1);
        write(&mut b, "PELL & ARDENT", 0.3, 0.15, 0.02);
        write(&mut b, "BREACH", 0.3, 0.15, 0.0);
        note(&mut b, Vec3::ZERO, 0.08, PAPER, &mut r);
        let m = b.finish();
        let bad = m.idx.chunks(3).filter(|t| {
            let q = [0, 1, 2].map(|k| m.verts[t[k] as usize]);
            let p = q.map(|q| Vec3::from(q.pos));
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            n.length() > 1e-9 && n.dot(q.iter().map(|q| unpack_normal(q.normal)).sum::<Vec3>()) < 0.0
        });
        assert_eq!(bad.count(), 0, "of {} triangles", m.tris());
    }
}
