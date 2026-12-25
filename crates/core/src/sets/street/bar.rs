//! SOL'S: four stools in a row, one keeper, and the only warm light in the street.
//!
//! It is a wooden hut that has been standing between two tall houses for longer than either of them. Its
//! front lies on the local XY plane, the street is at +Z, and its floor at 0. Whoever sits looks along -Z
//! over the counter; Sol looks back.

use super::super::bills::{self, field, hang, oval, patch, stroke, Hand};
use super::super::block::*;
use crate::math::*;
use crate::mesh::*;
use glam::{Mat4, Quat, Vec2, Vec3};

/// Half its width, how far back it goes, and the height of the beam over the front.
pub(super) const HALF: f32 = 2.20;
pub(super) const DEEP: f32 = 3.15;
const BEAM: f32 = 2.46;
/// The glass before the stools: from where to where, and between which heights.
pub(super) const GLASS: (f32, f32) = (-2.10, 1.06);
pub(super) const PANE: (f32, f32) = (0.60, 2.04);
/// Where the door would be if it had one.
pub(super) const WAY: (f32, f32) = (1.16, 2.10);
/// The stools, and the counter before them: front, back, top.
pub(super) const STOOLS: [f32; 4] = [-1.66, -0.86, -0.06, 0.74];
pub(super) const STOOL: f32 = -0.56;
pub(super) const COUNTER: (f32, f32, f32) = (-0.98, -1.46, 1.04);
/// Where Sol stands.
pub(super) const SOL: (f32, f32) = (-0.40, -2.08);
/// The lamps over the counter, and the lanterns along the awning.
pub(super) const LAMPS: [Vec3; 2] = [Vec3::new(-1.26, 1.92, -1.22), Vec3::new(0.34, 1.92, -1.22)];
/// How far the awning stands out, and how high its edge is.
pub(super) const AWNING: (f32, f32) = (1.28, 2.26);
/// The lanterns hang before the edge of it: how high, and how far out.
pub(super) const LANTERNS: (f32, f32) = (2.02, 1.52);
/// Where it steams.
pub(super) const POTS: [Vec3; 2] = [Vec3::new(-1.62, 1.36, -2.78), Vec3::new(-1.02, 1.30, -2.80)];
/// The duck that does not like rain.
pub(super) const DUCK: Vec3 = Vec3::new(1.24, 1.04, -1.24);

const TIMBER: u32 = 0x7a4a30;
const DARK: u32 = 0x54332a;
const RED: u32 = 0xc4392c;
const CREAM: u32 = 0xf6ead0;
const INDIGO: u32 = 0x31447a;

fn brass() -> Mat {
    shiny(0xd8a850, 0.32)
}

/// The hut itself: posts, walls, a roof, the counter, and everything on the shelves.
pub(super) fn hut() -> Mesh {
    let mut b = Builder::new();
    walls(&mut b);
    front(&mut b);
    roof(&mut b);
    counter(&mut b);
    kitchen(&mut b);
    outside(&mut b);
    b.finish()
}

fn walls(b: &mut Builder) {
    let (w, d) = (HALF, DEEP);
    b.with(boards(0x7e6250));
    b.quad(v(-w, 0.0, 0.0), v(w, 0.0, 0.0), v(w, 0.0, -d), v(-w, 0.0, -d));
    // Boards all round, with a rail at the height where chairs would be.
    b.with(boards(0x84604a));
    b.quad(v(-w, 0.0, 0.0), v(-w, 0.0, -d), v(-w, 3.9, -d), v(-w, 2.75, 0.0));
    b.quad(v(w, 0.0, -d), v(w, 0.0, 0.0), v(w, 2.75, 0.0), v(w, 3.9, -d));
    b.quad(v(-w, 0.0, -d), v(w, 0.0, -d), v(w, 3.9, -d), v(-w, 3.9, -d));
    // Two boards where it does not quite reach its neighbours.
    b.with(beams(DARK));
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * (w + 0.075), 1.40, -0.04), v(0.085, 1.75, 0.035), 0.0);
    }
    // White tiles behind the stove, because of the inspector.
    b.with(paint(0xefe6d2)).quad(v(-w + 0.02, 0.86, -d + 0.012), v(w - 0.02, 0.86, -d + 0.012), v(w - 0.02, 1.42, -d + 0.012), v(-w + 0.02, 1.42, -d + 0.012));
    b.with(paint(0xcabfa8));
    for i in 1..30 {
        let x = -w + 0.02 + (w * 2.0 - 0.04) * i as f32 / 30.0;
        b.cube(v(x, 1.14, -d + 0.013), v(0.004, 0.28, 0.001), 0.0);
    }
    for i in 0..4 {
        b.cube(v(0.0, 0.86 + 0.14 * i as f32, -d + 0.013), v(w - 0.02, 0.004, 0.001), 0.0);
    }
    b.with(beams(DARK));
    for x in [-w + 0.06, w - 0.06] {
        b.cube(v(x, 1.40, -d + 0.07), v(0.06, 1.40, 0.06), 0.012);
        b.cube(v(x, 1.40, -0.06), v(0.07, 1.42, 0.07), 0.012);
        b.cube(v(x, 2.42, -d * 0.5), v(0.05, 0.07, d * 0.5), 0.010);
    }
    // Rafters.
    for i in 0..7 {
        let x = lerp(-w + 0.10, w - 0.10, i as f32 / 6.0);
        b.timber(v(x, 2.62, 0.24), v(x, 3.72, -d + 0.05), 0.085);
    }
    b.with(boards(0x74553f));
    b.quad(v(-w, 2.70, 0.24), v(-w, 3.80, -d), v(w, 3.80, -d), v(w, 2.70, 0.24));
}

/// Glass before the stools, a way in without a door, and three strips of cloth over it.
fn front(b: &mut Builder) {
    b.with(beams(DARK));
    b.cube(v(0.0, BEAM + 0.03, 0.0), v(HALF, 0.075, 0.075), 0.014);
    b.cube(v(WAY.0 - 0.05, 1.22, 0.0), v(0.050, 1.22, 0.060), 0.012);
    b.cube(v(WAY.1 + 0.04, 1.22, 0.0), v(0.050, 1.22, 0.060), 0.012);
    let (x0, x1) = GLASS;
    let (mid, half) = ((x0 + x1) * 0.5, (x1 - x0) * 0.5);
    // Below the glass a panel, worn by knees on one side and by dogs on the other.
    b.with(boards(TIMBER)).cube(v(mid, PANE.0 * 0.5 - 0.26, 0.0), v(half, PANE.0 * 0.5 + 0.24, 0.028), 0.0);
    b.with(beams(DARK));
    b.cube(v(mid, PANE.0 - 0.01, 0.015), v(half + 0.02, 0.030, 0.070), 0.010);
    b.cube(v(mid, PANE.1 + 0.02, 0.0), v(half, 0.026, 0.040), 0.008);
    for i in 0..=4 {
        let x = lerp(x0, x1, i as f32 / 4.0);
        b.cube(v(x, (PANE.0 + BEAM) * 0.5, 0.0), v(0.024, (BEAM - PANE.0) * 0.5, 0.034), 0.008);
    }
    b.with(beams(TIMBER));
    for i in 0..4 {
        for k in 1..3 {
            let x = lerp(x0, x1, (i as f32 + k as f32 / 3.0) / 4.0);
            b.cube(v(x, (PANE.1 + BEAM) * 0.5, 0.004), v(0.009, (BEAM - PANE.1) * 0.5, 0.014), 0.0);
        }
    }
    // The cloth over the way in: indigo, with a duck on the middle one.
    let n = 3;
    for i in 0..n {
        let (a, c) = (lerp(WAY.0, WAY.1, i as f32 / n as f32) + 0.012, lerp(WAY.0, WAY.1, (i + 1) as f32 / n as f32) - 0.012);
        for back in [false, true] {
            for j in 0..5 {
                let (t0, t1) = (j as f32 / 5.0, (j + 1) as f32 / 5.0);
                let f = |x: f32, t: f32| v(x, 2.38 - 0.62 * t, 0.055 + 0.030 * (t * 2.6 + i as f32 * 1.4 + x * 3.0).sin() * t);
                b.with(Mat::hex(INDIGO, layer::CLOTH, 0.95).tint(if back { 0.9 } else { 1.25 }));
                let q = [f(a, t1), f(c, t1), f(c, t0), f(a, t0)];
                if back { b.quad(q[1], q[0], q[3], q[2]) } else { b.quad(q[0], q[1], q[2], q[3]) }
            }
        }
    }
    b.with(paint(CREAM));
    b.push(Mat4::from_translation(v((WAY.0 + WAY.1) * 0.5, 2.09, 0.092)));
    duck_mark(b, 0.105);
    b.pop();
    b.with(beams(TIMBER)).cylinder(v(WAY.0 - 0.02, 2.385, 0.055), v(WAY.1 + 0.02, 2.385, 0.055), 0.016, 0.016, 8, true);
    // On the post: a lamp somebody could not scratch off here either.
    hang(b, v(WAY.0 - 0.05, 1.40, 0.0625), 0.0, 0.0);
    bills::sticker(b);
    b.pop();
}

/// A duck under an umbrella, `s` high: the sign of the house.
fn duck_mark(b: &mut Builder, s: f32) {
    let p = |x: f32, y: f32| p2(x, y) * s;
    oval(b, p(0.05, -0.55), p2(0.62, 0.36) * s, 0.0);
    oval(b, p(-0.42, -0.02), Vec2::splat(0.26 * s), 0.0);
    patch(b, &[p(-0.92, -0.10), p(-0.60, -0.18), p(-0.60, 0.06)], 0.0);
    patch(b, &[p(0.45, -0.62), p(0.98, -0.18), p(0.55, -0.28)], 0.0);
    stroke(b, &[p(-0.05, -0.4), p(-0.05, 0.62)], 0.035 * s, 0.0);
    let n = 10;
    let mut top: Vec<Vec2> = (0..=n).map(|i| i as f32 / n as f32 * PI).map(|a| p(-0.05 + 0.88 * a.cos(), 0.42 + 0.55 * a.sin())).collect();
    top.dedup();
    patch(b, &top, 0.0);
}

fn roof(b: &mut Builder) {
    let (w, d) = (HALF + 0.12, DEEP);
    // Tin, patched, with a gutter that leaks where it has always leaked.
    let n = 11;
    for i in 0..n {
        let (a, c) = (lerp(-w, w, i as f32 / n as f32), lerp(-w, w, (i + 1) as f32 / n as f32));
        b.with(paint([0x55807a, 0x4d766f, 0x5c877f][i % 3]));
        let up = 0.012 * (i % 2) as f32;
        b.quad(v(a, 2.74 + up, 0.38), v(c, 2.74 + up, 0.38), v(c, 3.92 + up, -d), v(a, 3.92 + up, -d));
        b.with(paint(0x456a64));
        b.beam(v(c, 2.76, 0.38), v(c, 3.94, -d), 0.035, 0.040, Vec3::Y, 0.0);
    }
    b.with(paint(0x3f625c)).cube(v(0.0, 2.715, 0.40), v(w, 0.030, 0.030), 0.0);
    b.with(paint(0x6d8a86)).tube(&[v(-w, 2.70, 0.47), v(w, 2.68, 0.47)], &[0.052; 2], 7, 1.0, Vec3::Y, true);
    b.tube(&[v(w - 0.05, 2.68, 0.47), v(w - 0.05, 2.45, 0.40), v(w - 0.03, 2.20, 0.12), v(w - 0.03, 0.16, 0.12), v(w - 0.03, 0.08, 0.24)], &[0.036; 5], 7, 1.0, Vec3::X, true);
    // The name, on a board over the awning.
    b.with(beams(DARK)).cube(v(-0.55, 3.10, 0.46), v(1.08, 0.235, 0.030), 0.014);
    b.with(paint(RED)).cube(v(-0.55, 3.10, 0.475), v(1.03, 0.190, 0.030), 0.010);
    for x in [-1.40f32, 0.30] {
        b.with(beams(DARK)).timber(v(x, 2.86, 0.10), v(x, 3.02, 0.44), 0.05);
    }
    b.with(paint(CREAM));
    Hand::heavy(0.255).write(b, "SOL'S", p2(-0.80, 3.10), 0.507);
    b.push(Mat4::from_translation(v(0.20, 3.10, 0.507)));
    duck_mark(b, 0.150);
    b.pop();
    // Two little lamps bow to it.
    b.with(paint(0x3f625c));
    for x in [-1.10f32, 0.0] {
        b.tube(&[v(x, 3.34, 0.44), v(x, 3.47, 0.52), v(x, 3.47, 0.68), v(x, 3.41, 0.74)], &[0.011; 4], 6, 1.0, Vec3::X, true);
        b.at(v(x, 3.36, 0.75), Quat::from_rotation_x(0.55));
        b.lathe(&[(0.075, 0.0), (0.030, 0.060), (0.0, 0.070)], 10, false);
        b.pop();
    }
    // A pipe, a hat on it, and a cat's idea of a warm place.
    b.with(paint(0x7f8f8c));
    b.cylinder(v(-1.34, 3.2, -2.62), v(-1.34, 5.15, -2.62), 0.105, 0.105, 12, false);
    b.push(Mat4::from_translation(v(-1.34, 5.24, -2.62)));
    b.lathe(&[(0.20, 0.0), (0.045, 0.13), (0.0, 0.14)], 12, false);
    b.pop();
    for a in [0.4f32, 2.5, 4.6] {
        b.cube(v(-1.34 + a.cos() * 0.10, 5.19, -2.62 + a.sin() * 0.10), v(0.008, 0.06, 0.008), 0.0);
    }
    b.with(paint(0x6a7a78)).cylinder(v(-1.34, 3.80, -2.62), v(-1.34, 3.92, -2.62), 0.17, 0.125, 12, false);
    b.awning(HALF * 2.0 + 0.36, 2.62, AWNING.1, 0.08, AWNING.0, RED, CREAM);
    // What holds the awning.
    b.with(beams(DARK));
    for x in [-HALF - 0.10, HALF + 0.10] {
        b.timber(v(x, AWNING.1 - 0.02, AWNING.0 + 0.04), v(x, 1.86, 0.06), 0.035);
    }
    b.timber(v(-HALF - 0.18, AWNING.1 + 0.015, AWNING.0 + 0.055), v(HALF + 0.18, AWNING.1 + 0.015, AWNING.0 + 0.055), 0.038);
    // The pole for the lanterns stands out before it.
    b.tube(&[v(-HALF - 0.16, LANTERNS.0 + 0.235, LANTERNS.1), v(HALF + 0.16, LANTERNS.0 + 0.235, LANTERNS.1)], &[0.016; 2], 7, 1.0, Vec3::Y, true);
    for x in [-HALF - 0.10, 0.0, HALF + 0.10] {
        b.timber(v(x, AWNING.1 + 0.02, AWNING.0), v(x, LANTERNS.0 + 0.235, LANTERNS.1 + 0.03), 0.026);
    }
}

/// Red lacquer that forty years of elbows have polished, a ledge for bowls, a rail for feet.
fn counter(b: &mut Builder) {
    let (z0, z1, top) = COUNTER;
    let (x0, x1) = (GLASS.0 + 0.02, 1.42);
    let (mid, half) = ((x0 + x1) * 0.5, (x1 - x0) * 0.5);
    b.with(boards(TIMBER)).cube(v(mid, top * 0.5 - 0.02, z0 - 0.17), v(half - 0.03, top * 0.5 - 0.02, 0.022), 0.0);
    b.with(boards(TIMBER).tint(1.2));
    let n = 7;
    for i in 0..n {
        let x = lerp(x0 + 0.05, x1 - 0.05, (i as f32 + 0.5) / n as f32);
        b.cube(v(x, 0.52, z0 - 0.145), v(half / n as f32 - 0.035, 0.32, 0.008), 0.006);
    }
    b.with(Mat { rough: 0.26, ..beams(0xa8362a) }).cube(v(mid, top - 0.024, (z0 + z1) * 0.5), v(half, 0.024, (z0 - z1) * 0.5), 0.010);
    b.with(Mat { rough: 0.26, ..beams(0x7c241e) }).cube(v(mid, top - 0.026, z0 + 0.006), v(half + 0.004, 0.017, 0.007), 0.004);
    // The ledge, where Sol puts down what one has asked for.
    b.with(boards(TIMBER)).cube(v(mid, (top + 1.21) * 0.5, z1 - 0.02), v(half, (1.21 - top) * 0.5, 0.016), 0.0);
    b.with(Mat { rough: 0.30, ..beams(0x9a5a34) }).cube(v(mid, 1.225, z1 - 0.13), v(half, 0.018, 0.135), 0.008);
    b.with(boards(DARK)).cube(v(mid, 0.55, z1 - 0.22), v(half, 0.55, 0.03), 0.0);
    b.cube(v(x1 - 0.02, top * 0.5, (z0 + z1) * 0.5 - 0.12), v(0.020, top * 0.5 - 0.02, 0.20), 0.0);
    b.with(brass());
    b.cylinder(v(x0 + 0.05, 0.25, z0 - 0.055), v(x1 - 0.05, 0.25, z0 - 0.055), 0.017, 0.017, 9, true);
    for i in 0..5 {
        let x = lerp(x0 + 0.12, x1 - 0.12, i as f32 / 4.0);
        b.tube(&[v(x, 0.25, z0 - 0.055), v(x, 0.24, z0 - 0.15)], &[0.010; 2], 6, 1.0, Vec3::X, false);
    }
    // One stool each.
    for x in STOOLS {
        b.push(Mat4::from_translation(v(x, 0.0, STOOL)));
        b.with(shiny(0xb9b4a8, 0.34));
        b.lathe(&[(0.0, 0.0), (0.185, 0.0), (0.180, 0.018), (0.060, 0.042), (0.028, 0.075), (0.026, 0.655), (0.060, 0.670), (0.140, 0.676)], 16, false);
        let ring: Vec<Vec3> = (0..=14).map(|i| i as f32 / 14.0 * TAU).map(|a| v(a.cos() * 0.135, 0.245, a.sin() * 0.135)).collect();
        b.tube(&ring, &[0.010; 15], 6, 1.0, Vec3::Y, false);
        for a in [0.0f32, PI * 0.5] {
            b.beam(v(a.cos() * 0.13, 0.245, a.sin() * 0.13), v(-a.cos() * 0.13, 0.245, -a.sin() * 0.13), 0.012, 0.012, Vec3::Y, 0.0);
        }
        b.lathe(&[(0.168, 0.672), (0.176, 0.680), (0.176, 0.694), (0.168, 0.700)], 18, false);
        b.with(Mat::hex(0x9c2f2a, layer::LEATHER, 0.5).tint(1.4));
        b.lathe(&[(0.166, 0.695), (0.172, 0.708), (0.160, 0.722), (0.100, 0.726), (0.0, 0.722)], 18, false);
        b.pop();
    }
    // At every place: a bowl, chopsticks, and something that steams.
    for (i, x) in STOOLS.into_iter().enumerate() {
        bowl(b, v(x + 0.02, top, -1.20), 0.092, [0xf2e8d6, 0x3f6f86, 0xf2e8d6, 0x9c3f34][i], true);
        b.with(beams(0xc98d54));
        for k in 0..2 {
            b.beam(v(x + 0.13 + 0.016 * k as f32, top + 0.008, -1.10), v(x + 0.15 + 0.010 * k as f32, top + 0.008, -1.32), 0.0055, 0.0055, Vec3::Y, 0.0);
        }
    }
    for (x, c) in [(-1.26f32, 0x7a4a30u32), (0.32, 0x7a4a30)] {
        // A jar of chopsticks, soy, something red one is warned about.
        b.with(paint(c)).cylinder(v(x, top, -1.40), v(x, top + 0.12, -1.40), 0.036, 0.038, 10, false);
        b.with(beams(0xd8a468));
        for k in 0..7 {
            let a = k as f32 * 0.9;
            b.beam(v(x + a.cos() * 0.015, top + 0.02, -1.40 + a.sin() * 0.015), v(x + a.cos() * 0.036, top + 0.225, -1.40 + a.sin() * 0.036), 0.006, 0.006, Vec3::X, 0.0);
        }
        bottle(b, v(x + 0.10, top, -1.39), 0.027, 0.125, 0x3c2420, 0xd9402e);
        bottle(b, v(x + 0.17, top, -1.41), 0.024, 0.100, 0xb8362a, 0xf2e8d6);
    }
    // Sixteen marks for one man. He says he will pay on Friday.
    b.at(v(1.02, top + 0.0015, -1.10), turn(0.14) * Quat::from_rotation_x(-PI * 0.5));
    b.with(paint(0xf4ecd8));
    field(b, (-0.062, 0.062), (-0.085, 0.085), 0.0);
    b.with(paint(0x3a3a5a));
    Hand::small(0.024).write(b, "DOM", p2(-0.020, 0.058), 0.0006);
    for i in 0..16 {
        let (c, q) = (i % 5, i / 5);
        let (x, y) = (-0.046 + 0.048 * (q % 2) as f32, 0.018 - 0.044 * (q / 2) as f32);
        if c == 4 {
            stroke(b, &[p2(x - 0.003, y - 0.010), p2(x + 0.031, y + 0.012)], 0.0011, 0.0006);
        } else {
            stroke(b, &[p2(x + 0.009 * c as f32, y - 0.012), p2(x + 0.009 * c as f32, y + 0.012)], 0.0011, 0.0006);
        }
    }
    b.pop();
}

/// A bowl, with soup in it if it is `full`.
fn bowl(b: &mut Builder, at: Vec3, r: f32, c: u32, full: bool) {
    b.push(Mat4::from_translation(at));
    b.with(Mat { rough: 0.34, ..paint(c) });
    b.lathe(&[(r * 0.42, 0.0), (r * 0.44, 0.012), (r * 0.70, 0.030), (r * 0.95, 0.062), (r, 0.082), (r * 0.955, 0.082), (r * 0.80, 0.050), (0.0, 0.035)], 18, false);
    if full {
        b.with(Mat { rough: 0.22, emissive: 0.10, ..paint(0xd98f3c) });
        b.disc(0.068, r * 0.91, 18, true);
        b.with(paint(0xf4dfa4));
        for i in 0..6 {
            let a = i as f32 * 1.05;
            let pts: Vec<Vec3> = (0..=5).map(|k| a + k as f32 * 0.42).map(|q| v(q.cos() * r * (0.28 + 0.07 * (i % 3) as f32), 0.073, q.sin() * r * (0.34 + 0.06 * (i % 2) as f32))).collect();
            b.tube(&pts, &[0.0042; 6], 5, 1.0, Vec3::Y, true);
        }
        // Half an egg, and something green.
        b.with(paint(0xfaf4e4)).blob(1, |d| v(r * 0.42, 0.074, -r * 0.25) + d * v(0.022, 0.008, 0.017));
        b.with(paint(0xf0a02e)).blob(1, |d| v(r * 0.42, 0.079, -r * 0.25) + d * v(0.011, 0.006, 0.010));
        b.with(paint(0x5f9a4a));
        for i in 0..5 {
            let a = 2.6 + i as f32 * 0.4;
            b.cube(v(a.cos() * r * 0.55, 0.076, a.sin() * r * 0.5), v(0.007, 0.003, 0.007), 0.0);
        }
    }
    b.pop();
}

fn bottle(b: &mut Builder, at: Vec3, r: f32, h: f32, c: u32, cap: u32) {
    b.push(Mat4::from_translation(at));
    b.with(Mat { rough: 0.32, ..paint(c) });
    b.lathe(&[(0.0, 0.0), (r, 0.0), (r, h * 0.62), (r * 0.40, h * 0.82), (r * 0.36, h)], 10, false);
    b.with(paint(cap)).lathe(&[(r * 0.46, h * 0.97), (r * 0.46, h * 1.12), (0.0, h * 1.14)], 8, false);
    b.with(paint(0xf0e4c8)).lathe(&[(r * 1.03, h * 0.18), (r * 1.03, h * 0.48)], 10, false);
    b.pop();
}

/// What Sol needs within reach, and what has collected there anyway.
fn kitchen(b: &mut Builder) {
    let z = -DEEP + 0.30;
    // The stove: two pots that have not been empty since the bar opened.
    b.with(paint(0x6f7d7c)).cube(v(-1.30, 0.42, z), v(0.72, 0.42, 0.28), 0.02);
    b.with(shiny(0xaab3b2, 0.36)).cube(v(-1.30, 0.86, z), v(0.74, 0.025, 0.30), 0.01);
    for (i, p) in POTS.into_iter().enumerate() {
        let (r, h) = if i == 0 { (0.235, 0.42) } else { (0.190, 0.36) };
        b.push(Mat4::from_translation(v(p.x, 0.92, p.z)));
        b.with(shiny(0xc2c9c8, 0.30));
        b.lathe(&[(0.0, 0.0), (r, 0.0), (r, h), (r * 1.05, h + 0.01), (r * 0.98, h + 0.01), (r * 0.96, h * 0.75)], 22, false);
        b.with(paint(0xc98a44)).disc(h * 0.86, r * 0.97, 20, true);
        for s in [-1.0f32, 1.0] {
            b.with(shiny(0x9aa3a2, 0.4)).tube(&[v(s * r, h * 0.72, -0.05), v(s * (r + 0.05), h * 0.74, 0.0), v(s * r, h * 0.72, 0.05)], &[0.011; 3], 6, 1.0, Vec3::Y, true);
        }
        b.with(glow(0x5f9aff, 1.6));
        for k in 0..12 {
            let a = k as f32 / 12.0 * TAU;
            b.push(Mat4::from_translation(v(a.cos() * r * 0.62, -0.050, a.sin() * r * 0.62)));
            b.lathe(&[(0.013, 0.0), (0.009, 0.022), (0.0, 0.042)], 5, false);
            b.pop();
        }
        b.pop();
    }
    // A ladle, a strainer.
    for (x, l) in [(-1.75f32, 0.38f32), (-0.92, 0.32)] {
        b.with(shiny(0xc2c9c8, 0.30)).tube(&[v(x, 1.28, z), v(x + 0.10, 1.28 + l, z + 0.06)], &[0.008; 2], 6, 1.0, Vec3::Z, true);
    }
    // Table, board, knife, spring onions.
    b.with(boards(TIMBER)).cube(v(0.72, 0.43, z), v(1.20, 0.43, 0.26), 0.0);
    b.with(Mat { rough: 0.4, ..beams(0xb07a48) }).cube(v(0.72, 0.875, z), v(1.22, 0.022, 0.29), 0.008);
    b.with(beams(0xd8ac72)).cube(v(0.05, 0.912, z + 0.06), v(0.21, 0.016, 0.14), 0.006);
    b.with(shiny(0xd0d6d6, 0.25)).cube(v(0.02, 0.934, z + 0.10), v(0.095, 0.002, 0.024), 0.0);
    b.with(paint(0x3a2a26)).cube(v(0.155, 0.936, z + 0.10), v(0.045, 0.008, 0.012), 0.004);
    for i in 0..7 {
        b.with(paint(if i % 2 == 0 { 0x6fa84e } else { 0x4f8a42 }));
        b.beam(v(-0.12 + 0.012 * i as f32, 0.936, z - 0.04), v(0.10 + 0.016 * i as f32, 0.936, z + 0.02 - 0.012 * i as f32), 0.011, 0.011, Vec3::Y, 0.0);
    }
    for (x, n, c) in [(0.56f32, 6, 0xf2e8d6u32), (0.80, 5, 0x3f6f86), (1.04, 7, 0xf2e8d6)] {
        for i in 0..n {
            bowl(b, v(x, 0.897 + 0.028 * i as f32, z + 0.02), 0.090, if i == 3 { 0x9c3f34 } else { c }, false);
        }
    }
    // Shelves.
    let mut r = Rng::new(8);
    for (k, y) in [1.52f32, 1.92, 2.30].into_iter().enumerate() {
        b.with(boards(DARK).tint(1.2)).cube(v(0.36, y, -DEEP + 0.14), v(1.72, 0.018, 0.125), 0.0);
        for x in [-1.20f32, 0.36, 1.90] {
            b.with(beams(DARK)).cube(v(x, y - 0.07, -DEEP + 0.12), v(0.018, 0.060, 0.095), 0.0);
        }
        let mut x = -1.28;
        while x < 1.98 {
            let w = r.range(0.050, 0.075);
            // Room for the radio, and for the clock that has stopped at closing time.
            if k == 0 && (0.24..0.98).contains(&x) {
                x = 0.98;
                continue;
            }
            let at = v(x + w, y + 0.018, -DEEP + 0.14);
            match r.below(6) {
                0 | 1 => bottle(b, at, w * 0.62, r.range(0.20, 0.28), [0x4a6a4a, 0x6a3a2a, 0x3f5a78, 0xc9b27a][r.below(4)], [0xd9402e, 0xe0a83c, 0xf2e8d6][r.below(3)]),
                2 | 3 => {
                    // Jars: things in brine, best not asked about.
                    let h = r.range(0.12, 0.17);
                    b.with(Mat { rough: 0.35, ..paint([0xd9a84e, 0xb8563a, 0x8aa05a, 0xe0c890][r.below(4)]) }).cylinder(at, at + Vec3::Y * h, w, w, 12, true);
                    b.with(paint([0xc4392c, 0x31447a, 0xd8a850][r.below(3)])).cylinder(at + Vec3::Y * h, at + Vec3::Y * (h + 0.028), w * 0.92, w * 0.92, 12, true);
                    b.with(paint(0xf4ecd8));
                    field(b, (at.x - w * 0.6, at.x + w * 0.6), (at.y + h * 0.30, at.y + h * 0.68), at.z + w * 1.01);
                }
                4 => {
                    for i in 0..3 + r.below(3) {
                        b.with(Mat { rough: 0.34, ..paint([0xf2e8d6, 0x3f6f86][i % 2]) });
                        b.push(Mat4::from_translation(at + Vec3::Y * 0.026 * i as f32));
                        b.lathe(&[(w * 0.5, 0.0), (w * 1.1, 0.045), (w * 1.05, 0.045), (0.0, 0.02)], 12, false);
                        b.pop();
                    }
                }
                _ => {
                    b.with(paint([0xb33a2a, 0x3f7f84, 0xe0a83c][r.below(3)])).cube(at + Vec3::Y * 0.075, v(w * 0.85, 0.075, 0.05), 0.006);
                    b.with(paint(0xf4ecd8));
                    oval(b, p2(at.x, at.y + 0.08), Vec2::splat(w * 0.45), at.z + 0.0515);
                }
            }
            x += w * 2.0 + r.range(0.015, 0.05);
        }
    }
    radio(b, v(0.44, 1.538, -DEEP + 0.15));
    b.push(Mat4::from_translation(v(0.82, 1.665, -DEEP + 0.18)));
    b.with(beams(TIMBER)).cube(v(0.0, -0.075, -0.03), v(0.085, 0.052, 0.045), 0.012);
    dial(b, 0.098, 2.0, 0xd8a850, 0.0);
    b.pop();
    menu(b);
    // A calendar with one day circled, and two people on a photograph who are younger now than they were.
    b.push(Mat4::from_translation(v(1.72, 1.16, -DEEP + 0.016)));
    b.with(paint(0xf6eed8));
    field(b, (-0.13, 0.13), (-0.19, 0.19), 0.0);
    b.with(paint(RED));
    field(b, (-0.13, 0.13), (0.10, 0.19), 0.001);
    b.with(paint(0x6a6a70));
    for i in 0..5 {
        for k in 0..7 {
            field(b, (-0.112 + 0.033 * k as f32, -0.097 + 0.033 * k as f32), (0.060 - 0.050 * i as f32, 0.072 - 0.050 * i as f32), 0.001);
        }
    }
    b.with(paint(bills::STAMP));
    let ring: Vec<Vec2> = (0..=14).map(|i| i as f32 / 14.0 * TAU).map(|a| p2(0.0285 + a.cos() * 0.021, -0.036 + a.sin() * 0.019)).collect();
    stroke(b, &ring, 0.0024, 0.002);
    b.pop();
}

/// A wooden radio that only gets one station, and the station only plays this.
fn radio(b: &mut Builder, at: Vec3) {
    b.push(Mat4::from_translation(at));
    b.with(Mat { rough: 0.30, ..beams(0x9a5a30) }).cube(v(0.0, 0.115, 0.0), v(0.180, 0.115, 0.085), 0.030);
    b.with(paint(0xe0c998));
    field(b, (-0.150, 0.030), (0.045, 0.190), 0.0865);
    b.with(paint(0xb99a64));
    for i in 0..9 {
        field(b, (-0.144 + 0.020 * i as f32, -0.138 + 0.020 * i as f32), (0.050, 0.185), 0.0870);
    }
    b.with(glow(0xffd27a, 1.25));
    field(b, (0.045, 0.158), (0.125, 0.182), 0.0868);
    b.with(paint(0x8a3a24));
    for i in 0..6 {
        field(b, (0.054 + 0.018 * i as f32, 0.057 + 0.018 * i as f32), (0.135, if i % 2 == 0 { 0.160 } else { 0.150 }), 0.0874);
    }
    b.with(paint(bills::STAMP));
    field(b, (0.108, 0.111), (0.128, 0.180), 0.0880);
    for x in [0.072f32, 0.130] {
        b.at(v(x, 0.074, 0.085), Quat::from_rotation_x(PI * 0.5));
        b.with(paint(0xf2e6cc)).lathe(&[(0.022, 0.0), (0.020, 0.018), (0.0, 0.020)], 12, true);
        b.pop();
    }
    b.with(shiny(0xc9d0d0, 0.3)).cylinder(v(-0.15, 0.22, -0.05), v(-0.30, 0.60, -0.06), 0.0032, 0.0020, 5, false);
    b.pop();
}

/// Written by hand, on whatever was there.
fn menu(b: &mut Builder) {
    let list: [(&str, &str); 6] = [("BROTH", "4"), ("THE USUAL", "6"), ("THE OTHER ONE", "7"), ("EXTRA EGG", "1"), ("TEA, IF IT RAINS", "0"), ("ADVICE", "ASK")];
    b.with(beams(DARK)).cylinder(v(-1.98, 2.38, -1.66), v(1.40, 2.38, -1.66), 0.012, 0.012, 6, true);
    for (i, (what, price)) in list.into_iter().enumerate() {
        let x = -1.72 + 0.555 * i as f32;
        b.at(v(x, 2.255, -1.655), Quat::from_rotation_z(0.028 * (i as f32 * 2.7).sin()));
        b.with(paint([0xf6eed8, 0xefe2bf][i % 2]));
        field(b, (-0.235, 0.235), (-0.100, 0.095), 0.0);
        b.with(paint(0x9a6a44));
        for s in [-1.0f32, 1.0] {
            stroke(b, &[p2(s * 0.19, 0.09), p2(s * 0.19, 0.125)], 0.0035, 0.001);
        }
        // Somebody who writes quickly and means every word.
        let ink = [0x2c2a3a, 0x8a2a24][(i == 2) as usize];
        b.with(paint(ink));
        b.push(Mat4::from_mat3(glam::Mat3::from_cols(Vec3::X, v(0.16, 1.0, 0.0), Vec3::Z)));
        let hand = Hand { high: 0.062, wide: 0.56, thick: 0.13 }.fit(what, 0.40);
        hand.write(b, what, p2(-0.004, 0.036), 0.0012);
        Hand { high: 0.070, wide: 0.60, thick: 0.14 }.write(b, price, p2(0.0, -0.050), 0.0012);
        b.pop();
        // The back of it, for Sol, who knows it by heart.
        b.with(paint(0xe0d4b4)).quad(v(0.235, -0.1, -0.001), v(-0.235, -0.1, -0.001), v(-0.235, 0.095, -0.001), v(0.235, 0.095, -0.001));
        b.pop();
    }
}

/// How high the pavement before the bar lies over its floor. The street goes downhill, the soup does not.
fn pave(x: f32) -> f32 {
    0.09 - 0.06 * x
}

/// What stands before the door in all weathers.
fn outside(b: &mut Builder) {
    // A board: it has said the same for years, and it has always been true.
    b.at(v(2.02, pave(2.02), 1.18), turn(0.42));
    for s in [1.0f32, -1.0] {
        b.at(v(0.0, 0.0, 0.0), turn(if s > 0.0 { 0.0 } else { PI }));
        b.at(v(0.0, 0.0, 0.17), Quat::from_rotation_x(-0.20));
        b.with(beams(TIMBER)).cube(v(0.0, 0.42, 0.0), v(0.255, 0.42, 0.014), 0.006);
        b.with(paint(0x33473f)).cube(v(0.0, 0.47, 0.012), v(0.215, 0.33, 0.006), 0.0);
        b.with(paint(0xf0ead8));
        for (y, h, l) in [(0.70f32, 0.050f32, "TONIGHT:"), (0.60, 0.085, "SOUP"), (0.42, 0.050, "TOMORROW:"), (0.32, 0.085, "SOUP")] {
            Hand { high: h, wide: 0.56, thick: 0.13 }.fit(l, 0.36).write(b, l, p2(0.0, y), 0.0195);
        }
        b.pop();
        b.pop();
    }
    b.pop();
    // A bucket for umbrellas. Take one, bring two.
    b.push(Mat4::from_translation(v(1.02, pave(1.02), 0.30)));
    b.with(paint(0x5f8a8c)).lathe(&[(0.0, 0.0), (0.105, 0.0), (0.130, 0.42), (0.120, 0.42), (0.10, 0.05), (0.0, 0.04)], 14, true);
    for (i, c) in [0xe0a83cu32, 0xc4392c, 0x4f6a9a, 0xe9dcc0].into_iter().enumerate() {
        let a = i as f32 * 1.7 + 0.4;
        let (foot, top) = (v(a.cos() * 0.045, 0.04, a.sin() * 0.045), v(a.cos() * 0.13, 0.74, a.sin() * 0.11));
        b.with(paint(c));
        b.tube(&[foot, foot.lerp(top, 0.45), foot.lerp(top, 0.95)], &[0.010, 0.036, 0.024], 7, 1.0, Vec3::X, true);
        b.with(beams(0x8a5a38)).tube(&[foot.lerp(top, 0.95), top, top + v(0.0, 0.035, 0.030), top + v(0.0, 0.010, 0.060)], &[0.010; 4], 6, 1.0, Vec3::X, true);
    }
    b.pop();
    // Boxes, onions, a plant that has given up twice.
    for (x, y, z, a) in [(-1.86f32, 0.0f32, 0.36f32, 0.06f32), (-1.80, 0.29, 0.34, -0.10)] {
        b.at(v(x, pave(-1.7) + y + 0.13, z), turn(a));
        b.with(boards(0xa87a4c));
        for k in 0..3 {
            for (o, half) in [(v(0.0, -0.09 + 0.09 * k as f32, 0.17), v(0.24, 0.036, 0.010)), (v(0.0, -0.09 + 0.09 * k as f32, -0.17), v(0.24, 0.036, 0.010)), (v(0.24, -0.09 + 0.09 * k as f32, 0.0), v(0.010, 0.036, 0.18)), (v(-0.24, -0.09 + 0.09 * k as f32, 0.0), v(0.010, 0.036, 0.18))] {
                b.cube(o, half, 0.0);
            }
        }
        b.cube(v(0.0, -0.12, 0.0), v(0.24, 0.010, 0.17), 0.0);
        b.pop();
    }
    let mut r = Rng::new(5);
    for i in 0..13 {
        b.with(Mat { rough: 0.4, ..paint([0xc98a44, 0xb8703a, 0xe0b070][i % 3]) });
        let at = v(-1.80 + r.s() * 0.17, pave(-1.7) + 0.46 + 0.05 * r.f(), 0.34 + r.s() * 0.11);
        b.blob(1, |d| at + d * v(0.050, 0.044, 0.050));
    }
    b.push(Mat4::from_translation(v(-1.28, pave(-1.2), 0.32)));
    b.with(paint(0xb8623e)).lathe(&[(0.0, 0.0), (0.095, 0.0), (0.135, 0.22), (0.145, 0.22), (0.145, 0.25), (0.0, 0.23)], 12, true);
    b.with(paint(0x4f7a4a));
    for i in 0..14 {
        let a = i as f32 * 2.4;
        let l = r.range(0.24, 0.42);
        b.tuft(v(a.cos() * 0.03, 0.22, a.sin() * 0.03), v(a.cos() * 0.75, 1.0, a.sin() * 0.75).normalize(), v(a.cos(), 0.5, a.sin()), l, 0.034, -0.10);
    }
    b.pop();
}

/// Seven lanterns, seven letters, two lamps over the counter, light behind paper. They burn with oil and
/// do not care about the power station.
pub(super) fn lights() -> Mesh {
    let mut b = Builder::new();
    for (i, c) in "NOODLES".chars().enumerate() {
        let x = -1.92 + 0.64 * i as f32;
        let red = i % 2 == 1;
        b.at(v(x, LANTERNS.0 + 0.23, LANTERNS.1), turn(0.10 * (i as f32 * 1.9).sin()));
        b.with(paint(0x3a2a26));
        b.cylinder(v(0.0, -0.07, 0.0), v(0.0, 0.0, 0.0), 0.004, 0.004, 4, false);
        let (r, h) = (0.128, 0.150);
        let paper = |k: f32| Mat { emissive: 1.35, ..paint(if red { 0xff7a3c } else { 0xffd795 }) }.tint(k);
        // Paper over hoops, each band a little round, the light in the middle.
        let n = 6;
        let wide = |t: f32| r * (0.55 + 0.45 * (t * PI).sin().max(0.0).powf(0.6));
        for k in 0..n {
            let (t0, t1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            let m = (t0 + t1) * 0.5;
            let y = |t: f32| -0.23 - h + 2.0 * h * t;
            b.with(paper(lerp(0.66, 1.05, (m * PI).sin())));
            b.lathe(&[(wide(t0), y(t0)), (wide(m) + 0.007, y(m)), (wide(t1), y(t1))], 16, false);
        }
        b.with(paint(0x3a2a26));
        for y in [-0.23 - h, -0.23 + h] {
            b.cylinder(v(0.0, y - 0.012, 0.0), v(0.0, y + 0.012, 0.0), 0.074, 0.074, 12, true);
        }
        b.with(paint(if red { 0xfff0cf } else { 0x9c2a22 }));
        for a in [0.0f32, PI] {
            b.at(v(0.0, -0.23, 0.0), turn(a));
            Hand::heavy(0.128).write(&mut b, &c.to_string(), Vec2::ZERO, r + 0.012);
            b.pop();
        }
        b.pop();
    }
    // Paper panes over the glass.
    let (x0, x1) = GLASS;
    b.with(Mat { emissive: 0.95, ..paint(0xffcf8c) });
    field(&mut b, (x0, x1), (PANE.1 + 0.04, BEAM - 0.04), 0.002);
    b.quad(v(x1, PANE.1 + 0.04, -0.002), v(x0, PANE.1 + 0.04, -0.002), v(x0, BEAM - 0.04, -0.002), v(x1, BEAM - 0.04, -0.002));
    for at in LAMPS {
        b.with(paint(0x4f7a72));
        b.cylinder(at + v(0.0, 0.16, 0.0), at + v(0.0, 1.10, 0.0), 0.006, 0.006, 5, false);
        b.push(Mat4::from_translation(at));
        b.lathe(&[(0.205, 0.0), (0.195, 0.020), (0.075, 0.110), (0.030, 0.165), (0.0, 0.170)], 18, false);
        b.with(Mat { emissive: 1.1, ..paint(0xffe2ae) });
        b.disc(0.012, 0.190, 18, false);
        b.with(Mat { emissive: 5.0, ..paint(0xffe0a4) }).blob(2, |d| v(0.0, 0.0, 0.0) + d * v(0.045, 0.055, 0.045));
        b.pop();
    }
    b.with(Mat { emissive: 3.0, ..paint(0xffe0a4) });
    for x in [-1.10f32, 0.0] {
        b.blob(1, |d| v(x, 3.352, 0.760) + d * 0.032);
    }
    b.finish()
}

/// A porcelain duck under an umbrella of its own. Its head is worn to a shine where everybody has touched
/// it on the way out. The head by itself, because it nods.
pub(super) fn duck(head: bool) -> Mesh {
    let mut b = Builder::new();
    let white = Mat { rough: 0.24, ..paint(0xfaf4e6) };
    if head {
        // Origin: the pin in its neck.
        b.with(Mat { rough: 0.16, ..paint(0xffe9b8) });
        b.blob(3, |d| v(0.0, 0.034, 0.010) + d * v(0.034, 0.033, 0.036));
        b.with(white).cylinder(v(0.0, -0.016, 0.0), v(0.0, 0.020, 0.004), 0.019, 0.021, 12, false);
        b.with(paint(0xf0942e));
        b.blob(2, |d| v(0.0, 0.027, 0.047) + d * v(0.019, 0.0075, 0.021));
        b.with(paint(0x2a2430));
        for s in [-1.0f32, 1.0] {
            b.blob(1, |d| v(s * 0.024, 0.042, 0.033) + d * 0.0055);
        }
        return b.finish();
    }
    b.with(white);
    b.blob(3, |d| v(0.0, 0.052, -0.012) + d * v(0.052, 0.050, 0.068) + Vec3::Y * 0.020 * smoothstep(0.3, 1.0, -d.z));
    b.blob(2, |d| v(0.0, 0.080, 0.036) + d * v(0.026, 0.028, 0.026));
    b.with(paint(0x5f8ab0));
    for s in [-1.0f32, 1.0] {
        b.blob(2, |d| v(s * 0.046, 0.058, -0.016) + d * v(0.013, 0.026, 0.042));
    }
    b.with(paint(0xc4392c)).tube(&(0..=12).map(|i| i as f32 / 12.0 * TAU).map(|a| v(a.cos() * 0.023, 0.099, 0.036 + a.sin() * 0.023)).collect::<Vec<_>>(), &[0.0055; 13], 6, 1.0, Vec3::Y, false);
    // Its umbrella, its dish, and what one is supposed to do.
    b.with(beams(0x8a5a38)).cylinder(v(-0.050, 0.030, 0.020), v(-0.040, 0.215, 0.020), 0.0035, 0.0035, 6, false);
    b.at(v(-0.034, 0.200, 0.020), Quat::from_rotation_z(-0.16));
    canopy(&mut b, 0.095, paint(0xd8402f));
    b.pop();
    b.with(Mat { rough: 0.3, ..paint(0x3f6f86) });
    b.push(Mat4::from_translation(v(0.105, 0.0, 0.030)));
    b.lathe(&[(0.0, 0.0), (0.028, 0.0), (0.046, 0.013), (0.042, 0.013), (0.0, 0.006)], 14, false);
    b.with(brass());
    for (x, z) in [(0.006f32, 0.004f32), (-0.012, -0.006), (0.004, -0.014)] {
        b.cylinder(v(x, 0.007, z), v(x, 0.0095, z), 0.010, 0.010, 9, true);
    }
    b.pop();
    b.at(v(0.0, 0.026, 0.092), Quat::from_rotation_x(-0.30));
    b.with(paint(0xf6eed8)).cube(Vec3::ZERO, v(0.066, 0.023, 0.0015), 0.0);
    b.with(paint(0x8a2a24));
    Hand::small(0.0155).write(&mut b, "TOUCH FOR", p2(0.0, 0.0085), 0.0022);
    Hand::small(0.0155).write(&mut b, "DRY FEET", p2(0.0, -0.0105), 0.0022);
    b.pop();
    b.finish()
}
