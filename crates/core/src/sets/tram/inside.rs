//! The car from inside: honey-coloured wood, brass, a cream ceiling, and everything people have left
//! behind in it. It looks along -Z; the doors are on its right.

use super::super::bills::{self, hang, Card, Hand};
use super::super::block::*;
use crate::math::*;
use crate::mesh::*;
use glam::{Mat4, Quat, Vec2, Vec3};

/// Half its width, and where the windows begin and end.
pub(in crate::sets) const HALF: f32 = 1.25;
const SILL: f32 = 0.88;
const HEAD: f32 = 1.98;
/// The wall behind the driver, the windscreen before him, and the end of the car.
pub(in crate::sets) const FRONT: f32 = -5.6;
pub(in crate::sets) const NOSE: f32 = -7.0;
pub(in crate::sets) const TAIL: f32 = 7.0;
/// Between these two the car can bend.
const JOINT: (f32, f32) = (2.20, 3.25);
/// The middle of each door, and how wide it is.
pub(in crate::sets) const DOORS: [f32; 2] = [-4.75, 4.10];
pub(in crate::sets) const DOOR: f32 = 1.30;
/// Backs of the seats on the left; two benches face each other between one and the next.
pub(in crate::sets) const BACKS: [f32; 5] = [-5.45, -3.60, -1.75, 0.10, 1.95];
/// Windows: middle and width.
pub(in crate::sets) const LEFT: [(f32, f32); 6] = [(-4.525, 1.50), (-2.675, 1.50), (-0.825, 1.50), (1.025, 1.50), (4.35, 1.50), (6.05, 1.35)];
pub(in crate::sets) const RIGHT: [(f32, f32); 4] = [(-3.075, 1.25), (-1.575, 1.25), (1.125, 1.25), (5.85, 1.55)];
/// The panel with the poster on it.
pub(in crate::sets) const POSTER: f32 = -0.225;
/// Lamps along the ceiling, and the two rails the straps hang from.
pub(in crate::sets) const LAMPS: [f32; 6] = [-4.75, -2.70, -0.65, 1.40, 4.10, 6.00];
pub(in crate::sets) const RAIL: (f32, f32) = (0.46, 2.06);

const HONEY: u32 = 0xb57e50;
const DARK: u32 = 0x84492a;
const SAGE: u32 = 0x86a092;
const SLAT: u32 = 0xcf9658;
const IRON: u32 = 0x47736a;
const CREAM: u32 = 0xf4ead2;

fn brass() -> Mat {
    shiny(0xd8a850, 0.30)
}

/// The ceiling from the right wall to the middle.
const COVE: [(f32, f32); 6] = [(1.25, 2.00), (1.205, 2.16), (1.075, 2.295), (0.860, 2.395), (0.520, 2.460), (0.0, 2.485)];

/// Runs over the ceiling from wall to wall: where it is and which way is down from it.
fn over() -> Vec<(Vec2, Vec2)> {
    let mut p: Vec<Vec2> = COVE.iter().map(|q| p2(q.0, q.1)).collect();
    p.extend(COVE.iter().rev().skip(1).map(|q| p2(-q.0, q.1)));
    let n = p.len();
    (0..n).map(|i| {
        let d = (p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)]).normalize();
        (p[i], d.perp())
    }).collect()
}

/// A band of the ceiling between `z0` and `z1`, `down` below the rest of it.
fn arch(b: &mut Builder, z0: f32, z1: f32, down: f32) {
    let path = over();
    let mut last = [0u32; 2];
    let mut along = 0.0;
    for (i, (p, n)) in path.iter().enumerate() {
        if i > 0 {
            along += p.distance(path[i - 1].0);
        }
        let q = *p + *n * down;
        let row = [z0, z1].map(|z| b.vert(v(q.x, q.y, z), n.extend(0.0), p2(along, z)));
        if i > 0 {
            b.quad_idx(last[0], last[1], row[1], row[0]);
        }
        last = row;
    }
}

/// Stands in one of the long walls: x runs along the car to the rear on the right (`s` = 1) and to the
/// front on the left, and z points into the room.
fn at_wall(b: &mut Builder, s: f32) {
    b.at(v(s * HALF, 0.0, 0.0), turn(-s * PI * 0.5));
}

/// Everything that is screwed down.
pub(super) fn car() -> Mesh {
    let mut b = Builder::new();
    floor(&mut b);
    long_wall(&mut b, 1.0);
    long_wall(&mut b, -1.0);
    ceiling(&mut b);
    cabin(&mut b);
    rear(&mut b);
    joint(&mut b);
    poles(&mut b);
    b.finish()
}

fn floor(b: &mut Builder) {
    // Lino under the seats, and in the middle slats that let the wet through.
    b.with(paint(0x82887a));
    b.quad(v(-HALF, 0.0, TAIL), v(HALF, 0.0, TAIL), v(HALF, 0.0, NOSE), v(-HALF, 0.0, NOSE));
    b.with(paint(0x5a4c40)).quad(v(-0.33, 0.004, JOINT.0), v(0.66, 0.004, JOINT.0), v(0.66, 0.004, FRONT), v(-0.33, 0.004, FRONT));
    b.quad(v(-0.33, 0.004, TAIL), v(0.66, 0.004, TAIL), v(0.66, 0.004, JOINT.1), v(-0.33, 0.004, JOINT.1));
    let n = 11;
    for i in 0..n {
        let x = -0.33 + 0.99 * (i as f32 + 0.5) / n as f32;
        // Worn paler where everybody walks.
        let worn = 1.0 + 0.16 * (1.0 - ((x - 0.16) / 0.5).powi(2)).max(0.0);
        b.with(boards(0x8a6c50).tint(worn * [1.0, 0.94, 1.05][i % 3]));
        for (z0, z1) in [(FRONT, JOINT.0), (JOINT.1, TAIL)] {
            b.beam(v(x, 0.009, z0), v(x, 0.009, z1), 0.070, 0.018, Vec3::Y, 0.005);
        }
    }
    b.with(shiny(0xc09a55, 0.42));
    for x in [-0.345f32, 0.675] {
        b.cube(v(x, 0.008, (FRONT + JOINT.0) * 0.5), v(0.012, 0.011, (JOINT.0 - FRONT) * 0.5), 0.0);
        b.cube(v(x, 0.008, (TAIL + JOINT.1) * 0.5), v(0.012, 0.011, (TAIL - JOINT.1) * 0.5), 0.0);
    }
    // Tread plates before the doors.
    for z in DOORS {
        b.with(shiny(0x9aa39f, 0.50)).cube(v(0.98, 0.006, z), v(0.27, 0.008, DOOR * 0.5), 0.0);
        b.with(shiny(0xb9c0bb, 0.45));
        for i in 0..6 {
            for j in 0..13 {
                b.cube(v(0.76 + 0.088 * i as f32, 0.015, z - 0.58 + 0.097 * j as f32), v(0.022, 0.002, 0.006), 0.0);
            }
        }
        b.with(brass()).cube(v(1.235, 0.012, z), v(0.020, 0.014, DOOR * 0.5), 0.0);
    }
    // The heating, which has two settings: off, and August.
    for z in BACKS.into_iter().skip(1) {
        b.with(paint(0x5d7a74)).cube(v(-1.18, 0.12, z), v(0.045, 0.09, 0.34), 0.01);
        b.with(paint(0x46605a));
        for i in 0..9 {
            b.cube(v(-1.13, 0.12, z - 0.28 + 0.07 * i as f32), v(0.004, 0.065, 0.012), 0.0);
        }
    }
}

/// One of the long walls: panels, windows, posts, cards over the windows.
fn long_wall(b: &mut Builder, s: f32) {
    let windows: &[(f32, f32)] = if s > 0.0 { &RIGHT } else { &LEFT };
    at_wall(b, s);
    let hole = |w: &(f32, f32)| Hole::new(s * w.0, SILL, w.1, HEAD - SILL);
    let mut holes: Vec<Hole> = windows.iter().map(hole).collect();
    if s > 0.0 {
        holes.extend(DOORS.map(|z| Hole::new(z, 0.0, DOOR, 2.06)));
    }
    for (a, c) in [(NOSE, JOINT.0), (JOINT.1, TAIL)] {
        let (x0, x1) = ((s * a).min(s * c), (s * a).max(s * c));
        let here: Vec<Hole> = holes.iter().filter(|h| h.x > x0 && h.x < x1).copied().collect();
        b.with(varnish(HONEY));
        pierced(b, (x0, x1), (0.0, 2.02), 0.0, &here, 1.0);
        // A skirting board, a rail under the windows, a cornice.
        for q in span(x0, x1, &here, 0.05) {
            b.with(varnish(DARK)).cube(v((q.0 + q.1) * 0.5, 0.07, 0.008), v((q.1 - q.0) * 0.5, 0.07, 0.014), 0.0);
        }
        for q in span(x0, x1, &here, 0.70) {
            let (m, l) = ((q.0 + q.1) * 0.5, (q.1 - q.0) * 0.5);
            b.with(varnish(DARK)).cube(v(m, SILL - 0.045, 0.012), v(l, 0.040, 0.022), 0.006);
            let n = (l * 2.0 / 0.62).round().max(1.0) as i32;
            for i in 0..n {
                let c = lerp(q.0, q.1, (i as f32 + 0.5) / n as f32);
                let w = l / n as f32 - 0.045;
                // Sage, because somebody had the paint left over from the outside, and thinned it.
                b.with(paint(SAGE)).cube(v(c, 0.475, 0.004), v(w, 0.285, 0.010), 0.008);
                b.with(paint(SAGE).tint(0.80));
                bills::stroke(b, &[p2(c - w + 0.03, 0.22), p2(c + w - 0.03, 0.22), p2(c + w - 0.03, 0.73), p2(c - w + 0.03, 0.73), p2(c - w + 0.03, 0.22)], 0.005, 0.0155);
            }
        }
        b.with(varnish(DARK)).cube(v((x0 + x1) * 0.5, 2.015, 0.016), v((x1 - x0) * 0.5, 0.026, 0.026), 0.006);
    }
    for h in &holes {
        let door = h.y < 0.1;
        b.with(varnish(DARK));
        reveal(b, h, 0.0, 0.10);
        // A casing with round edges.
        for e in [h.left() - 0.022, h.right() + 0.022] {
            b.cube(v(e, h.y + h.h * 0.5, 0.012), v(0.026, h.h * 0.5 + 0.02, 0.022), 0.010);
        }
        b.cube(v(h.x, h.top() + 0.004, 0.012), v(h.w * 0.5 + 0.04, 0.022, 0.024), 0.010);
        if door {
            // Somebody has painted the way out.
            b.with(brass());
            for e in [h.left() - 0.11, h.right() + 0.11] {
                b.cylinder(v(e, 0.62, 0.060), v(e, 1.62, 0.060), 0.015, 0.015, 8, true);
                for y in [0.68f32, 1.56] {
                    b.cube(v(e, y, 0.034), v(0.013, 0.020, 0.030), 0.004);
                }
            }
            continue;
        }
        b.cube(v(h.x, SILL + 0.004, 0.030), v(h.w * 0.5 + 0.05, 0.018, 0.045), 0.008);
        // The sash: a frame, and a light on top that opens in summer.
        b.with(varnish(DARK).tint(1.12));
        for e in [h.left() + 0.022, h.right() - 0.022] {
            b.cube(v(e, h.y + h.h * 0.5, -0.050), v(0.022, h.h * 0.5, 0.018), 0.0);
        }
        for (y, t) in [(h.y + 0.030, 0.030f32), (h.top() - 0.020, 0.020), (1.715, 0.020)] {
            b.cube(v(h.x, y, -0.050), v(h.w * 0.5, t, 0.018), 0.0);
        }
        b.with(brass());
        b.cylinder(v(h.left() + 0.03, 1.035, -0.012), v(h.right() - 0.03, 1.035, -0.012), 0.0085, 0.0085, 7, true);
        b.cube(v(h.x, 1.722, -0.026), v(0.035, 0.010, 0.010), 0.004);
        for e in [-1.0f32, 1.0] {
            b.cube(v(h.x + e * h.w * 0.30, 0.945, -0.026), v(0.022, 0.012, 0.010), 0.004);
        }
    }
    b.pop();
    posts(b, s, windows);
    cards(b, s);
}

/// The pieces of a line from `x0` to `x1` at height `y` that no hole interrupts.
pub(super) fn span(x0: f32, x1: f32, holes: &[Hole], y: f32) -> Vec<(f32, f32)> {
    let mut cuts: Vec<(f32, f32)> = holes.iter().filter(|h| h.y < y && h.top() > y).map(|h| (h.left() - 0.05, h.right() + 0.05)).collect();
    cuts.sort_by(|a, c| a.0.total_cmp(&c.0));
    let mut out = vec![];
    let mut at = x0;
    for (l, r) in cuts {
        if l > at + 0.02 {
            out.push((at, l));
        }
        at = r;
    }
    if at < x1 - 0.02 {
        out.push((at, x1));
    }
    out
}

/// What is on the wood between two windows: a hook, the number of a seat, a button one may press.
fn posts(b: &mut Builder, s: f32, windows: &[(f32, f32)]) {
    at_wall(b, s);
    let mut n = if s > 0.0 { 21 } else { 1 };
    for w in windows.windows(2) {
        let (a, c) = (w[0].0 + w[0].1 * 0.5, w[1].0 - w[1].1 * 0.5);
        if a < JOINT.0 && c > JOINT.1 || c - a > 0.6 {
            continue;
        }
        let x = s * (a + c) * 0.5;
        // An inlay of pale wood runs up the post.
        b.with(varnish(SLAT).tint(1.1)).cube(v(x, 1.42, 0.003), v(0.030, 0.50, 0.004), 0.0);
        b.with(brass());
        b.tube(&[v(x, 1.80, 0.006), v(x, 1.80, 0.055), v(x, 1.825, 0.070)], &[0.008, 0.007, 0.009], 6, 1.0, Vec3::X, true);
        for e in [-1.0f32, 1.0] {
            b.push(Mat4::from_translation(v(x + e * 0.062, 1.135, 0.004)));
            bills::plate(b, &n.to_string(), 0.026);
            b.pop();
            n += 1;
        }
        b.with(brass()).cube(v(x, 1.545, 0.010), v(0.034, 0.040, 0.008), 0.004);
        b.with(paint(bills::STAMP));
        bills::oval(b, p2(x, 1.545), Vec2::splat(0.017), 0.0195);
    }
    b.pop();
}

/// Paid for by the people they praise.
fn cards(b: &mut Builder, s: f32) {
    let list: &[(f32, f32, Card)] = if s > 0.0 {
        &[(-4.75, 1.16, Card::Route), (-3.05, 1.20, Card::Umbrellas), (-1.62, 1.14, Card::Noodles), (-0.20, 1.10, Card::Tea), (1.18, 1.10, Card::Clocks), (4.10, 1.10, Card::Stamps), (5.80, 1.30, Card::Glove)]
    } else {
        &[(-4.60, 1.25, Card::Whistle), (-3.05, 1.20, Card::Stamps), (-1.55, 1.15, Card::Clocks), (-0.05, 1.20, Card::Glove), (1.42, 1.10, Card::Noodles), (4.25, 1.20, Card::Umbrellas), (5.85, 1.30, Card::Tea)]
    };
    let (y, d) = (2.158, HALF - 1.150);
    for &(z, w, card) in list {
        b.at(v(s * (HALF - d), y, z), turn(-s * PI * 0.5) * Quat::from_rotation_x(0.60));
        bills::card(b, card, w);
        b.with(varnish(DARK));
        for e in [-1.0f32, 1.0] {
            b.cube(v(e * (w * 0.5 + 0.012), 0.0, 0.004), v(0.014, bills::CARD * 0.5 + 0.02, 0.010), 0.0);
            b.cube(v(0.0, e * (bills::CARD * 0.5 + 0.010), 0.004), v(w * 0.5 + 0.026, 0.012, 0.010), 0.0);
        }
        b.pop();
    }
}

fn ceiling(b: &mut Builder) {
    for (z0, z1) in [(FRONT, JOINT.0), (JOINT.1, TAIL)] {
        let n = ((z1 - z0) / 1.3f32).round() as i32;
        for i in 0..n {
            b.with(paint(CREAM));
            arch(b, lerp(z0, z1, i as f32 / n as f32), lerp(z0, z1, (i + 1) as f32 / n as f32), 0.0);
        }
        for i in 0..=n {
            let z = lerp(z0, z1, i as f32 / n as f32);
            b.with(varnish(HONEY).tint(1.1));
            arch(b, z - 0.028, z + 0.028, 0.012);
        }
        // Two thin lines of wood along it, and a brass one in the middle.
        for x in [-0.70f32, 0.70] {
            b.with(varnish(DARK)).cube(v(x, 2.425, (z0 + z1) * 0.5), v(0.020, 0.010, (z1 - z0) * 0.5), 0.0);
        }
    }
    for z in LAMPS {
        b.at(v(0.0, 2.485, z), Quat::from_rotation_x(PI));
        b.with(brass()).lathe(&[(0.150, 0.0), (0.155, 0.018), (0.120, 0.030), (0.0, 0.030)], 20, false);
        b.pop();
    }
    // The cord, from hand to hand to the bell over the driver's door.
    b.with(paint(0xb35a3a));
    let mut pts = vec![];
    for i in 0..=40 {
        let t = i as f32 / 40.0;
        pts.push(v(0.16, 2.345 - 0.028 * (t * 10.0 * PI).sin().abs(), lerp(FRONT + 0.05, TAIL - 0.25, t)));
    }
    b.tube(&pts, &[0.0052; 41], 5, 1.0, Vec3::Y, false);
    b.with(varnish(DARK));
    for i in 0..=10 {
        let z = lerp(FRONT + 0.05, TAIL - 0.25, i as f32 / 10.0);
        b.tube(&[v(0.16, 2.48, z), v(0.16, 2.350, z)], &[0.006; 2], 5, 1.0, Vec3::X, false);
    }
    // Rails for the straps.
    b.with(brass());
    for x in [-RAIL.0, RAIL.0] {
        for (z0, z1) in [(FRONT + 0.02, JOINT.0 - 0.12), (JOINT.1 + 0.12, TAIL - 0.02)] {
            b.cylinder(v(x, RAIL.1, z0), v(x, RAIL.1, z1), 0.0145, 0.0145, 9, true);
            let n = ((z1 - z0) / 1.5f32).round() as i32;
            for i in 0..=n {
                let z = lerp(z0 + 0.12, z1 - 0.12, i as f32 / n as f32);
                b.tube(&[v(x, RAIL.1, z), v(x, 2.25, z), v(x * 1.05, 2.47, z)], &[0.0095; 3], 6, 1.0, Vec3::Z, false);
                b.blob(1, |d| v(x, RAIL.1, z) + d * 0.023);
            }
        }
    }
}

/// The wall behind the driver, his door, and what little one sees of him.
fn cabin(b: &mut Builder) {
    let door = Hole::new(0.42, 0.0, 0.74, 1.98);
    let pane = Hole::new(-0.56, 1.02, 0.98, 0.86);
    b.push(Mat4::from_translation(v(0.0, 0.0, FRONT)));
    b.with(varnish(HONEY));
    pierced(b, (-HALF, HALF), (0.0, 2.02), 0.0, &[door, pane], 1.0);
    // Up under the arch of the ceiling.
    let top: Vec<Vec2> = over().iter().map(|q| q.0).collect();
    let mid = p2(0.0, 2.02);
    for q in top.windows(2) {
        b.with(varnish(HONEY));
        let c = [mid, q[0], q[1]].map(|q| b.vert(q.extend(0.0), Vec3::Z, q));
        b.tri(c[0], c[1], c[2]);
    }
    b.with(varnish(DARK));
    b.cube(v(0.0, 2.03, 0.010), v(HALF, 0.030, 0.024), 0.008);
    b.cube(v(-0.56, 0.93, 0.010), v(0.60, 0.030, 0.022), 0.008);
    for h in [&door, &pane] {
        reveal(b, h, 0.0, 0.07);
        for e in [h.left() - 0.022, h.right() + 0.022] {
            b.cube(v(e, h.y + h.h * 0.5, 0.010), v(0.026, h.h * 0.5 + 0.02, 0.020), 0.008);
        }
        b.cube(v(h.x, h.top() + 0.010, 0.010), v(h.w * 0.5 + 0.04, 0.026, 0.022), 0.008);
    }
    b.with(varnish(HONEY).tint(1.16)).cube(v(-0.56, 0.50, 0.004), v(0.50, 0.34, 0.010), 0.008);
    // The door, which is closed.
    let light = Hole::new(0.42, 1.12, 0.48, 0.70);
    b.with(varnish(HONEY).tint(1.08));
    pierced(b, (door.left(), door.right()), (0.0, door.h), -0.020, &[light], 1.0);
    b.with(varnish(DARK));
    reveal(b, &light, -0.020, 0.03);
    b.with(varnish(HONEY).tint(0.90)).cube(v(0.42, 0.56, -0.016), v(0.26, 0.42, 0.010), 0.008);
    b.with(brass());
    b.at(v(0.12, 1.00, -0.02), Quat::from_rotation_x(PI * 0.5));
    b.lathe(&[(0.012, 0.0), (0.014, 0.030), (0.030, 0.036), (0.032, 0.056), (0.0, 0.066)], 9, false);
    b.pop();
    // His curtain is half drawn. He says the light distracts him; it is us.
    b.with(paint(0x55796e));
    let folds = |b: &mut Builder, x0: f32, x1: f32, y0: f32, y1: f32, z: f32| {
        let n = ((x1 - x0) / 0.035).round() as i32;
        for i in 0..n {
            let (a, c) = (lerp(x0, x1, i as f32 / n as f32), lerp(x0, x1, (i + 1) as f32 / n as f32));
            let (p, q) = if i % 2 == 0 { (z, z + 0.016) } else { (z + 0.016, z) };
            b.quad(v(a, y0, p), v(c, y0, q), v(c, y1, q), v(a, y1, p));
        }
    };
    folds(b, 0.18, 0.66, 1.42, 1.80, -0.052);
    folds(b, -1.05, -0.72, 1.04, 1.86, -0.055);
    b.push(Mat4::from_translation(v(0.42, 1.045, -0.018)));
    bills::notice(b, &["PLEASE DO NOT TALK TO THE DRIVER", "HE IS COUNTING"], 0.0165, 0xefe6d2, 0x2f4a5c);
    b.pop();
    b.push(Mat4::from_translation(v(-0.56, 2.20, 0.004)));
    b.with(paint(0x2f4a5c));
    bills::oval(b, Vec2::ZERO, p2(0.165, 0.078), 0.0);
    b.with(paint(0xefe6d2));
    bills::oval(b, Vec2::ZERO, p2(0.150, 0.065), 0.0010);
    b.with(paint(0x2f4a5c));
    Hand::sign(0.078).write(b, "1409", Vec2::ZERO, 0.0022);
    b.pop();
    // The bell.
    b.at(v(0.16, 2.235, 0.075), Quat::IDENTITY);
    b.with(brass());
    b.spun(&[(0.078, -0.062), (0.074, -0.050), (0.052, -0.018), (0.030, 0.012), (0.012, 0.022), (0.0, 0.024)], 16);
    b.lathe(&[(0.0, -0.075), (0.013, -0.072), (0.014, -0.050), (0.0, -0.040)], 8, false);
    b.tube(&[v(0.0, 0.02, 0.0), v(0.0, 0.06, -0.01), v(0.0, 0.07, -0.075)], &[0.009; 3], 6, 1.0, Vec3::X, true);
    b.pop();
    b.pop();
    // His place: a desk with two brass handles, a windscreen, and he.
    b.with(varnish(HONEY).tint(0.72));
    let screen = Hole::new(0.0, 0.96, 2.10, 1.00);
    b.push(Mat4::from_translation(v(0.0, 0.0, NOSE)));
    pierced(b, (-HALF, HALF), (0.0, 2.50), 0.0, &[screen], 1.0);
    b.with(varnish(DARK));
    reveal(b, &screen, 0.0, 0.08);
    b.cube(v(0.0, 1.46, -0.04), v(0.030, 0.50, 0.025), 0.0);
    b.with(paint(0x5d7a74)).cube(v(0.0, 0.84, 0.18), v(0.98, 0.05, 0.18), 0.02);
    b.with(brass());
    for x in [-0.34f32, 0.38] {
        b.cylinder(v(x, 0.88, 0.20), v(x, 0.98, 0.20), 0.050, 0.044, 12, true);
        b.tube(&[v(x, 0.99, 0.20), v(x + 0.10, 1.0, 0.24), v(x + 0.13, 1.06, 0.25)], &[0.013, 0.012, 0.016], 7, 1.0, Vec3::Y, true);
    }
    b.pop();
    b.with(paint(CREAM).tint(0.80));
    b.quad(v(-HALF, 2.45, FRONT), v(HALF, 2.45, FRONT), v(HALF, 2.45, NOSE), v(-HALF, 2.45, NOSE));
    let at = v(0.02, 0.0, FRONT - 0.62);
    b.with(paint(0x35505f)).blob(2, |d| at + v(0.0, 1.08, 0.0) + d * v(0.215, 0.34, 0.135));
    b.with(paint(0xdca988)).blob(2, |d| at + v(0.0, 1.55, -0.02) + d * v(0.090, 0.115, 0.095));
    b.with(paint(0x8a8078)).blob(2, |d| at + v(0.0, 1.565, 0.012) + d * v(0.098, 0.090, 0.092));
    b.with(paint(0x35505f));
    b.push(Mat4::from_translation(at + v(0.0, 1.615, -0.005)));
    b.lathe(&[(0.0, 0.0), (0.104, 0.0), (0.108, 0.035), (0.132, 0.062), (0.0, 0.082)], 14, false);
    b.pop();
}

/// The far end: a window on where one has come from, and a brake nobody has needed since 1961.
fn rear(b: &mut Builder) {
    let pane = Hole::new(0.0, 0.94, 1.94, 1.02);
    b.at(v(0.0, 0.0, TAIL), turn(PI));
    b.with(varnish(HONEY));
    pierced(b, (-HALF, HALF), (0.0, 2.02), 0.0, &[pane], 1.0);
    let top: Vec<Vec2> = over().iter().map(|q| q.0).collect();
    for q in top.windows(2) {
        let c = [p2(0.0, 2.02), q[0], q[1]].map(|q| b.vert(q.extend(0.0), Vec3::Z, q));
        b.tri(c[0], c[1], c[2]);
    }
    b.with(varnish(DARK));
    reveal(b, &pane, 0.0, 0.08);
    b.cube(v(0.0, 2.03, 0.010), v(HALF, 0.030, 0.024), 0.008);
    b.cube(v(0.0, 0.92, 0.030), v(1.02, 0.020, 0.045), 0.008);
    for e in [-1.0f32, 1.0] {
        b.cube(v(e * 0.995, 1.45, 0.010), v(0.028, 0.53, 0.020), 0.008);
    }
    b.cube(v(0.0, 1.45, -0.04), v(0.028, 0.51, 0.022), 0.0);
    for i in 0..3 {
        b.with(varnish(HONEY).tint(1.16)).cube(v(-0.80 + 0.80 * i as f32, 0.48, 0.004), v(0.34, 0.32, 0.010), 0.008);
    }
    b.push(Mat4::from_translation(v(0.0, 2.235, 0.006)));
    bills::notice(b, &["THIS TRAM HAS BEEN EVERYWHERE YOU HAVE JUST BEEN"], 0.030, 0xefe6d2, 0x2f4a5c);
    b.pop();
    // The brake: a column with a wheel on it.
    b.push(Mat4::from_translation(v(0.86, 0.0, 0.30)));
    b.with(paint(IRON)).lathe(&[(0.0, 0.0), (0.090, 0.0), (0.085, 0.03), (0.036, 0.09), (0.030, 0.86), (0.045, 0.90), (0.0, 0.93)], 12, false);
    b.with(brass());
    let ring: Vec<Vec3> = (0..=20).map(|i| i as f32 / 20.0 * TAU).map(|a| v(a.cos() * 0.185, 0.965, a.sin() * 0.185)).collect();
    b.tube(&ring, &[0.0135; 21], 7, 1.0, Vec3::Y, false);
    for i in 0..4 {
        let a = i as f32 * PI * 0.5 + 0.4;
        b.tube(&[v(0.0, 0.935, 0.0), v(a.cos() * 0.18, 0.963, a.sin() * 0.18)], &[0.011, 0.009], 6, 1.0, Vec3::Y, false);
    }
    b.blob(1, |d| v(0.0, 0.945, 0.0) + d * 0.030);
    b.tube(&[v(0.185, 0.965, 0.0), v(0.185, 1.05, 0.0)], &[0.013, 0.017], 7, 1.0, Vec3::X, true);
    b.pop();
    b.pop();
}

/// Where the car bends: a hoop at each end, folds of canvas between them, and a round plate in the floor.
fn joint(b: &mut Builder) {
    let (z0, z1) = JOINT;
    let outline = |out: f32| -> Vec<(Vec2, Vec2)> {
        let mut p = vec![(p2(HALF, 0.0), p2(-1.0, 0.0)), (p2(HALF, 1.0), p2(-1.0, 0.0))];
        p.extend(over());
        p.extend([(p2(-HALF, 1.0), p2(1.0, 0.0)), (p2(-HALF, 0.0), p2(1.0, 0.0))]);
        p.into_iter().map(|(q, n)| (q - n * out, n)).collect()
    };
    // Folds: the canvas goes out and in again.
    let n = 9;
    let depth = 0.075;
    for i in 0..n {
        for (t0, t1, o0, o1, k) in [(0.0f32, 0.5f32, 0.0f32, depth, 1.0f32), (0.5, 1.0, depth, 0.0, 0.72)] {
            b.with(paint(0x5f7d80).tint(k));
            let z = |t: f32| lerp(z0 + 0.06, z1 - 0.06, (i as f32 + t) / n as f32);
            let (a, c) = (outline(o0), outline(o1));
            for j in 0..a.len() - 1 {
                b.quad(a[j].0.extend(z(t0)), a[j + 1].0.extend(z(t0)), c[j + 1].0.extend(z(t1)), c[j].0.extend(z(t1)));
            }
        }
    }
    // The hoops: panels that leave a way 1.44 m wide.
    for (z, e) in [(z0, 1.0f32), (z1, -1.0)] {
        b.at(v(0.0, 0.0, z), turn(if e > 0.0 { PI } else { 0.0 }));
        for front in [false, true] {
            // Both faces of it, back to back.
            b.at(v(0.0, 0.0, if front { 0.035 } else { -0.035 }), turn(if front { 0.0 } else { PI }));
            let way = Hole { arch: 0.42, ..Hole::new(0.0, 0.0, 1.50, 2.12) };
            b.with(varnish(HONEY));
            pierced(b, (-HALF, HALF), (0.0, 2.02), 0.0, &[Hole { h: 2.02, arch: 0.0, ..way }], 1.0);
            let head: Vec<Vec2> = (0..=10).map(|i| PI * (1.0 - i as f32 / 10.0)).map(|a| p2(a.cos() * 0.75, 1.72 + 0.42 * a.sin())).collect();
            // Between the round head of the way and the ceiling.
            let roof: Vec<Vec2> = (0..=10).map(|i| -1.0 + i as f32 / 5.0).map(|t| p2(t * HALF, sky(t * HALF))).collect();
            for i in 0..10 {
                let q = [head[i], head[i + 1], roof[i + 1], roof[i]].map(|q| b.vert(q.extend(0.0), Vec3::Z, q));
                b.quad_idx(q[0], q[1], q[2], q[3]);
            }
            for s in [-1.0f32, 1.0] {
                let q = if s > 0.0 { [p2(0.75, 1.72), p2(HALF, 1.72), p2(HALF, 2.02)] } else { [p2(-HALF, 1.72), p2(-0.75, 1.72), p2(-HALF, 2.02)] };
                let c = q.map(|q| b.vert(q.extend(0.0), Vec3::Z, q));
                b.tri(c[0], c[1], c[2]);
                b.with(varnish(HONEY).tint(1.16)).cube(v(s * 1.0, 0.48, 0.003), v(0.17, 0.32, 0.009), 0.007);
                b.cube(v(s * 1.0, 1.30, 0.003), v(0.17, 0.36, 0.009), 0.007);
                b.with(varnish(HONEY));
            }
            b.pop();
        }
        // The way through: a moulding all round, and something to hold.
        b.with(varnish(DARK));
        let mut rim = vec![v(-0.75, 0.0, 0.0), v(-0.75, 0.9, 0.0)];
        rim.extend((0..=12).map(|i| PI * (1.0 - i as f32 / 12.0)).map(|a| v(a.cos() * 0.75, 1.72 + 0.42 * a.sin(), 0.0)));
        rim.extend([v(0.75, 0.9, 0.0), v(0.75, 0.0, 0.0)]);
        for q in rim.windows(2) {
            b.beam(q[0], q[1], 0.045, 0.095, Vec3::Z, 0.0);
        }
        b.with(brass());
        for s in [-1.0f32, 1.0] {
            b.tube(&[v(s * 0.83, 0.86, 0.04), v(s * 0.83, 0.88, 0.085), v(s * 0.83, 1.62, 0.085), v(s * 0.83, 1.64, 0.04)], &[0.013; 4], 7, 1.0, Vec3::X, true);
        }
        b.pop();
    }
    // The plate it turns on.
    let c = (z0 + z1) * 0.5;
    b.push(Mat4::from_translation(v(0.0, 0.0, c)));
    b.with(shiny(0x9aa39f, 0.48)).lathe(&[(0.72, 0.004), (0.70, 0.016), (0.0, 0.016)], 30, true);
    b.with(brass()).lathe(&[(0.735, 0.004), (0.730, 0.020), (0.700, 0.020), (0.695, 0.010)], 30, true);
    b.with(shiny(0xb9c0bb, 0.42));
    for r in [0.18f32, 0.36, 0.54] {
        b.lathe(&[(r + 0.012, 0.016), (r + 0.010, 0.020), (r - 0.010, 0.020), (r - 0.012, 0.016)], 26, true);
    }
    b.pop();
    b.at(v(0.0, 2.245, z0 - 0.042), turn(PI));
    bills::notice(b, &["MIND THE MIDDLE"], 0.050, 0xefe6d2, 0x2f4a5c);
    b.pop();
}

/// How high the ceiling is at `x`.
fn sky(x: f32) -> f32 {
    let x = x.abs();
    let i = COVE.windows(2).position(|w| x <= w[0].0 && x >= w[1].0).unwrap_or(COVE.len() - 2);
    let (p, q) = (COVE[i], COVE[i + 1]);
    lerp(p.1, q.1, saturate((p.0 - x) / (p.0 - q.0).max(1e-4)))
}

fn poles(b: &mut Builder) {
    let pole = |b: &mut Builder, x: f32, z: f32, top: f32| {
        b.with(brass()).cylinder(v(x, 0.0, z), v(x, top, z), 0.0165, 0.0165, 10, false);
        for y in [0.02f32, 1.02] {
            b.push(Mat4::from_translation(v(x, y, z)));
            b.lathe(&[(0.0165, -0.02), (0.027, -0.012), (0.027, 0.012), (0.0165, 0.02)], 10, false);
            b.pop();
        }
    };
    for z in [BACKS[1], BACKS[3]] {
        pole(b, -RAIL.0 + 0.10, z, RAIL.1 + 0.02);
    }
    for (x, z) in [(RAIL.0, DOORS[0] + 0.78), (RAIL.0, DOORS[0] - 0.62), (RAIL.0, DOORS[1] + 0.72), (0.0, DOORS[1] - 0.1)] {
        pole(b, x, z, if x == 0.0 { 2.48 } else { RAIL.1 });
    }
}

/// A seat for two of slats on an iron frame, looking along -Z. The foot of its back is at the origin,
/// the seat is 0.46 high and its middle 0.29 before the back.
pub(super) fn seat() -> Mesh {
    let mut b = Builder::new();
    let w = 0.42;
    // Slats: they dip in the middle and roll over at the knee.
    let line = [(-0.095f32, 0.452f32), (-0.160, 0.444), (-0.225, 0.442), (-0.290, 0.446), (-0.355, 0.455), (-0.420, 0.461), (-0.478, 0.452)];
    for (i, (z, y)) in line.into_iter().enumerate() {
        b.with(varnish(SLAT).tint([1.0, 0.93, 1.05][i % 3]));
        b.beam(v(-w, y, z), v(w, y, z), 0.054, 0.020, Vec3::Y, 0.007);
    }
    for (i, t) in [0.0f32, 0.165, 0.33, 0.495, 0.66, 0.825, 1.0].into_iter().enumerate() {
        b.with(varnish(SLAT).tint([1.04, 0.95, 1.0][i % 3]));
        let c = v(0.0, lerp(0.530, 0.925, t), lerp(-0.080, -0.030, t) - 0.020 * (t * PI).sin());
        b.at(c, Quat::from_rotation_x(0.12));
        b.beam(v(-w, 0.0, 0.0), v(w, 0.0, 0.0), 0.016, 0.056, Vec3::Y, 0.006);
        b.pop();
    }
    b.with(varnish(DARK));
    b.beam(v(-w - 0.01, 0.972, -0.018), v(w + 0.01, 0.972, -0.018), 0.050, 0.034, Vec3::Y, 0.013);
    // The frame.
    b.with(paint(IRON));
    for s in [-1.0f32, 1.0] {
        let x = s * (w - 0.03);
        b.tube(&[v(x, 0.0, -0.05), v(x, 0.30, -0.085), v(x, 0.44, -0.075), v(x, 0.70, -0.045), v(x, 0.955, -0.012)], &[0.019, 0.016, 0.018, 0.015, 0.013], 7, 1.0, Vec3::X, true);
        b.tube(&[v(x, 0.0, -0.42), v(x, 0.10, -0.375), v(x, 0.30, -0.385), v(x, 0.430, -0.440)], &[0.019, 0.015, 0.015, 0.016], 7, 1.0, Vec3::X, true);
        b.tube(&[v(x, 0.425, -0.085), v(x, 0.415, -0.28), v(x, 0.430, -0.46)], &[0.013; 3], 6, 1.0, Vec3::X, true);
        // A curl, because it was 1911.
        let curl: Vec<Vec3> = (0..=12).map(|i| i as f32 / 12.0).map(|t| (t * 5.2 - 1.0, 0.085 * (1.0 - 0.72 * t))).map(|(a, r)| v(x, 0.255 + a.sin() * r, -0.235 + a.cos() * r)).collect();
        b.tube(&curl, &[0.0085; 13], 5, 1.0, Vec3::X, true);
        for z in [-0.05f32, -0.42] {
            b.cube(v(x, 0.008, z), v(0.034, 0.010, 0.040), 0.0);
        }
    }
    b.finish()
}

/// Something to hold on to at the corner of a seat back, on the side of the aisle.
pub(super) fn grip() -> Mesh {
    let mut b = Builder::new();
    b.with(brass());
    b.tube(&[v(0.0, 0.90, 0.0), v(0.012, 1.02, 0.0), v(-0.010, 1.085, 0.0), v(-0.065, 1.105, 0.0), v(-0.120, 1.080, 0.0), v(-0.135, 1.00, 0.0)], &[0.0125; 6], 8, 1.0, Vec3::Z, true);
    b.finish()
}

/// The bench along the right wall, `len` long, looking along -Z like everything that is sat on.
pub(super) fn bench(len: f32) -> Mesh {
    let mut b = Builder::new();
    let w = len * 0.5;
    let line = [(-0.075f32, 0.452f32), (-0.140, 0.444), (-0.205, 0.442), (-0.270, 0.446), (-0.335, 0.455), (-0.400, 0.461), (-0.456, 0.452)];
    for (i, (z, y)) in line.into_iter().enumerate() {
        b.with(varnish(SLAT).tint([1.0, 0.93, 1.05][i % 3]));
        b.beam(v(-w, y, z), v(w, y, z), 0.054, 0.020, Vec3::Y, 0.007);
    }
    for i in 0..4 {
        b.with(varnish(SLAT).tint([1.04, 0.95, 1.0][i % 3]));
        let t = i as f32 / 3.0;
        b.beam(v(-w, lerp(0.555, 0.795, t), lerp(-0.060, -0.030, t)), v(w, lerp(0.555, 0.795, t), lerp(-0.060, -0.030, t)), 0.016, 0.062, Vec3::Y, 0.006);
    }
    b.with(paint(IRON));
    let n = (len / 1.15).round().max(1.0) as i32;
    for i in 0..=n {
        let x = lerp(-w + 0.04, w - 0.04, i as f32 / n as f32);
        b.tube(&[v(x, 0.0, -0.36), v(x, 0.12, -0.32), v(x, 0.30, -0.34), v(x, 0.430, -0.42)], &[0.019, 0.015, 0.015, 0.016], 7, 1.0, Vec3::X, true);
        b.tube(&[v(x, 0.425, -0.03), v(x, 0.415, -0.25), v(x, 0.430, -0.44)], &[0.013; 3], 6, 1.0, Vec3::X, true);
        b.cube(v(x, 0.008, -0.36), v(0.034, 0.010, 0.040), 0.0);
    }
    // Arms at both ends.
    for s in [-1.0f32, 1.0] {
        let x = s * (w + 0.018);
        b.with(brass());
        b.tube(&[v(x, 0.45, -0.44), v(x, 0.60, -0.44), v(x, 0.68, -0.37), v(x, 0.68, -0.08), v(x, 0.70, -0.02)], &[0.0135; 5], 8, 1.0, Vec3::X, true);
    }
    b.finish()
}

/// A strap. It hangs from the rail at the origin.
pub(super) fn strap() -> Mesh {
    let mut b = Builder::new();
    b.with(Mat::hex(0x8a4f2e, layer::LEATHER, 0.7).tint(1.45));
    let ring: Vec<Vec3> = (0..=10).map(|i| i as f32 / 10.0 * PI).map(|a| v(a.cos() * 0.021, a.sin() * 0.021, 0.0)).collect();
    let mut band = vec![v(0.010, -0.205, 0.0), v(0.021, -0.02, 0.0)];
    band.extend(ring);
    band.extend([v(-0.021, -0.02, 0.0), v(-0.010, -0.205, 0.0)]);
    for q in band.windows(2) {
        b.beam(q[0], q[1], 0.032, 0.0045, (q[1] - q[0]).cross(Vec3::Z), 0.0);
    }
    b.with(brass()).cube(v(0.0, -0.060, 0.0), v(0.022, 0.010, 0.019), 0.004);
    b.with(paint(0xefe0bd));
    let hand: Vec<Vec3> = [(0.0f32, -0.200f32), (0.030, -0.212), (0.062, -0.285), (0.055, -0.312), (0.0, -0.318), (-0.055, -0.312), (-0.062, -0.285), (-0.030, -0.212), (0.0, -0.200)].iter().map(|q| v(0.0, q.1, q.0)).collect();
    b.tube(&hand, &[0.0095; 9], 7, 1.0, Vec3::X, false);
    b.finish()
}

/// One bowl of milk glass under the ceiling; the game says how brightly it burns.
pub(super) fn bowl() -> Mesh {
    let mut b = Builder::new();
    b.at(Vec3::ZERO, Quat::from_rotation_x(PI));
    b.with(glow(0xffe3b4, 1.0));
    b.lathe(&[(0.128, 0.022), (0.134, 0.045), (0.120, 0.085), (0.080, 0.118), (0.0, 0.132)], 20, false);
    b.with(brass()).lathe(&[(0.138, 0.018), (0.142, 0.030), (0.130, 0.040)], 20, false);
    b.with(brass()).lathe(&[(0.012, 0.128), (0.014, 0.140), (0.0, 0.150)], 8, false);
    b.pop();
    b.finish()
}

/// One leaf of the folding doors, hinged along Y at the origin and reaching to +X, seen from +Z and -Z.
pub(super) fn leaf() -> Mesh {
    let mut b = Builder::new();
    let (w, h) = (DOOR * 0.25, 2.04);
    let pane = Hole::new(w * 0.5, 0.86, w - 0.11, 1.02);
    for front in [true, false] {
        b.at(v(if front { 0.0 } else { w }, 0.01, if front { 0.016 } else { -0.016 }), turn(if front { 0.0 } else { PI }));
        b.with(varnish(HONEY).tint(1.05));
        pierced(&mut b, (0.004, w - 0.004), (0.0, h), 0.0, &[pane], 1.0);
        b.with(varnish(DARK));
        reveal(&mut b, &pane, 0.0, 0.016);
        b.with(varnish(HONEY).tint(0.88)).cube(v(w * 0.5, 0.45, 0.002), v(w * 0.5 - 0.055, 0.32, 0.006), 0.005);
        b.pop();
    }
    b.with(varnish(DARK));
    for (x, half) in [(0.002f32, v(0.002, h * 0.5, 0.016)), (w - 0.002, v(0.002, h * 0.5, 0.016))] {
        b.cube(v(x, h * 0.5 + 0.01, 0.0), half, 0.0);
    }
    b.with(brass()).cylinder(v(0.035, 1.12, 0.030), v(w - 0.035, 1.12, 0.030), 0.0085, 0.0085, 7, true);
    b.finish()
}

/// The poster in its frame of dark wood, for the panel between two windows.
fn poster(b: &mut Builder) {
    let (w, h) = (0.76, 1.04);
    bills::breach(b, w, h, 0.0);
    b.with(varnish(DARK));
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * (w * 0.5 + 0.018), 0.0, 0.010), v(0.022, h * 0.5 + 0.040, 0.018), 0.008);
        b.cube(v(0.0, s * (h * 0.5 + 0.018), 0.010), v(w * 0.5 + 0.040, 0.022, 0.018), 0.008);
    }
}

/// Bills and stickers that are stuck to the car: the poster, and a lamp somebody could not scratch off.
pub(super) fn stuck() -> Mesh {
    let mut b = Builder::new();
    hang(&mut b, v(HALF - 0.004, 1.44, POSTER), -PI * 0.5, 0.0);
    poster(&mut b);
    b.pop();
    hang(&mut b, v(-HALF + 0.004, 1.365, BACKS[2] + 0.02), PI * 0.5, 0.0);
    b.push(Mat4::from_translation(v(0.052, 0.0, 0.0)));
    bills::sticker(&mut b);
    b.pop();
    b.pop();
    b.finish()
}

/// A knitted glove, palm down. The card over the window has been asking for it for weeks.
pub(super) fn glove() -> Mesh {
    let mut b = Builder::new();
    b.with(Mat::hex(0xd99b34, layer::CLOTH, 0.95).tint(1.2));
    b.blob(2, |d| v(0.0, 0.018, 0.0) + d * v(0.046, 0.017, 0.052));
    for (x, z, l) in [(-0.034f32, -0.045f32, 0.062f32), (-0.012, -0.050, 0.078), (0.011, -0.050, 0.074), (0.033, -0.043, 0.055)] {
        b.tube(&[v(x, 0.018, z), v(x * 1.12, 0.022, z - l * 0.55), v(x * 1.25, 0.013, z - l)], &[0.0125, 0.0118, 0.0085], 7, 0.9, Vec3::Y, true);
    }
    b.tube(&[v(0.036, 0.018, 0.012), v(0.066, 0.021, -0.012), v(0.078, 0.013, -0.040)], &[0.0135, 0.0125, 0.009], 7, 0.9, Vec3::Y, true);
    b.with(Mat::hex(0xa8641f, layer::CLOTH, 0.95).tint(1.2));
    b.tube(&[v(0.0, 0.018, 0.044), v(0.0, 0.020, 0.072), v(0.004, 0.017, 0.098)], &[0.036, 0.040, 0.038], 10, 0.42, Vec3::Y, true);
    b.finish()
}

/// A rolled umbrella leaning in a corner, and what has run out of it. The tip stands at the origin.
pub(super) fn umbrella() -> Mesh {
    let mut b = Builder::new();
    b.with(Mat { rough: 0.12, ..paint(0x4c5450) });
    b.push(Mat4::from_translation(v(0.0, 0.020, 0.0)));
    b.push(Mat4::from_scale(v(1.0, 1.0, 1.45)));
    b.disc(0.0, 0.125, 14, true);
    b.pop();
    b.pop();
    b.at(Vec3::ZERO, Quat::from_rotation_z(-0.24) * Quat::from_rotation_x(0.05));
    b.with(paint(0x55796e));
    let n = 8;
    for i in 0..n {
        // Folds, wrapped round the stick.
        let a = i as f32 / n as f32 * TAU;
        let q = |t: f32, r: f32| v((a + t * 1.1).cos() * r, 0.08 + 0.62 * t, (a + t * 1.1).sin() * r);
        b.with(paint(if i % 2 == 0 { 0x55796e } else { 0x3f635a }));
        b.tube(&[q(0.0, 0.006), q(0.35, 0.024), q(0.75, 0.034), q(1.0, 0.028)], &[0.007, 0.017, 0.021, 0.012], 5, 1.0, Vec3::Y, true);
    }
    b.with(paint(0x2f4a44)).lathe(&[(0.040, 0.44), (0.044, 0.45), (0.044, 0.475), (0.040, 0.485)], 10, false);
    b.with(paint(0x8a5a38));
    b.cylinder(Vec3::ZERO, v(0.0, 0.10, 0.0), 0.006, 0.008, 6, true);
    let mut hook = vec![v(0.0, 0.70, 0.0), v(0.0, 0.84, 0.0)];
    hook.extend((0..=8).map(|i| PI - i as f32 / 8.0 * PI).map(|a| v(0.042 + a.cos() * 0.042, 0.84 + a.sin() * 0.045, 0.0)));
    b.tube(&hook, &[0.0115; 11], 7, 1.0, Vec3::Z, true);
    b.pop();
    b.finish()
}

/// Yesterday's paper, folded once and left for somebody. It lies on the origin.
pub(super) fn newspaper() -> Mesh {
    let mut b = Builder::new();
    b.with(paint(0xe9e2d0));
    for i in 0..3 {
        b.at(v(0.0, 0.004 + 0.006 * i as f32, 0.0), turn(0.02 * i as f32));
        b.cube(Vec3::ZERO, v(0.150, 0.0028, 0.105), 0.0);
        b.pop();
    }
    b.at(v(0.0, 0.0205, 0.0), turn(0.04) * Quat::from_rotation_x(-PI * 0.5));
    b.with(paint(0x3d3a3c));
    Hand::sign(0.024).write(&mut b, "THE EVENING CLAUSE", p2(0.0, 0.080), 0.0);
    bills::field(&mut b, (-0.138, 0.138), (0.0605, 0.0618), 0.0);
    Hand::heavy(0.034).fit("STILL NOUGHT OF SIX", 0.27).write(&mut b, "STILL NOUGHT OF SIX", p2(0.0, 0.040), 0.0);
    b.with(paint(0x8f8a88));
    for c in 0..4 {
        for i in 0..11 {
            let x = -0.138 + 0.071 * c as f32;
            let w = if i == 10 { 0.032 } else { 0.060 };
            if c == 1 && i < 7 {
                continue;
            }
            bills::field(&mut b, (x, x + w), (0.014 - 0.0100 * i as f32, 0.0172 - 0.0100 * i as f32), 0.0);
        }
    }
    b.with(paint(0x5a5f78));
    bills::field(&mut b, (-0.067, -0.007), (-0.050, 0.0172), 0.0);
    b.with(paint(0xe8b35c));
    bills::oval(&mut b, p2(-0.037, -0.006), Vec2::splat(0.010), 0.0006);
    b.pop();
    b.finish()
}

/// The outline of somebody at the window, seen in the wet glass: a head, shoulders, no face. It sits
/// like whoever sits on `tram you`, but on the other side of the pane, with its seat at the origin.
pub(super) fn outline() -> Mesh {
    let mut b = Builder::new();
    let shade = Mat { emissive: 0.30, ..paint(0x5f7480) };
    b.with(shade);
    b.blob(3, |d| {
        let chin = smoothstep(0.1, -0.9, d.y);
        v(0.0, 1.245, -0.030) + d * v(0.098 * (1.0 - 0.30 * chin), 0.128, 0.108)
    });
    b.cylinder(v(0.0, 1.02, 0.0), v(0.0, 1.16, -0.015), 0.055, 0.050, 10, false);
    b.blob(3, |d| v(0.0, 0.80, 0.015) + d * v(0.225 * (1.0 - 0.22 * smoothstep(0.2, 1.0, d.y)), 0.30, 0.135));
    for s in [-1.0f32, 1.0] {
        b.tube(&[v(s * 0.185, 0.96, 0.01), v(s * 0.245, 0.74, -0.02), v(s * 0.10, 0.62, -0.27)], &[0.072, 0.060, 0.045], 9, 1.0, Vec3::Z, true);
    }
    b.finish()
}
