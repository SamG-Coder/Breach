//! The court of the Registrar: a round room thirty metres across under a dome of drawers. Two galleries
//! run round it like the tiers of a theatre, each behind the one below, so that nothing ever hangs over
//! whoever fights on the floor. The far side is flat and full of drawers from top to bottom, with his
//! counter before it. The origin is the middle of the floor; angles count from the entrance in the south,
//! to the east.

use super::parts::*;
use super::shelves::{self, storey};
use crate::math::*;
use crate::mesh::*;
use glam::{Quat, Vec2, Vec3};

/// The edge of the floor, of the first gallery and of the second.
pub const RINGS: [f32; 3] = [14.0, 17.0, 20.0];
/// How high the galleries lie.
pub const TIER: f32 = 3.0;
/// Where the galleries end on both sides of the counter, as an angle.
pub const BREAK: f32 = 2.392;
/// The flat wall behind the counter.
pub const BACK: f32 = -14.7;
/// Half the width of the way in, and how high it is under the second gallery.
pub const PASS: f32 = 2.2;
const PASS_HIGH: f32 = 4.75;
/// How far the way in reaches, from the middle of the floor to the wall of the drawers.
pub const PASS_LONG: f32 = 21.0;
/// The stairs up to the first gallery and from there to the second: where they begin, where they arrive,
/// where the landing ends (angles), and between which radii they lie.
pub const STAIRS: [([f32; 3], [f32; 2]); 2] = [([0.42, 1.04, 1.17], [11.9, 14.0]), ([1.90, 1.36, 1.25], [15.55, 17.0])];
/// His counter: half its width, its near and far edge, its height.
pub const COUNTER: (f32, f32, f32, f32) = (3.75, -7.45, -8.60, 1.30);
/// Between the shutter and the counter when it is up.
pub const LIFT: f32 = 5.35;
/// The room behind the wall where the oath lies: half its width, its height, its far end.
pub const NICHE: (f32, f32, f32) = (1.7, 4.8, -19.6);
/// Where the dome springs, and how much higher it is in the middle.
const DOME: (f32, f32) = (9.2, 13.0);
/// The drawers in the wall behind him: so wide and so high, the lowest so far above the floor.
pub const CELL: (f32, f32, f32) = (1.7, 0.9, 0.3);
const COLS: i32 = 16;

pub fn ring(a: f32, r: f32, y: f32) -> Vec3 {
    v(a.sin() * r, y, a.cos() * r)
}

/// Height of the floor, seen from the middle of it.
pub fn floor(l: Vec3) -> f32 {
    let (r, a) = (Vec2::new(l.x, l.z).length(), l.x.atan2(l.z).abs());
    let way_in = l.x.abs() < PASS && l.z > 0.0;
    if a > BREAK || r > RINGS[2] + 0.5 && way_in {
        return 0.0;
    }
    let climb = |([from, to, _], _): ([f32; 3], [f32; 2])| TIER * saturate((a - from) / (to - from));
    let on = |([from, _, end], [r0, r1]): ([f32; 3], [f32; 2])| r > r0 && r <= r1 && a > from.min(end) && a < from.max(end);
    if r > RINGS[1] {
        if way_in && l.y < TIER * 2.0 - 0.75 { 0.0 } else { TIER * 2.0 }
    } else if r > RINGS[0] {
        if way_in {
            0.0
        } else if on(STAIRS[1]) {
            TIER + climb(STAIRS[1])
        } else {
            TIER
        }
    } else if on(STAIRS[0]) {
        climb(STAIRS[0])
    } else {
        0.0
    }
}

/// Height of the dome over a place.
fn dome(x: f32, z: f32) -> f32 {
    DOME.0 + DOME.1 * (1.0 - (x * x + z * z) / (RINGS[2] * RINGS[2])).max(0.0).sqrt()
}

/// The floor: rings of slabs, the hours in brass, and one great stone in the middle.
pub fn ground() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(12);
    b.with(stone(3).tint(0.62));
    b.push(glam::Mat4::from_translation(Vec3::Y * -0.03));
    b.disc(0.0, RINGS[0] + 0.3, 48, true);
    b.pop();
    b.quad(v(-14.2, -0.028, -5.0), v(14.2, -0.028, -5.0), v(14.2, -0.028, BACK), v(-14.2, -0.028, BACK));
    let rows = 8;
    let (r0, r1) = (2.4, RINGS[0]);
    let step = (r1 - r0) / rows as f32;
    let wedge = |b: &mut Builder, a0: f32, a1: f32, q0: f32, q1: f32, m: Mat| {
        let g = 0.014;
        let n = (((a1 - a0) * q1 / 0.55).ceil() as i32).max(1);
        // The joints between neighbours are straight, the edges as round as the room.
        let at = |i: i32, q: f32, y: f32| ring(lerp(a0 + g / q.max(0.5), a1 - g / q.max(0.5), i as f32 / n as f32), q, y);
        for i in 0..n {
            b.with(m);
            b.quad(at(i, q1 - g, 0.0), at(i + 1, q1 - g, 0.0), at(i + 1, q0 + g, 0.0), at(i, q0 + g, 0.0));
            b.with(m.tint(1.18));
            b.quad(at(i, q1 - g, 0.002), at(i + 1, q1 - g, 0.002), at(i + 1, q1 - g - 0.05, 0.002), at(i, q1 - g - 0.05, 0.002));
        }
    };
    for j in 0..rows {
        let (q0, q1) = (r0 + step * j as f32, r0 + step * (j + 1) as f32);
        let n = ((q0 + q1) * PI / 1.9).round() as i32;
        let o = r.f();
        let dark = j == 4;
        for i in 0..n {
            let a = |i: i32| (i as f32 + o) / n as f32 * TAU;
            wedge(&mut b, a(i), a(i + 1), q0, q1, if dark { stone(2).tint(r.range(0.88, 1.0)) } else { stone(1).tint(r.range(0.86, 1.04)) });
        }
    }
    // Before the wall, where it is not round. The rings lie on top of these.
    b.at(Vec3::Y * -0.004, Quat::IDENTITY);
    for i in 0..10 {
        for j in 0..4 {
            let (x, z) = (-14.5 + 2.9 * i as f32, BACK + 1.55 * j as f32);
            shelves::tile(&mut b, [x, x + 2.9, z, z + 1.55], stone(1).tint(r.range(0.84, 1.0)));
        }
    }
    b.pop();
    // The hours. The one in the north has the counter on it.
    for h in 0..12 {
        let a = h as f32 / 12.0 * TAU;
        b.at(Vec3::Y * 0.007, turn(a));
        b.with(brass());
        let (w, l) = if h % 3 == 0 { (0.085, 1.9) } else { (0.045, 1.2) };
        b.quad(v(-w, 0.0, 12.0), v(w, 0.0, 12.0), v(w, 0.0, 12.0 - l), v(-w, 0.0, 12.0 - l));
        b.pop();
    }
    b.at(Vec3::Y * 0.006, Quat::from_rotation_x(-PI * 0.5));
    b.with(stone(0));
    round(&mut b, Vec3::ZERO, 2.4, 40);
    b.with(stone(2));
    round(&mut b, Vec3::Z * 0.002, 1.7, 36);
    b.with(brass());
    hoop(&mut b, Vec3::Z * 0.004, 2.28, 2.36, 40);
    hoop(&mut b, Vec3::Z * 0.004, 1.66, 1.72, 36);
    // A seal, as large as a table, that has never been used on anything.
    b.with(paint(0x8f2320));
    round(&mut b, Vec3::Z * 0.004, 1.05, 24);
    b.with(paint(0xb5302b));
    hoop(&mut b, Vec3::Z * 0.006, 0.80, 0.90, 24);
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU;
        let (d, n) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        b.quad(d * 0.14 - n * 0.05 + Vec3::Z * 0.006, d * 0.68 - n * 0.02 + Vec3::Z * 0.006, d * 0.68 + n * 0.02 + Vec3::Z * 0.006, d * 0.14 + n * 0.05 + Vec3::Z * 0.006);
    }
    b.pop();
    b.finish()
}

/// Steps between two angles and two radii, from `y0` to `y1`.
fn steps(b: &mut Builder, from: f32, to: f32, [r0, r1]: [f32; 2], y0: f32, y1: f32) {
    let n = ((y1 - y0) / 0.2).round() as i32;
    let way = (to - from).signum();
    for i in 0..n {
        let a = |i: i32| lerp(from, to, i as f32 / n as f32);
        let y = lerp(y0, y1, (i + 1) as f32 / n as f32);
        let (p, q) = (a(i), a(i + 1));
        let c = [ring(p, r0, y), ring(p, r1, y), ring(q, r1, y), ring(q, r0, y)];
        let mut face = |m: Mat, c: [Vec3; 4], up: Vec3| {
            b.with(m);
            if (c[1] - c[0]).cross(c[3] - c[0]).dot(up) > 0.0 { b.quad(c[0], c[1], c[2], c[3]) } else { b.quad(c[3], c[2], c[1], c[0]) }
        };
        face(stone(1).tint(if i % 2 == 0 { 1.04 } else { 0.95 }), c, Vec3::Y);
        let down = Vec3::Y * (y1 - y0) / n as f32;
        let back = -way * v(p.cos(), 0.0, -p.sin());
        face(stone(2), [c[0] - down, c[1] - down, c[1], c[0]], back);
        // Its nosing, pale, so that one sees where to put the foot.
        let e = |a: f32, r: f32| ring(a + way * 0.05 / r, r, y + 0.004);
        face(stone(0), [ring(p, r0, y + 0.004), ring(p, r1, y + 0.004), e(p, r1), e(p, r0)], Vec3::Y);
        face(stone(0), [c[0] - Vec3::Y * 0.05 + back * 0.006, c[1] - Vec3::Y * 0.05 + back * 0.006, c[1] + back * 0.006, c[0] + back * 0.006], back);
        // The side towards the middle.
        let foot = Vec3::Y * (y - y0);
        face(stone(1).tint(0.92), [c[0] - foot, c[3] - foot, c[3], c[0]], -ring((p + q) * 0.5, 1.0, 0.0));
    }
}

/// A railing along a line of points: lacquer below, brass to put the hand on.
fn railing(b: &mut Builder, line: &[Vec3], ends: bool) {
    let n = line.len() - 1;
    for (i, w) in line.windows(2).enumerate() {
        let (p, q) = (w[0], w[1]);
        let d = (q - p).normalize_or(Vec3::X);
        let m = ((q - p).length() / 0.36).round().max(1.0) as i32;
        for k in 0..m {
            let c = p.lerp(q, k as f32 / m as f32);
            let main = k == 0;
            let (h, s) = if main { (1.04, 0.055) } else { (0.96, 0.020) };
            b.with(lacquer(if main { 1 } else { 0 }));
            b.at(c, turn((-d.z).atan2(d.x)));
            case(b, v(-s, 0.0, -s), v(s, h, s), "fblr");
            if main {
                b.with(brass());
                case(b, v(-s - 0.015, h, -s - 0.015), v(s + 0.015, h + 0.09, s + 0.015), "fblrtu");
            }
            b.pop();
        }
        if ends && i + 1 == n {
            b.with(lacquer(1));
            b.at(q, turn((-d.z).atan2(d.x)));
            case(b, v(-0.055, 0.0, -0.055), v(0.055, 1.04, 0.055), "fblr");
            b.with(brass());
            case(b, v(-0.07, 1.04, -0.07), v(0.07, 1.13, 0.07), "fblrtu");
            b.pop();
        }
        b.with(brass());
        b.beam(p + Vec3::Y * 0.98, q + Vec3::Y * 0.98, 0.075, 0.050, Vec3::Y, 0.0);
        b.with(lacquer(0));
        b.beam(p + Vec3::Y * 0.10, q + Vec3::Y * 0.10, 0.060, 0.050, Vec3::Y, 0.0);
    }
}

/// Points along a ring, close enough together to look round.
fn arc(a0: f32, a1: f32, r: f32, y: f32) -> Vec<Vec3> {
    let n = (((a1 - a0).abs() * r / 1.45).round() as i32).max(1);
    (0..=n).map(|i| ring(lerp(a0, a1, i as f32 / n as f32), r, y)).collect()
}

/// One half of the tiers, with its stairs; `s` is 1 for the east and -1 for the west.
pub fn tiers(s: f32) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(if s > 0.0 { 21 } else { 22 });
    let in_pass = |r: f32| (PASS / r).asin();
    // Three walls of drawers, each standing back behind the one below.
    for (k, (y0, y1, rows, a0)) in [(0.0f32, 3.0f32, 4, in_pass(14.0)), (3.0, 6.0, 4, in_pass(17.0)), (6.0, DOME.0, 4, 0.0)].into_iter().enumerate() {
        let q = RINGS[k];
        let n = ((BREAK - a0) * q / 1.62).round() as i32;
        let d = (BREAK - a0) / n as f32;
        let w = 2.0 * q * (d * 0.5).tan();
        for i in 0..n {
            let a = s * (a0 + d * (i as f32 + 0.5));
            b.at(ring(a, q, 0.0), turn(a + PI));
            let (foot, head) = (if k == 0 { 0.30 } else { 0.18 }, 0.30);
            b.with(lacquer(3));
            plate(&mut b, [-w * 0.5, w * 0.5, y0, y1], 0.0);
            b.with(stone(if k == 0 { 2 } else { 1 }));
            case(&mut b, v(-w * 0.5, y0, 0.0), v(w * 0.5, y0 + foot, 0.09), "ft");
            let h = (y1 - y0 - foot - head) / rows as f32;
            for j in 0..rows {
                let y = y0 + foot + h * j as f32;
                drawer(&mut b, &mut r, [-w * 0.5 + 0.035, w * 0.5 - 0.035, y, y + h], 0.0, (k > 0) as usize);
            }
            if i % 3 == 0 {
                b.with(lacquer(1).tint(1.15));
                case(&mut b, v(-w * 0.5 - 0.08, y0 + foot, 0.0), v(-w * 0.5 + 0.08, y1 - head, 0.075), "flr");
                b.with(brass());
                case(&mut b, v(-w * 0.5 - 0.095, y1 - head - 0.12, 0.0), v(-w * 0.5 + 0.095, y1 - head, 0.095), "ftulr");
            }
            // The edge of the gallery above it.
            b.with(lacquer(1));
            case(&mut b, v(-w * 0.52, y1 - head, 0.0), v(w * 0.52, y1 - 0.13, 0.05), "f");
            b.with(stone(0));
            case(&mut b, v(-w * 0.53, y1 - 0.13, 0.0), v(w * 0.53, y1, 0.16), "ftu");
            b.with(brass());
            plate(&mut b, [-w * 0.53, w * 0.53, y1 - 0.085, y1 - 0.055], 0.164);
            b.pop();
        }
    }
    // What one walks on.
    for (k, y) in [(0usize, TIER), (1, TIER * 2.0)] {
        let (r0, r1) = (RINGS[k] - 0.02, RINGS[k + 1]);
        let n = (BREAK * (r0 + r1) * 0.5 / 1.7).round() as i32;
        for i in 0..n {
            // The first gallery stops at the way in, the second goes over it.
            let at = |i: i32, q: f32| ring(s * lerp(if k == 0 { in_pass(q) } else { 0.0 }, BREAK, i as f32 / n as f32), q, y);
            for (q0, q1, c) in [(r0, r0 + 0.35, 0usize), (r0 + 0.35, r1 - 0.30, 1), (r1 - 0.30, r1, 2)] {
                b.with(stone(c).tint(if c == 1 { r.range(0.86, 1.04) } else { 1.0 }));
                let q = [at(i, q0), at(i, q1), at(i + 1, q1), at(i + 1, q0)];
                if s > 0.0 { b.quad(q[0], q[1], q[2], q[3]) } else { b.quad(q[3], q[2], q[1], q[0]) }
            }
        }
    }
    let up = |i: usize| (STAIRS[i].0, STAIRS[i].1);
    // Up to the first gallery, along the wall.
    let ([from, to, end], q) = up(0);
    steps(&mut b, s * from, s * to, q, 0.0, TIER);
    slab(&mut b, s, to, end, q, 0.0, TIER);
    let climb = |from: f32, to: f32, r: f32, y0: f32, y1: f32| -> Vec<Vec3> { (0..=6).map(|i| i as f32 / 6.0).map(|t| ring(s * lerp(from, to, t), r, lerp(y0, y1, t))).collect() };
    let mut line = climb(from, to, q[0] + 0.10, 0.0, TIER);
    line.push(ring(s * end, q[0] + 0.10, TIER));
    line.push(ring(s * end, q[1] - 0.05, TIER));
    railing(&mut b, &line, false);
    // And back again to the second.
    let ([from2, to2, end2], q2) = up(1);
    steps(&mut b, s * from2, s * to2, q2, TIER, TIER * 2.0);
    slab(&mut b, s, to2, end2, q2, TIER, TIER * 2.0);
    let mut line = climb(from2, to2, q2[0] + 0.08, TIER, TIER * 2.0);
    line.push(ring(s * end2, q2[0] + 0.08, TIER * 2.0));
    line.push(ring(s * end2, q2[1] - 0.05, TIER * 2.0));
    railing(&mut b, &line, false);
    // The railings, open where the stairs arrive.
    let edge = in_pass(14.1);
    railing(&mut b, &arc(s * edge, s * to, RINGS[0] + 0.10, TIER), true);
    railing(&mut b, &arc(s * end, s * BREAK, RINGS[0] + 0.10, TIER), true);
    let notch = [ring(s * edge, RINGS[0] + 0.10, TIER), ring(s * in_pass(16.95), 16.95, TIER)];
    railing(&mut b, &notch, false);
    if s > 0.0 {
        railing(&mut b, &arc(-end2, end2, RINGS[1] + 0.10, TIER * 2.0), true);
    }
    railing(&mut b, &arc(s * to2, s * BREAK, RINGS[1] + 0.10, TIER * 2.0), true);
    for (r0, r1, y) in [(RINGS[0], RINGS[1], TIER), (RINGS[1], RINGS[2], TIER * 2.0)] {
        railing(&mut b, &[ring(s * (BREAK - 0.012), r0 + 0.1, y), ring(s * (BREAK - 0.012), r1 - 0.1, y)], false);
    }
    // Where the tiers are cut off one sees that they are cupboards, too.
    for (r0, r1, y) in [(RINGS[0], RINGS[1], TIER), (RINGS[1], RINGS[2] + 0.4, TIER * 2.0)] {
        let (p, q) = (ring(s * BREAK, r0, 0.0), ring(s * BREAK, r1, 0.0));
        let d = (q - p).normalize();
        // Seen from the counter: left and right change places on the other side.
        let (at, yaw) = if s > 0.0 { (q, (d.z).atan2(-d.x)) } else { (p, (-d.z).atan2(d.x)) };
        b.at(at, turn(yaw));
        let l = r1 - r0;
        b.with(lacquer(3));
        plate(&mut b, [0.0, l, 0.0, y], 0.0);
        b.with(stone(2));
        case(&mut b, v(0.0, 0.0, 0.0), v(l, 0.30, 0.09), "ft");
        let (n, m) = (2, (y / 0.66) as i32);
        for i in 0..n {
            for j in 0..m {
                let (x, h) = (0.08 + (l - 0.16) * i as f32 / n as f32, (y - 0.46) / m as f32);
                drawer(&mut b, &mut r, [x, x + (l - 0.16) / n as f32, 0.32 + h * j as f32, 0.32 + h * (j + 1) as f32], 0.0, 0);
            }
        }
        b.with(stone(0));
        case(&mut b, v(0.0, y - 0.13, 0.0), v(l, y, 0.12), "ftulr");
        b.pop();
    }
    // The side of the way in, under the galleries.
    let z = [(PASS / RINGS[0]).asin().cos() * RINGS[0] - 0.02, PASS_LONG];
    let (at, yaw) = if s > 0.0 { (v(PASS, 0.0, z[0]), -PI * 0.5) } else { (v(-PASS, 0.0, z[1]), PI * 0.5) };
    b.at(at, turn(yaw));
    let l = z[1] - z[0];
    b.with(ashlar(1));
    // The first three metres are only as high as the first gallery.
    let low = RINGS[1] * (PASS / RINGS[1]).asin().cos() - z[0];
    for (x0, x1, h) in if s > 0.0 { [(0.0, low, TIER), (low, l, PASS_HIGH)] } else { [(l - low, l, TIER), (0.0, l - low, PASS_HIGH)] } {
        plate(&mut b, [x0, x1, 0.0, h], 0.0);
    }
    b.with(stone(2));
    case(&mut b, v(0.0, 0.0, 0.0), v(l, 0.42, 0.10), "ft");
    b.with(stone(0));
    case(&mut b, v(0.0, 2.55, 0.0), v(l, 2.70, 0.08), "ftu");
    b.pop();
    b.finish()
}

/// The ceiling of the way in, the lintel at its end with a word for whoever is leaving, and the inside of
/// the doorway in the wall of the drawers.
pub fn mouth() -> Mesh {
    let mut b = Builder::new();
    let z = (PASS / RINGS[1]).asin().cos() * RINGS[1];
    b.with(stone(2));
    b.quad(v(-PASS, PASS_HIGH, z), v(PASS, PASS_HIGH, z), v(PASS, PASS_HIGH, PASS_LONG), v(-PASS, PASS_HIGH, PASS_LONG));
    for i in 0..4 {
        let z = lerp(z + 0.3, PASS_LONG - 0.3, i as f32 / 3.0);
        b.with(stone(0));
        case(&mut b, v(-PASS, PASS_HIGH - 0.22, z - 0.16), v(PASS, PASS_HIGH, z + 0.16), "fbu");
        for s in [-1.0f32, 1.0] {
            let (x0, x1) = if s < 0.0 { (-PASS, -PASS + 0.20) } else { (PASS - 0.20, PASS) };
            case(&mut b, v(x0, 0.0, z - 0.16), v(x1, PASS_HIGH, z + 0.16), if s < 0.0 { "fbr" } else { "fbl" });
        }
    }
    b.with(ashlar(1));
    for i in 0..10 {
        // The doorway from behind: the wall itself has only one side.
        let x = |i: i32| (i as f32 / 5.0 - 1.0) * PASS;
        let (p, q) = (x(i), x(i + 1));
        let z = PASS_LONG - 0.12;
        b.quad(v(q, super::cross::arch(q), z), v(p, super::cross::arch(p), z), v(p, PASS_HIGH, z), v(q, PASS_HIGH, z));
    }
    b.at(v(0.0, 0.0, z), turn(PI));
    b.with(lacquer(1));
    case(&mut b, v(-PASS - 0.05, PASS_HIGH, -0.2), v(PASS + 0.05, TIER * 2.0, 0.06), "f");
    b.with(stone(0));
    case(&mut b, v(-PASS - 0.1, PASS_HIGH - 0.12, -0.2), v(PASS + 0.1, PASS_HIGH + 0.10, 0.16), "ftu");
    case(&mut b, v(-PASS - 0.1, TIER * 2.0 - 0.13, -0.2), v(PASS + 0.1, TIER * 2.0, 0.18), "ftu");
    let w = width("WAY OUT") * 0.5 * 0.5 + 0.2;
    let y = (PASS_HIGH + TIER * 2.0) * 0.5 - 0.01;
    b.with(brass());
    case(&mut b, v(-w - 0.04, y - 0.42, 0.0), v(w + 0.04, y + 0.42, 0.11), "ftulr");
    b.with(paper(2));
    plate(&mut b, [-w, w, y - 0.38, y + 0.38], 0.114);
    b.with(paint(INK));
    b.at(v(0.0, y, 0.12), Quat::IDENTITY);
    write(&mut b, "WAY OUT", 0.44);
    b.pop();
    b.pop();
    b.finish()
}

/// The landing at the head of a stair, and the block under it.
fn slab(b: &mut Builder, s: f32, from: f32, to: f32, [r0, r1]: [f32; 2], y0: f32, y1: f32) {
    let (p, q) = (s * from, s * to);
    let c = [ring(p, r0, y1), ring(p, r1, y1), ring(q, r1, y1), ring(q, r0, y1)];
    let up = (c[1] - c[0]).cross(c[3] - c[0]).y > 0.0;
    b.with(stone(1));
    if up { b.quad(c[0], c[1], c[2], c[3]) } else { b.quad(c[3], c[2], c[1], c[0]) }
    let down = Vec3::Y * (y1 - y0);
    for (e, g, out) in [(c[0], c[3], -ring((p + q) * 0.5, 1.0, 0.0)), (c[3], c[2], v(q.cos(), 0.0, -q.sin()) * (to - from).signum() * s)] {
        b.with(stone(1).tint(0.92));
        if (g - e).cross(down).dot(out) < 0.0 { b.quad(e - down, g - down, g, e) } else { b.quad(g - down, e - down, e, g) }
    }
}

/// The dome, ring upon ring of drawers, and one hole in it. The second mesh is the day behind the hole.
pub fn cupola(hole: Vec3, size: f32) -> [Mesh; 2] {
    let (mut b, mut sky) = (Builder::new(), Builder::new());
    let mut g = Rng::new(9);
    let (n, m) = (48, 9);
    let at = |i: f32, j: f32| {
        let (a, t) = (i / n as f32 * TAU, j / m as f32 * PI * 0.5 * 0.955);
        ring(a, RINGS[2] * t.cos(), DOME.0 + DOME.1 * t.sin())
    };
    let gone = |i: i32, j: i32| at(i as f32 + 0.5, j as f32 + 0.5).distance(hole) < size;
    for j in 0..m {
        for i in 0..n {
            let (f, e) = (i as f32, j as f32);
            let c = [at(f, e), at(f + 1.0, e), at(f + 1.0, e + 1.0), at(f, e + 1.0)];
            if c.iter().all(|p| p.z < BACK - 0.3) {
                continue;
            }
            let mid = (c[0] + c[1] + c[2] + c[3]) * 0.25;
            let into = (v(0.0, DOME.0 - 4.0, 0.0) - mid).normalize();
            if gone(i, j) {
                let k = -into * 0.6;
                sky.with(Mat { emissive: 3.2, ..paint(0xdcecff) });
                sky.quad(c[1] + k, c[0] + k, c[3] + k, c[2] + k);
                b.with(stone(0));
                for (p, q, x, y) in [(0usize, 1usize, i, j - 1), (1, 2, i + 1, j), (2, 3, i, j + 1), (3, 0, i - 1, j)] {
                    if !gone(x, y) {
                        b.quad(c[q], c[p], c[p] + k, c[q] + k);
                    }
                }
                continue;
            }
            // Ribs first, then the drawer inside of them.
            let own = |u: f32, w: f32, d: f32| c[0].lerp(c[1], u).lerp(c[3].lerp(c[2], u), w) + into * d;
            b.with(lacquer(1).tint(if (i / 4) % 2 == 0 { 1.0 } else { 0.94 }));
            b.quad(c[1], c[0], c[3], c[2]);
            let (u, w) = (0.09, 0.10);
            let mut face = |m: Mat, u0: f32, u1: f32, w0: f32, w1: f32, d: f32| {
                b.with(m);
                b.quad(own(u1, w0, d), own(u0, w0, d), own(u0, w1, d), own(u1, w1, d));
            };
            let k = g.range(0.90, 1.10);
            face(lacquer(3), u * 0.55, 1.0 - u * 0.55, w * 0.55, 1.0 - w * 0.55, 0.01);
            face(lacquer(2).tint(1.25 * k), u, 1.0 - u, w, 1.0 - w, 0.05);
            face(lacquer(0).tint(0.85), u, 1.0 - u, 1.0 - w - 0.05, 1.0 - w, 0.055);
            face(brass(), 0.36, 0.64, 0.52, 0.70, 0.058);
            face(paper(0).tint(k), 0.385, 0.615, 0.55, 0.67, 0.062);
            face(brass().tint(0.9), 0.42, 0.58, 0.22, 0.31, 0.075);
        }
    }
    // Twelve ribs of brass, and the ring they hang from.
    for i in 0..12 {
        let line: Vec<Vec3> = (0..=m).map(|j| at(i as f32 * 4.0, j as f32)).filter(|p| p.z > BACK).map(|p| p + (v(0.0, 4.0, 0.0) - p).normalize() * 0.05).collect();
        for w in line.windows(2) {
            b.with(brass());
            b.beam(w[0], w[1], 0.16, 0.12, (Vec3::Y * 4.0 - w[0]).normalize(), 0.0);
        }
    }
    let top = at(0.0, m as f32);
    b.at(v(0.0, top.y - 0.1, 0.0), Quat::IDENTITY);
    b.with(brass());
    b.lathe(&[(0.0, -1.3), (0.14, -1.15), (0.16, -0.95), (0.06, -0.80), (0.5, -0.45), (top.z.abs() + 0.2, -0.15), (top.z.abs() + 0.2, 0.2)], 24, false);
    b.pop();
    [dusk(b.finish(), 8.0, 21.0, 0.46), sky.finish()]
}

/// The middle of a drawer in the wall behind the counter, by column and row from the lower left: a place
/// on the wall's face.
pub fn cell(col: i32, row: i32) -> Vec3 {
    v((col as f32 + 0.5 - COLS as f32 * 0.5) * CELL.0, CELL.2 + (row as f32 + 0.5) * CELL.1, BACK)
}
/// The way up to the lamp he reads by, drawer by drawer, once he has shot them out.
pub const STEPS: [(i32, i32); 9] = [(2, 0), (3, 1), (4, 2), (5, 3), (6, 4), (7, 5), (8, 6), (9, 7), (10, 8)];
/// Where that lamp hangs.
pub fn reading_lamp() -> Vec3 {
    cell(11, 10) + v(0.0, 0.3, 0.05)
}

/// The wall behind the counter: drawers up to the dome, and a doorway to the room with the oath. Nothing
/// stands out of it.
pub fn back() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(77);
    b.at(Vec3::Z * BACK, Quat::IDENTITY);
    let half = COLS as f32 * 0.5 * CELL.0;
    // Lacquer behind it all, as high as the dome lets it.
    let n = 32;
    for i in 0..n {
        let x = |i: i32| (i as f32 / n as f32 * 2.0 - 1.0) * (half + 0.4);
        let (p, q) = (x(i), x(i + 1));
        let foot = if p >= -NICHE.0 - 0.01 && q <= NICHE.0 + 0.01 { NICHE.1 } else { 0.0 };
        b.with(lacquer(3));
        b.quad(v(p, foot, 0.0), v(q, foot, 0.0), v(q, dome(q, BACK).max(DOME.0) + 0.3, 0.0), v(p, dome(p, BACK).max(DOME.0) + 0.3, 0.0));
    }
    b.with(stone(2));
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = if s < 0.0 { (-half, -NICHE.0) } else { (NICHE.0, half) };
        case(&mut b, v(x0, 0.0, 0.0), v(x1, CELL.2 - 0.02, 0.06), "ft");
    }
    for row in 0..26 {
        for col in 0..COLS {
            let c = cell(col, row);
            let q = [c.x - CELL.0 * 0.5 + 0.03, c.x + CELL.0 * 0.5 - 0.03, c.y - CELL.1 * 0.5 + 0.015, c.y + CELL.1 * 0.5 - 0.015];
            if c.x.abs() < NICHE.0 && c.y < NICHE.1 || q[3] > dome(q[0].abs().max(q[1].abs()), BACK) - 0.05 {
                continue;
            }
            drawer(&mut b, &mut r, q, 0.0, (row > 7) as usize);
        }
    }
    // Lines of brass, level with the galleries and between every four columns, to rest the eye on.
    b.with(brass());
    for i in [-6.0f32, -2.0, 2.0, 6.0] {
        let x = i * CELL.0;
        plate(&mut b, [x - 0.024, x + 0.024, if x.abs() < 4.0 && NICHE.0 > x.abs() { NICHE.1 } else { 0.0 }, dome(x, BACK) - 0.2], 0.046);
    }
    for y in [TIER, TIER * 2.0, DOME.0 + 0.1] {
        for (x0, x1) in if y < NICHE.1 { vec![(-half, -NICHE.0 - 0.3), (NICHE.0 + 0.3, half)] } else { vec![(-half, half)] } {
            plate(&mut b, [x0, x1, y - 0.012, y + 0.022], 0.045);
        }
    }
    // The frame of the doorway.
    let (w, h) = (NICHE.0, NICHE.1);
    b.with(stone(0));
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = if s < 0.0 { (-w - 0.28, -w + 0.02) } else { (w - 0.02, w + 0.28) };
        case(&mut b, v(x0, 0.0, -0.2), v(x1, h, 0.10), "flr");
    }
    case(&mut b, v(-w - 0.34, h - 0.05, -0.2), v(w + 0.34, h + 0.28, 0.14), "ftulr");
    b.with(brass());
    plate(&mut b, [-w - 0.34, w + 0.34, h + 0.08, h + 0.12], 0.145);
    // The room behind it: paper on three sides, and a ceiling one could touch from a chair.
    let deep = NICHE.2 - BACK;
    for (s, at, yaw) in [(0usize, v(0.0, 0.0, deep), 0.0f32), (1, v(-w, 0.0, deep * 0.5), PI * 0.5), (2, v(w, 0.0, deep * 0.5), -PI * 0.5)] {
        b.at(at, turn(yaw));
        let half = if s == 0 { w } else { -deep * 0.5 };
        b.with(stone(3));
        case(&mut b, v(-half, 0.0, 0.0), v(half, 0.30, 0.08), "ft");
        storey(&mut b, &mut r, [-half - 0.10, half + 0.10, 0.30, h - 0.1], (if s == 0 { 6 } else { 8 }, 8), 0, false);
        b.with(lacquer(1));
        case(&mut b, v(-half, h - 0.12, 0.0), v(half, h + 0.1, 0.10), "fu");
        b.pop();
    }
    b.with(lacquer(2));
    case(&mut b, v(-w - 0.2, h, deep - 0.2), v(w + 0.2, h, 0.0), "u");
    b.with(stone(2));
    super::cross::plate_up(&mut b, [-w, w, deep, 0.05], 0.004);
    b.with(cloth(RED));
    super::cross::plate_up(&mut b, [-1.25, 1.25, deep + 0.6, 0.0], 0.012);
    b.pop();
    dusk(b.finish(), 5.0, 19.0, 0.46)
}

/// A drawer that has shot out of the wall: the origin is the middle of its front when it is shut, and it
/// moves along +Z. One can stand on it.
pub fn shot_drawer() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(4);
    let (w, h, deep) = (CELL.0 * 0.5 - 0.03, CELL.1 * 0.5 - 0.015, 2.6);
    b.with(lacquer(2));
    case(&mut b, v(-w + 0.03, -h + 0.02, -deep), v(w - 0.03, h - 0.02, 0.0), "lrub");
    b.with(lacquer(0).tint(0.9));
    case(&mut b, v(-w + 0.03, h - 0.02, -deep), v(w - 0.03, h - 0.02, 0.0), "t");
    for i in 0..5 {
        b.with(lacquer(3));
        super::cross::plate_up(&mut b, [-w + 0.05, w - 0.05, -deep + 0.5 * i as f32 + 0.18, -deep + 0.5 * i as f32 + 0.21], h - 0.017);
    }
    b.with(lacquer(1));
    case(&mut b, v(-w, -h, -0.06), v(w, h, 0.0), "ltru");
    drawer(&mut b, &mut r, [-w, w, -h, h], 0.0, 0);
    b.finish()
}

/// The counter, and the rails the shutter runs in.
pub fn counter() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(31);
    let (w, near, far, h) = COUNTER;
    let mid = (near + far) * 0.5;
    let deep = (near - far) * 0.5;
    b.with(stone(3));
    b.cube(v(0.0, 0.10, mid), v(w + 0.06, 0.10, deep + 0.06), 0.0);
    b.with(lacquer(2));
    b.cube(v(0.0, 0.68, mid), v(w, 0.50, deep), 0.0);
    for i in 0..5 {
        let (x, l) = (-w + w * 0.4 * (i as f32 + 0.5), w * 0.2 - 0.07);
        b.at(v(x, 0.0, near), Quat::IDENTITY);
        raised(&mut b, [-l, l, 0.28, 1.10], 0.0, 0.045, 0.045, lacquer(1));
        raised(&mut b, [-l + 0.16, l - 0.16, 0.42, 0.96], 0.045, 0.02, 0.03, lacquer(1).tint(1.12));
        b.with(brass());
        b.quad(v(0.0, 0.51, 0.070), v(0.20, 0.69, 0.070), v(0.0, 0.87, 0.070), v(-0.20, 0.69, 0.070));
        b.pop();
        b.at(v(-x, 0.0, far), turn(PI));
        for y in [0.24f32, 0.55, 0.86] {
            drawer(&mut b, &mut r, [-l - 0.04, l + 0.04, y, y + 0.29], 0.0, 0);
        }
        b.pop();
    }
    b.with(lacquer(0));
    b.cube(v(0.0, h - 0.06, mid), v(w + 0.16, 0.06, deep + 0.16), 0.02);
    b.with(brass());
    b.cube(v(0.0, h - 0.135, mid), v(w + 0.10, 0.018, deep + 0.10), 0.0);
    b.with(cloth(0x74262a));
    super::cross::plate_up(&mut b, [-w + 0.10, w - 0.10, far + 0.08, near - 0.08], h + 0.004);
    // What he needs: stamps on a rack, ink by the pint, a bell for people, and what came in today.
    b.at(v(-1.9, h, mid + 0.18), turn(0.12));
    b.with(brass());
    b.cube(v(0.0, 0.03, 0.0), v(0.55, 0.03, 0.17), 0.01);
    b.beam(v(-0.5, 0.42, 0.0), v(0.5, 0.42, 0.0), 0.03, 0.03, Vec3::Y, 0.0);
    for s in [-1.0f32, 1.0] {
        b.beam(v(s * 0.5, 0.0, 0.0), v(s * 0.5, 0.44, 0.0), 0.03, 0.03, Vec3::Z, 0.0);
    }
    for i in 0..5 {
        b.at(v(-0.38 + 0.19 * i as f32, 0.12, 0.02), Quat::IDENTITY);
        b.with(paint([0x7a2a22, 0x35302c, 0x7a2a22, 0x2f4a72, 0x35302c][i]));
        b.lathe(&[(0.0, 0.0), (0.062, 0.0), (0.062, 0.05), (0.022, 0.08), (0.020, 0.16), (0.045, 0.22), (0.045, 0.27), (0.0, 0.30)], 9, false);
        b.pop();
    }
    b.pop();
    b.at(v(1.55, h, mid - 0.10), Quat::IDENTITY);
    b.with(Mat { rough: 0.2, ..paint(0x232a44) });
    b.lathe(&[(0.20, 0.0), (0.24, 0.06), (0.22, 0.24), (0.10, 0.30), (0.10, 0.34), (0.13, 0.36), (0.0, 0.36)], 14, false);
    b.with(paper(2));
    b.tuft(v(0.02, 0.32, 0.0), v(0.35, 1.0, -0.10), Vec3::Z, 0.95, 0.10, 0.18);
    b.pop();
    b.at(v(0.35, h, mid + 0.30), Quat::IDENTITY);
    b.with(brass());
    b.lathe(&[(0.12, 0.0), (0.12, 0.02), (0.105, 0.03), (0.095, 0.08), (0.055, 0.12), (0.015, 0.135), (0.015, 0.16), (0.0, 0.165)], 16, false);
    b.pop();
    for (x, z, t) in [(2.45f32, 0.12f32, 0.62f32), (2.95, 0.05, 0.36), (3.35, -0.12, 0.82), (-3.25, 0.05, 0.50), (-2.85, -0.15, 0.28)] {
        let at = v(x, h, mid + z);
        shelves::bundle(&mut b, &mut r, at, v(0.20, t, 0.28));
    }
    // The rails, thin enough to see past.
    for s in [-1.0f32, 1.0] {
        let x = s * (w + 0.36);
        b.with(stone(2));
        b.cube(v(x, 0.18, mid), v(0.26, 0.18, 0.26), 0.02);
        b.with(lacquer(1));
        case(&mut b, v(x - 0.10, 0.36, mid - 0.10), v(x + 0.10, 13.6, mid + 0.10), "fblr");
        b.with(brass());
        plate(&mut b, [x - 0.028, x + 0.028, 0.5, 13.5], mid + 0.106);
        for y in [0.36f32, 3.9, 7.4, 10.9, 13.4] {
            case(&mut b, v(x - 0.135, y, mid - 0.135), v(x + 0.135, y + 0.14, mid + 0.135), "fblrtu");
        }
        b.at(v(x, 13.6, mid), Quat::IDENTITY);
        b.lathe(&[(0.10, 0.0), (0.06, 0.10), (0.16, 0.28), (0.16, 0.38), (0.0, 0.62)], 10, false);
        b.pop();
    }
    // A beam across, with two wheels in it, and chains up into the dome.
    b.with(lacquer(1));
    b.cube(v(0.0, 13.1, mid), v(w + 0.36, 0.16, 0.10), 0.0);
    for s in [-1.0f32, 1.0] {
        b.with(brass());
        b.at(v(s * 2.4, 13.35, mid), Quat::from_rotation_x(PI * 0.5));
        b.lathe(&[(0.0, -0.07), (0.34, -0.07), (0.30, 0.0), (0.34, 0.07), (0.0, 0.07)], 18, true);
        b.pop();
        b.with(brass().tint(0.75));
        b.cylinder(v(s * 2.4, 13.6, mid), v(s * 2.4, dome(2.4, mid), mid), 0.022, 0.022, 5, false);
    }
    b.finish()
}

/// The shutter, 7.9 m wide, in slats: the origin is the middle of its lower edge.
pub fn shutter() -> Mesh {
    let mut b = Builder::new();
    let (w, h) = (COUNTER.0 + 0.24, 4.9);
    let n = 14;
    for i in 0..n {
        let (y0, y1) = (h * i as f32 / n as f32, h * (i + 1) as f32 / n as f32);
        for yaw in [0.0f32, PI] {
            b.at(Vec3::ZERO, turn(yaw));
            raised(&mut b, [-w, w, y0, y1], 0.02, 0.05, 0.035, Mat::hex(0x4b6077, layer::PLASTER, 0.42).tint(if i % 2 == 0 { 1.0 } else { 0.93 }));
            b.pop();
        }
    }
    b.with(brass());
    b.cube(v(0.0, 0.0, 0.0), v(w, 0.07, 0.11), 0.01);
    b.cube(v(0.0, h, 0.0), v(w, 0.06, 0.09), 0.01);
    b.with(brass().tint(0.75));
    for s in [-1.0f32, 1.0] {
        b.cylinder(v(s * 2.4, h, 0.0), v(s * 2.4, h + 1.6, 0.0), 0.022, 0.022, 5, false);
    }
    // One word, for people who come too late, and for people who can read.
    let size = 1.30;
    let half = width("CLOSED") * size * 0.5 + 0.45;
    b.with(brass());
    b.cube(v(0.0, h * 0.52, 0.09), v(half + 0.07, size * 0.5 + 0.42, 0.03), 0.01);
    b.with(paper(2));
    plate(&mut b, [-half, half, h * 0.52 - size * 0.5 - 0.35, h * 0.52 + size * 0.5 + 0.35], 0.125);
    b.with(paint(RED));
    for y in [-size * 0.5 - 0.27, size * 0.5 + 0.21] {
        plate(&mut b, [-half + 0.12, half - 0.12, h * 0.52 + y, h * 0.52 + y + 0.06], 0.130);
    }
    b.at(v(0.0, h * 0.52, 0.132), Quat::IDENTITY);
    write(&mut b, "CLOSED", size);
    b.pop();
    b.finish()
}

/// What the closing bell hangs in: two posts and a yoke over the railing of the second gallery, high above
/// the way in. The origin is where the bell turns.
pub const BELL: Vec3 = Vec3::new(0.0, 10.35, 17.75);
/// How big it is: at one it would be a bell for a door.
const LOUD: f32 = 1.45;
pub fn bell_frame() -> Mesh {
    let mut b = Builder::new();
    let foot = TIER * 2.0 - BELL.y;
    for s in [-1.0f32, 1.0] {
        b.with(lacquer(1));
        b.timber(v(s * 1.42, foot, 0.0), v(s * 1.22, 0.42, 0.0), 0.19);
        b.timber(v(s * 1.36, foot + 1.3, 0.0), v(s * 1.36, foot, 0.95), 0.11);
        b.with(brass());
        for (y, x) in [(foot + 0.14, 1.41f32), (foot + 1.5, 1.35), (-0.10, 1.25)] {
            b.cube(v(s * x, y, 0.0), v(0.13, 0.065, 0.13), 0.01);
        }
    }
    b.with(lacquer(0));
    b.cube(v(0.0, 0.56, 0.0), v(1.68, 0.16, 0.17), 0.02);
    b.with(lacquer(1));
    b.prism(&[Vec2::new(-1.35, 0.72), Vec2::new(1.35, 0.72), Vec2::new(0.0, 1.42)], -0.11, 0.11);
    for yaw in [0.0f32, PI] {
        b.at(Vec3::ZERO, turn(yaw));
        b.with(brass());
        round(&mut b, v(0.0, 0.98, 0.118), 0.15, 14);
        b.pop();
    }
    b.with(brass());
    b.at(v(0.0, 1.36, 0.0), Quat::IDENTITY);
    b.lathe(&[(0.07, 0.0), (0.05, 0.10), (0.15, 0.25), (0.15, 0.36), (0.0, 0.60)], 10, false);
    b.pop();
    b.finish()
}

/// The closing bell. It swings about its origin; its rope hangs down to whoever may be bothered to climb up.
pub fn bell() -> Mesh {
    let mut b = Builder::new();
    b.push(glam::Mat4::from_scale(Vec3::splat(LOUD)));
    b.with(lacquer(2));
    b.cube(v(0.0, 0.0, 0.0), v(0.80, 0.075, 0.075), 0.01);
    b.with(brass());
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * 0.13, -0.10, 0.0), v(0.03, 0.12, 0.05), 0.0);
    }
    let shape = [(0.10f32, -0.20f32), (0.27, -0.26), (0.36, -0.42), (0.40, -0.70), (0.46, -0.95), (0.60, -1.16), (0.66, -1.24), (0.64, -1.29)];
    let out: Vec<(f32, f32)> = rounded(&shape.iter().rev().copied().collect::<Vec<_>>(), 22);
    // Somebody polishes it. It is the only thing down here that has ever been polished.
    b.with(Mat { metal: 0.55, emissive: 0.05, ..Mat::hex(0xffcb62, layer::NONE, 0.27) });
    b.lathe(&out, 28, false);
    b.with(brass().tint(0.42));
    b.lathe(&out.iter().rev().map(|p| (p.0 * 0.94, p.1)).collect::<Vec<_>>(), 28, false);
    for (y, m) in [(-0.52f32, brass().tint(0.8)), (-0.80, paint(RED)), (-1.02, brass().tint(0.8))] {
        let q = out.iter().min_by(|a, b| (a.1 - y).abs().total_cmp(&(b.1 - y).abs())).expect("a bell has a side").0;
        b.with(m);
        b.lathe(&[(q - 0.02, y - 0.03), (q + 0.022, y - 0.02), (q + 0.022, y + 0.02), (q - 0.02, y + 0.03)], 28, true);
    }
    b.with(iron_dark());
    b.cylinder(v(0.0, -0.3, 0.0), v(0.0, -1.18, 0.0), 0.022, 0.030, 7, false);
    b.at(v(0.0, -1.24, 0.0), Quat::IDENTITY);
    b.blob(1, |d| d * 0.105);
    b.pop();
    b.pop();
    // Rope and tassel.
    let (x, z, low) = (0.92, 0.55, TIER * 2.0 - BELL.y + 1.25);
    b.with(brass());
    b.beam(v(x, 0.0, 0.0), v(x, 0.0, z + 0.03), 0.07, 0.07, Vec3::Y, 0.0);
    b.with(cloth(0xb23a32));
    b.cylinder(v(x, low, z), v(x, 0.0, z), 0.026, 0.026, 7, false);
    b.at(v(x, low - 0.36, z), Quat::IDENTITY);
    b.with(paint(RED));
    b.lathe(&[(0.085, 0.0), (0.075, 0.26), (0.030, 0.31), (0.055, 0.37), (0.0, 0.45)], 10, true);
    b.pop();
    b.finish()
}
fn iron_dark() -> Mat {
    Mat { metal: 0.5, ..paint(0x3d4250) }
}

/// Everything one can run into: middle, halves, yaw, and from where to where it reaches upwards.
pub fn solid() -> Vec<(Vec2, Vec2, f32, f32, f32)> {
    let mut out = vec![];
    let mut along = |a0: f32, a1: f32, r: f32, half: f32, y: (f32, f32)| {
        // Pieces of a ring, each standing square to the middle.
        let n = (((a1 - a0).abs() * r / 2.2).ceil() as i32).max(1);
        for i in 0..n {
            let (a, d) = (lerp(a0, a1, (i as f32 + 0.5) / n as f32), (a1 - a0).abs() / n as f32);
            let c = ring(a, r, 0.0);
            out.push((xz(c), Vec2::new(r * (d * 0.5).tan() + 0.02, half), a, y.0, y.1));
        }
    };
    let in_pass = |r: f32| (PASS / r).asin();
    let ([f0, t0, e0], [a0, b0]) = STAIRS[0];
    let ([f1, t1, e1], [a1, b1]) = STAIRS[1];
    for s in [-1.0f32, 1.0] {
        along(s * in_pass(14.0), s * BREAK, RINGS[0] + 0.45, 0.45, (-1.0, TIER));
        along(s * in_pass(17.0), s * BREAK, RINGS[1] + 0.45, 0.45, (2.0, TIER * 2.0));
        along(0.0, s * (BREAK + 0.06), RINGS[2] + 0.45, 0.45, (4.8, 14.0));
        // Railings.
        along(s * in_pass(14.1), s * t0, RINGS[0] + 0.10, 0.06, (TIER, TIER + 1.0));
        along(s * e0, s * BREAK, RINGS[0] + 0.10, 0.06, (TIER, TIER + 1.0));
        along(0.0, s * e1, RINGS[1] + 0.10, 0.06, (TIER * 2.0, TIER * 2.0 + 1.0));
        along(s * t1, s * BREAK, RINGS[1] + 0.10, 0.06, (TIER * 2.0, TIER * 2.0 + 1.0));
        // The stairs are open where one steps on them, and nowhere else.
        for i in 0..5 {
            let (k0, k1) = (i as f32 / 5.0, (i + 1) as f32 / 5.0);
            along(s * lerp(f0, t0, k0), s * lerp(f0, t0, k1), a0 + 0.06, 0.08, (-1.0, TIER * k1 + 1.0));
            along(s * lerp(f1, t1, k0), s * lerp(f1, t1, k1), a1 + 0.05, 0.08, (2.0, TIER * (1.0 + k1) + 1.0));
        }
        along(s * t0, s * e0, a0 + 0.06, 0.08, (-1.0, TIER + 1.0));
        along(s * t1, s * e1, a1 + 0.05, 0.08, (2.0, TIER * 2.0 + 1.0));
    }
    let mut across = |a: f32, r0: f32, r1: f32, half: f32, y: (f32, f32)| {
        let c = ring(a, (r0 + r1) * 0.5, 0.0);
        out.push((xz(c), Vec2::new(half, (r1 - r0) * 0.5), a, y.0, y.1));
    };
    for s in [-1.0f32, 1.0] {
        across(s * (e0 + 0.006), a0, b0, 0.08, (-1.0, TIER + 1.0));
        across(s * (e1 - 0.005), a1, b1, 0.08, (2.0, TIER * 2.0 + 1.0));
        // Where the tiers are cut off.
        across(s * (BREAK - 0.018), RINGS[0], RINGS[1], 0.28, (-1.0, TIER));
        across(s * (BREAK - 0.015), RINGS[1], RINGS[2] + 0.4, 0.28, (-1.0, TIER * 2.0));
        across(s * (BREAK - 0.012), RINGS[0], RINGS[1], 0.07, (TIER, TIER + 1.0));
        across(s * (BREAK - 0.012), RINGS[1], RINGS[2], 0.07, (TIER * 2.0, TIER * 2.0 + 1.0));
    }
    let mut block = |x: (f32, f32), z: (f32, f32), y: (f32, f32)| out.push((Vec2::new(x.0 + x.1, z.0 + z.1) * 0.5, Vec2::new((x.1 - x.0).abs(), (z.1 - z.0).abs()) * 0.5, 0.0, y.0, y.1));
    for s in [-1.0f32, 1.0] {
        // The way in; its first three metres only reach up to the gallery.
        block((s * PASS, s * (PASS + 1.6)), (13.75, 16.9), (-1.0, TIER));
        block((s * PASS, s * (PASS + 0.12)), (13.9, 16.9), (TIER, TIER + 1.0));
        block((s * PASS, s * (PASS + 1.6)), (16.9, PASS_LONG), (-1.0, PASS_HIGH));
        // The wall behind the counter, the room in it, the posts of the shutter.
        block((s * NICHE.0, s * 15.5), (BACK, BACK - 1.0), (-1.0, 20.0));
        block((s * NICHE.0, s * (NICHE.0 + 0.5)), (BACK, NICHE.2), (-1.0, 6.0));
        block((s * (COUNTER.0 + 0.10), s * (COUNTER.0 + 0.62)), ((COUNTER.1 + COUNTER.2) * 0.5 - 0.26, (COUNTER.1 + COUNTER.2) * 0.5 + 0.26), (-1.0, 13.0));
    }
    block((-NICHE.0 - 0.5, NICHE.0 + 0.5), (NICHE.2, NICHE.2 - 0.5), (-1.0, 6.0));
    block((-COUNTER.0 - 0.12, COUNTER.0 + 0.12), (COUNTER.1 + 0.12, COUNTER.2 - 0.12), (-1.0, COUNTER.3 + 0.1));
    // The desk, and the frame of the bell.
    block((-0.85, 0.85), (DESK - 0.50, DESK + 0.50), (-1.0, 1.35));
    for s in [-1.0f32, 1.0] {
        block((s * 1.25, s * 1.54), (BELL.z - 0.2, BELL.z + 1.0), (TIER * 2.0, 10.0));
    }
    out
}

/// Where the desk stands in its room.
pub const DESK: f32 = -17.9;

/// One of the six lamps, let down on a rod out of the dome: the origin is its light.
pub fn great_lamp(rod: f32) -> Mesh {
    let mut b = Builder::new();
    b.with(brass());
    b.cylinder(v(0.0, 0.62, 0.0), v(0.0, rod, 0.0), 0.030, 0.030, 7, false);
    b.lathe(&[(0.20, 0.44), (0.22, 0.52), (0.09, 0.62), (0.05, 0.80), (0.0, 0.84)], 12, false);
    for i in 1..((rod / 1.6) as i32) {
        b.at(v(0.0, 0.8 + 1.6 * i as f32, 0.0), Quat::IDENTITY);
        b.lathe(&[(0.030, -0.06), (0.07, 0.0), (0.030, 0.06)], 8, false);
        b.pop();
    }
    b.with(Mat { rough: 0.25, ..lacquer(1).tint(1.15) });
    b.lathe(&[(1.05, 0.10), (1.02, 0.17), (0.62, 0.40), (0.22, 0.53), (0.0, 0.54)], 28, false);
    b.with(Mat { emissive: 0.80, ..paint(0xffd38a) });
    b.lathe(&[(0.0, 0.50), (0.22, 0.49), (0.62, 0.36), (1.05, 0.10)], 28, false);
    b.with(brass());
    b.lathe(&[(1.03, 0.065), (1.07, 0.080), (1.07, 0.115), (1.03, 0.130)], 28, true);
    shelves::pear(&mut b, 0.0, GREAT, true);
    b.with(bronze());
    b.lathe(&[(0.0, -0.215 * GREAT - 0.10), (0.05, -0.215 * GREAT - 0.04), (0.08, -0.200 * GREAT)], 10, false);
    b.finish()
}
/// What hides its glass once it is out, or while it burns low.
pub fn great_cover(lit: bool) -> Mesh {
    shelves::cover(lit, GREAT, &[(0.0, 0.49), (0.22, 0.48), (0.62, 0.35), (1.02, 0.105)])
}
/// How much bigger their glass is than that of the lamps in the streets.
pub const GREAT: f32 = 2.3;
/// Where they hang.
pub fn lamps() -> [Vec3; 6] {
    [0.55f32, 1.38, 2.10].map(|a| [ring(a, 10.4, 7.6), ring(-a, 10.4, 7.6)]).concat().try_into().expect("twice three")
}
/// The dome over one of them.
pub fn over(at: Vec3) -> f32 {
    dome(at.x, at.z) - at.y
}

/// The desk with the oath of the Avenue: one page under glass, and the edge where the rest of it was.
pub fn desk() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(8);
    b.with(stone(1));
    b.cube(v(0.0, 0.07, 0.0), v(1.25, 0.07, 0.85), 0.02);
    b.with(lacquer(1));
    b.cube(v(0.0, 0.52, -0.02), v(0.70, 0.40, 0.36), 0.015);
    for s in [-1.0f32, 1.0] {
        b.with(lacquer(2));
        raised(&mut b, [if s < 0.0 { -0.62 } else { 0.04 }, if s < 0.0 { -0.04 } else { 0.62 }, 0.22, 0.84], 0.34, 0.025, 0.03, lacquer(1).tint(1.1));
        b.with(brass());
        round(&mut b, v(s * 0.10, 0.54, 0.372), 0.022, 8);
    }
    b.with(lacquer(0));
    b.cube(v(0.0, 0.95, 0.0), v(0.82, 0.035, 0.46), 0.012);
    // The case leans towards whoever reads.
    b.at(v(0.0, 1.10, 0.02), Quat::from_rotation_x(-PI * 0.5 + 0.42));
    b.with(cloth(0x2a3350));
    plate(&mut b, [-0.62, 0.62, -0.40, 0.40], 0.0);
    b.with(lacquer(1));
    b.cube(v(0.0, 0.0, -0.05), v(0.68, 0.46, 0.045), 0.01);
    // The page. Its lower edge is torn from left to right, slowly, by somebody who was sorry.
    b.push(glam::Mat4::from_scale(v(1.22, 1.22, 1.0)));
    let tear = [-0.235f32, -0.215, -0.245, -0.225, -0.262, -0.238, -0.270, -0.250, -0.282, -0.262, -0.298];
    b.with(paper(0).emissive(0.06));
    for i in 0..10 {
        let (x0, x1) = (-0.25 + 0.05 * i as f32, -0.20 + 0.05 * i as f32);
        b.quad(v(x0, tear[i], 0.012), v(x1, tear[i + 1], 0.012), v(x1, 0.34, 0.012), v(x0, 0.34, 0.012));
    }
    b.with(paint(INK));
    b.at(v(0.0, 0.285, 0.014), Quat::IDENTITY);
    write(&mut b, "THE LONG AVENUE", 0.030);
    b.pop();
    for i in 0..4 {
        let y = 0.225 - 0.112 * i as f32;
        b.with(paint(INK).tint(2.0));
        scribble(&mut b, &mut r, [-0.20, 0.13, y - 0.066, y], 0.014, 3);
        seal(&mut b, &mut r, v(0.185, y - 0.033, 0.014), 0.027);
    }
    // The fifth begins, and that is all.
    b.with(paint(INK).tint(2.0));
    plate(&mut b, [-0.20, -0.06, -0.232, -0.222], 0.014);
    b.pop();
    // Glass is drawn as its edges and two strokes of light.
    b.with(brass());
    for (p, q) in [((-0.66f32, -0.44f32), (0.66f32, -0.44f32)), ((0.66, -0.44), (0.66, 0.44)), ((0.66, 0.44), (-0.66, 0.44)), ((-0.66, 0.44), (-0.66, -0.44))] {
        b.beam(v(p.0, p.1, 0.10), v(q.0, q.1, 0.10), 0.022, 0.022, Vec3::Z, 0.0);
        b.beam(v(p.0, p.1, 0.0), v(p.0, p.1, 0.10), 0.022, 0.022, Vec3::X, 0.0);
    }
    b.with(Mat { emissive: 0.14, ..paint(0xb9cfe4) });
    for (x, w) in [(0.42f32, 0.010f32), (0.465, 0.004)] {
        b.quad(v(x - w, -0.36, 0.105), v(x + w, -0.36, 0.105), v(x + w + 0.12, 0.38, 0.105), v(x - w + 0.12, 0.38, 0.105));
    }
    b.pop();
    b.finish()
}
