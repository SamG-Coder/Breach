//! A whole tram of route 14, the way one sees it from the pavement or from the other tram: a shell of
//! cream and bottle green round the same car one sits in. It looks along -Z, and its floor is at 0.

use super::super::bills::{self, Hand};
use super::super::block::*;
use super::inside::{self, BACKS, DOOR, DOORS, HALF, LEFT, NOSE, RIGHT, TAIL};
use crate::math::*;
use crate::mesh::*;
use glam::{Mat4, Quat, Vec2, Vec3};

/// How far the street lies below the floor.
pub(in crate::sets) const STREET: f32 = -0.80;
/// How high the wire hangs over the rails.
pub(in crate::sets) const WIRE: f32 = 5.1;

const GREEN: u32 = 0x33706a;
const CREAM: u32 = 0xf2e8d0;
const OUT: f32 = HALF + 0.11;

/// The roof from the right edge to the middle.
const ROOF: [(f32, f32); 5] = [(OUT, 2.34), (OUT - 0.06, 2.52), (OUT - 0.34, 2.66), (0.55, 2.74), (0.0, 2.76)];

/// The plan of the nose, from the right side to the left, and of the tail.
const NOSE_PLAN: [(f32, f32); 4] = [(OUT, -6.72), (0.94, -7.36), (-0.94, -7.36), (-OUT, -6.72)];
const TAIL_PLAN: [(f32, f32); 4] = [(-OUT, 6.80), (-0.94, 7.32), (0.94, 7.32), (OUT, 6.80)];

fn brass() -> Mat {
    shiny(0xd8a850, 0.32)
}

/// Everything one can see from inside as well.
fn room(b: &mut Builder) {
    b.mesh.append(&inside::car(), Mat4::IDENTITY);
    b.mesh.append(&inside::stuck(), Mat4::IDENTITY);
    let seat = inside::seat();
    for (at, yaw) in super::seats() {
        b.mesh.append(&seat, Mat4::from_rotation_translation(turn(yaw), at));
    }
    for (at, len) in super::benches() {
        b.mesh.append(&inside::bench(len), Mat4::from_rotation_translation(turn(PI * 0.5), at));
    }
    for z in inside::LAMPS {
        b.mesh.append(&inside::bowl(), Mat4::from_translation(v(0.0, 2.485, z)));
    }
}

/// The tram, without its doors: those are leaves that fold.
pub(in crate::sets) fn whole() -> Mesh {
    let mut b = Builder::new();
    room(&mut b);
    side(&mut b, 1.0);
    side(&mut b, -1.0);
    end(&mut b, &NOSE_PLAN, true);
    end(&mut b, &TAIL_PLAN, false);
    lid(&mut b);
    below(&mut b);
    b.finish()
}

/// One flank. `s` = 1 is the side with the doors.
fn side(b: &mut Builder, s: f32) {
    b.at(v(s * OUT, 0.0, 0.0), turn(s * PI * 0.5));
    let windows: &[(f32, f32)] = if s > 0.0 { &RIGHT } else { &LEFT };
    let mut holes: Vec<Hole> = windows.iter().map(|w| Hole::new(-s * w.0, 0.88, w.1, 1.10)).collect();
    if s > 0.0 {
        holes.extend(DOORS.map(|z| Hole::new(-z, -0.36, DOOR, 2.42)));
    }
    let bend = (2.20, 3.25);
    for (z0, z1) in [(-6.72, bend.0), (bend.1, 6.80)] {
        let (x0, x1) = ((-s * z0).min(-s * z1), (-s * z0).max(-s * z1));
        let here: Vec<Hole> = holes.iter().filter(|h| h.x > x0 && h.x < x1).copied().collect();
        b.with(paint(GREEN));
        pierced(b, (x0, x1), (-0.52, 0.80), 0.0, &here, 1.0);
        b.with(paint(CREAM));
        pierced(b, (x0, x1), (0.80, 2.34), 0.0, &here, 1.0);
        // A line of gold and a dark one, by a hand that did not shake.
        for q in inside::span(x0, x1, &here, 0.74) {
            let (m, l) = ((q.0 + q.1) * 0.5, (q.1 - q.0) * 0.5 + 0.04);
            b.with(paint(0xe0b45a)).cube(v(m, 0.735, 0.002), v(l, 0.011, 0.003), 0.0);
            b.cube(v(m, -0.30, 0.002), v(l, 0.008, 0.003), 0.0);
            b.with(paint(GREEN).tint(1.25)).cube(v(m, 0.815, 0.012), v(l, 0.022, 0.016), 0.0);
        }
        b.with(paint(GREEN).tint(0.75)).cube(v((x0 + x1) * 0.5, -0.53, 0.0), v((x1 - x0) * 0.5, 0.030, 0.020), 0.0);
    }
    for h in &holes {
        b.with(paint(CREAM).tint(0.86));
        reveal(b, h, 0.0, 0.05);
        let t = 0.028;
        for e in [h.left() - t * 0.5, h.right() + t * 0.5] {
            b.cube(v(e, h.y + h.h * 0.5, 0.004), v(t, h.h * 0.5 + 0.01, 0.010), 0.0);
        }
        b.cube(v(h.x, h.top() + t * 0.5, 0.004), v(h.w * 0.5 + t, t, 0.010), 0.0);
        if h.y < 0.0 {
            // Steps, and something to pull oneself up by.
            for (y, d) in [(-0.36f32, 0.02f32), (-0.04, -0.09)] {
                b.with(shiny(0x9aa39f, 0.5)).cube(v(h.x, y, d), v(h.w * 0.5, 0.018, 0.12), 0.0);
            }
            b.with(brass());
            for e in [h.left() - 0.07, h.right() + 0.07] {
                b.cylinder(v(e, 0.55, 0.050), v(e, 1.55, 0.050), 0.0135, 0.0135, 7, true);
            }
        }
    }
    // Its number, its route, and the arms of the city: a lantern over water.
    b.with(paint(0xe0b45a));
    let mid = if s > 0.0 { 1.10 } else { -1.75 };
    Hand::sign(0.17).write(b, "1409", p2(mid - s * 2.6, 0.22), 0.003);
    b.push(Mat4::from_translation(v(mid, 0.24, 0.003)));
    arms(b, 0.24);
    b.pop();
    b.pop();
}

/// A lantern over water, `r` high.
pub(in crate::sets) fn arms(b: &mut Builder, r: f32) {
    let m = b.mat;
    for k in 0..2 {
        let y = -r * (0.52 + 0.22 * k as f32);
        let wave: Vec<Vec2> = (0..=8).map(|i| p2((i as f32 / 8.0 - 0.5) * r * (1.6 - 0.4 * k as f32), y + if i % 2 == 0 { 0.0 } else { r * 0.10 })).collect();
        bills::stroke(b, &wave, r * 0.035, 0.0);
    }
    bills::field(b, (-r * 0.22, r * 0.22), (-r * 0.34, -r * 0.27), 0.0);
    bills::patch(b, &[p2(-r * 0.30, r * 0.44), p2(r * 0.30, r * 0.44), p2(0.0, r * 0.74)], 0.0);
    for x in [-0.21f32, 0.21] {
        bills::field(b, (r * x - r * 0.03, r * x + r * 0.03), (-r * 0.27, r * 0.44), 0.0);
    }
    b.with(glow(bills::AMBER, 0.7));
    bills::patch(b, &[p2(-r * 0.09, -r * 0.16), p2(r * 0.09, -r * 0.16), p2(r * 0.10, r * 0.08), p2(0.0, r * 0.30), p2(-r * 0.10, r * 0.08)], 0.0);
    b.with(m);
}

/// One end: three flat faces, a window in each, a lamp, and where it goes.
fn end(b: &mut Builder, plan: &[(f32, f32); 4], front: bool) {
    for i in 0..3 {
        let (p, q) = (v(plan[i].0, 0.0, plan[i].1), v(plan[i + 1].0, 0.0, plan[i + 1].1));
        let d = q - p;
        let w = d.length() * 0.5;
        // Local x runs from `p` to `q`, and z out of the tram.
        b.at((p + q) * 0.5, turn((-d.z).atan2(d.x)));
        let mid = i == 1;
        let hole = Hole::new(0.0, 0.96, if mid { 1.62 } else { w * 2.0 - 0.18 }, 1.00);
        b.with(paint(GREEN));
        pierced(b, (-w, w), (-0.52, 0.80), 0.0, &[], 1.0);
        b.with(paint(CREAM));
        pierced(b, (-w, w), (0.80, 2.42), 0.0, &[hole], 1.0);
        b.with(paint(CREAM).tint(0.86));
        reveal(b, &hole, 0.0, 0.05);
        for e in [hole.left() - 0.014, hole.right() + 0.014] {
            b.cube(v(e, hole.y + hole.h * 0.5, 0.004), v(0.028, hole.h * 0.5 + 0.02, 0.010), 0.0);
        }
        b.with(paint(0xe0b45a)).cube(v(0.0, 0.735, 0.002), v(w, 0.011, 0.003), 0.0);
        b.with(paint(GREEN).tint(1.25)).cube(v(0.0, 0.815, 0.012), v(w, 0.022, 0.016), 0.0);
        if mid {
            b.with(paint(CREAM).tint(0.86)).cube(v(0.0, 1.46, -0.02), v(0.024, 0.50, 0.018), 0.0);
            // The lamp: one, in the middle, like a miner's.
            b.at(v(0.0, 0.30, 0.0), Quat::from_rotation_x(PI * 0.5));
            if front {
                b.with(brass()).lathe(&[(0.150, 0.0), (0.158, 0.060), (0.140, 0.085), (0.122, 0.070)], 20, false);
                b.with(lamp(0xfff2cc, 9.0)).lathe(&[(0.128, 0.060), (0.070, 0.085), (0.0, 0.092)], 18, false);
            } else {
                b.with(brass()).lathe(&[(0.082, 0.0), (0.086, 0.040), (0.066, 0.052)], 14, false);
                b.with(glow(0xe2452e, 1.6)).lathe(&[(0.070, 0.036), (0.040, 0.056), (0.0, 0.060)], 14, false);
            }
            b.pop();
            b.with(paint(0xe0b45a));
            for x in [-0.56f32, 0.56] {
                Hand::sign(0.145).write(b, "1409", p2(x, 0.24), 0.003);
            }
            // Bumper and hook.
            b.with(shiny(0x9aa39f, 0.45)).cube(v(0.0, -0.36, 0.06), v(w + 0.12, 0.070, 0.075), 0.02);
            b.with(paint(0x55605f)).cube(v(0.0, -0.36, 0.17), v(0.055, 0.045, 0.080), 0.01);
            // Where it goes, in a box with a light in it.
            b.with(paint(GREEN).tint(0.85)).cube(v(0.0, 2.56, -0.04), v(0.66, 0.155, 0.10), 0.02);
            b.with(lamp(0xffefc9, 1.9));
            bills::field(b, (-0.62, 0.62), (2.440, 2.680), 0.062);
            b.with(paint(0x2b3133));
            Hand::heavy(0.175).write(b, "14", p2(-0.46, 2.56), 0.064);
            let to = if front { "HARBOUR" } else { "ORCHARD END" };
            Hand::sign(0.120).fit(to, 0.80).write(b, to, p2(0.14, 2.56), 0.064);
        } else {
            b.with(glass(None));
            bills::field(b, (hole.left(), hole.right()), (hole.y, hole.top()), -0.045);
        }
        b.pop();
    }
}

fn lid(b: &mut Builder) {
    let mut line: Vec<Vec2> = ROOF.iter().map(|q| p2(q.0, q.1)).collect();
    line.extend(ROOF.iter().rev().skip(1).map(|q| p2(-q.0, q.1)));
    let (z0, z1) = (-6.95, 7.00);
    b.with(paint(0x9fb0a8));
    for q in line.windows(2) {
        let (a, c) = (q[0], q[1]);
        let n = -(c - a).normalize().perp();
        let n = if n.y < 0.0 { -n } else { n };
        let row = [a.extend(z1), a.extend(z0), c.extend(z0), c.extend(z1)].map(|p| b.vert(p, n.extend(0.0), p2(p.z, p.x)));
        b.quad_idx(row[0], row[1], row[2], row[3]);
    }
    // Both ends of it slope down to the boxes.
    for (z, e) in [(z0, -1.0f32), (z1, 1.0)] {
        for q in line.windows(2) {
            let (a, c) = (q[0], q[1]);
            let low = |p: Vec2| v(p.x * 0.72, 2.40, z + e * 0.36);
            let k = [a.extend(z), c.extend(z), low(c), low(a)];
            if e < 0.0 { b.quad(k[0], k[3], k[2], k[1]) } else { b.quad(k[0], k[1], k[2], k[3]) }
        }
    }
    // Gutters, a walkway of planks, boxes that hum.
    b.with(paint(GREEN).tint(0.85));
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * OUT, 2.345, 0.0), v(0.024, 0.030, 6.80), 0.0);
    }
    b.with(boards(0x9a8468)).cube(v(0.0, 2.80, 0.0), v(0.30, 0.018, 6.2), 0.0);
    for (z, l) in [(-4.6f32, 0.62f32), (0.6, 0.75), (5.2, 0.62)] {
        b.with(paint(0x8a9b94)).cube(v(0.0, 2.94, z), v(0.46, 0.13, l), 0.03);
        b.with(paint(0x74857f));
        for i in 0..5 {
            b.cube(v(0.0, 2.93, z - l * 0.7 + l * 0.35 * i as f32), v(0.467, 0.075, 0.022), 0.0);
        }
    }
    // The bow that takes the current out of the wire.
    let up = WIRE + STREET - 0.02;
    let z = -2.0;
    b.with(paint(0x5d6f6c));
    for s in [-1.0f32, 1.0] {
        let x = s * 0.48;
        for (a, c) in [(v(x, 2.84, z + 0.95), v(x * 0.9, 3.55, z - 0.62)), (v(x * 0.9, 3.55, z - 0.62), v(x * 0.8, up - 0.04, z + 0.06))] {
            b.tube(&[a, c], &[0.021, 0.018], 6, 1.0, Vec3::X, true);
        }
        b.tube(&[v(x * 1.45, up - 0.10, z + 0.06), v(x * 1.25, up - 0.03, z + 0.06), v(0.0, up, z + 0.06)], &[0.018; 3], 6, 1.0, Vec3::Z, true);
        b.cube(v(x, 2.84, z + 0.95), v(0.06, 0.06, 0.10), 0.01);
    }
    b.tube(&[v(-0.43, 3.55, z - 0.62), v(0.43, 3.55, z - 0.62)], &[0.016; 2], 6, 1.0, Vec3::Y, true);
    // The canvas where it bends.
    let (z0, z1) = (2.20, 3.25);
    let n = 8;
    for i in 0..n {
        for (t0, t1, o0, o1, k) in [(0.0f32, 0.5f32, 0.0f32, 0.055f32, 1.0f32), (0.5, 1.0, 0.055, 0.0, 0.74)] {
            b.with(paint(0x56747a).tint(k));
            let z = |t: f32| lerp(z0, z1, (i as f32 + t) / n as f32);
            for s in [-1.0f32, 1.0] {
                let (a, c) = (s * (OUT - 0.055 + o0), s * (OUT - 0.055 + o1));
                let q = [v(a, -0.45, z(t0)), v(c, -0.45, z(t1)), v(c, 2.36, z(t1)), v(a, 2.36, z(t0))];
                if s > 0.0 { b.quad(q[1], q[0], q[3], q[2]) } else { b.quad(q[0], q[1], q[2], q[3]) }
            }
        }
    }
}

/// Wheels and whatever holds them.
fn below(b: &mut Builder) {
    b.with(paint(0x4a5a5a)).cube(v(0.0, -0.20, 0.0), v(1.22, 0.12, 6.7), 0.0);
    for z in [-4.75f32, 0.55, 5.3] {
        b.with(paint(0x56696a)).cube(v(0.0, -0.40, z), v(1.12, 0.10, 0.95), 0.02);
        for dz in [-0.62f32, 0.62] {
            b.with(paint(0x3f4c4e)).cylinder(v(-1.05, STREET + 0.33, z + dz), v(1.05, STREET + 0.33, z + dz), 0.05, 0.05, 6, false);
            for s in [-1.0f32, 1.0] {
                b.with(paint(0x5f6c6e)).cylinder(v(s * 0.69, STREET + 0.33, z + dz), v(s * 0.80, STREET + 0.33, z + dz), 0.33, 0.32, 18, true);
                b.with(paint(0x465456)).cylinder(v(s * 0.80, STREET + 0.33, z + dz), v(s * 0.86, STREET + 0.33, z + dz), 0.11, 0.10, 8, true);
            }
        }
    }
    // A broom of iron that keeps the cats off the rails.
    for (z, e) in [(NOSE - 0.15, -1.0f32), (TAIL + 0.12, 1.0)] {
        b.at(v(0.0, -0.56, z), Quat::from_rotation_x(e * 0.35));
        b.with(paint(0x55605f)).cube(Vec3::ZERO, v(1.02, 0.14, 0.018), 0.0);
        b.pop();
    }
}

/// Whoever sits in the other tram. One sees them for a second, and never again.
pub(in crate::sets) fn riders() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(14);
    let coats = [0x5a6a80, 0xa0563f, 0x6b7a5a, 0xc79a4b, 0x7a5a70, 0x4f7a7a, 0x8a5a40];
    let hair = [0x3a2e2a, 0x6a4a34, 0xb98a50, 0x9a948c, 0x8a3f2c];
    for (i, z) in BACKS.into_iter().enumerate() {
        for (s, x) in [(-1.0f32, -0.95f32), (1.0, -0.60), (1.0, -0.95)] {
            if r.chance(0.42) {
                continue;
            }
            let at = v(x, 0.0, z + s * 0.27 * if i == 0 { 1.0 } else { s });
            b.with(paint(coats[r.below(7)])).blob(2, |d| at + v(0.0, 0.86, 0.0) + d * v(0.205, 0.36, 0.14));
            b.with(paint(0xe2b494)).blob(2, |d| at + v(0.0, 1.32, 0.0) + d * v(0.090, 0.115, 0.095));
            b.with(paint(hair[r.below(5)])).blob(2, |d| at + v(0.0, 1.355, 0.02) + d * v(0.105, 0.102, 0.104));
        }
    }
    b.finish()
}
