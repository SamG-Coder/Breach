//! The city that goes by. It is a round of 384 metres that begins and ends at the stop: shops, a park,
//! a bridge over the river, houses again. The tram stands still and the round is pulled past it.
//!
//! Three layers: the street itself goes by as fast as the tram does, the roofs behind it at half that
//! pace, the hills at a tenth. Each closes on itself, so nobody ever sees where it was joined.
//! Everything is measured from the surface of the street, x to the right of the tram.

use super::super::bills;
use super::super::block::*;
use super::whole::WIRE;
use crate::math::*;
use crate::mesh::*;
use crate::scene::Model;
use glam::{Mat4, Quat, Vec2, Vec3};
use std::sync::OnceLock;

/// How long the round is, and that of the roofs and of the hills.
pub(in crate::sets) const LOOP: f32 = 384.0;
const ROOFS: f32 = 300.0;
const HILLS: f32 = 480.0;
/// A piece of the street bed.
const BED: f32 = 32.0;

/// Kerbs and house fronts, right and left, and the middle of the other track.
const KERB: (f32, f32) = (2.15, -8.40);
const FRONT: (f32, f32) = (6.0, -11.6);
pub(super) const OTHER: f32 = -3.25;
/// How high the pavement lies.
pub(super) const PAVE: f32 = 0.14;
/// The river: the middle of the bridge, half the width of the water, and how far it lies below the street.
const RIVER: f32 = 234.0;
const BANK: f32 = 46.0;
/// How wide the strip between the water and the first houses is.
const QUAY: f32 = 9.5;
const WATER: f32 = -7.0;

/// Which layer something belongs to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Lane {
    Street,
    Roofs,
    Hills,
    /// Walks along the street by itself, so many metres a second towards the rear.
    Walks(f32),
}

impl Lane {
    /// How long it is, how fast it goes compared to the tram, and how far away one still sees it.
    fn round(self) -> (f32, f32, f32) {
        match self {
            Lane::Street | Lane::Walks(_) => (LOOP, 1.0, 165.0),
            Lane::Roofs => (ROOFS, 0.5, 150.0),
            Lane::Hills => (HILLS, 0.1, 240.0),
        }
    }
}

/// Something along the round: a model, and where it is `way` metres after the stop.
#[derive(Clone, Copy, Debug)]
pub(super) struct Thing {
    pub what: &'static str,
    pub x: f32,
    pub y: f32,
    pub way: f32,
    pub yaw: f32,
    pub lane: Lane,
}

impl Thing {
    /// Where it is, before (-) or behind the tram, when that has gone `gone` metres. Nothing if it is
    /// out of sight.
    pub fn at(&self, gone: f32, time: f32) -> Option<f32> {
        let (len, pace, far) = self.lane.round();
        let own = if let Lane::Walks(v) = self.lane { v * time } else { 0.0 };
        let z = (gone * pace - self.way + own + len * 0.5).rem_euclid(len) - len * 0.5;
        (z.abs() < far).then_some(z)
    }
}

// ---------------------------------------------------------------- The round

/// How wide each of the houses is, in the order of `houses`.
const WIDE: [f32; 12] = [8.4, 6.6, 10.2, 7.8, 12.0, 8.0, 9.0, 6.4, 10.0, 9.6, 8.8, 9.2];
const HOUSE: [&str; 12] = ["14 house 0", "14 house 1", "14 house 2", "14 house 3", "14 house 4", "14 house 5", "14 house 6", "14 house 7", "14 house 8", "14 house 9", "14 house 10", "14 house 11"];
const TREE: [&str; 3] = ["14 lime 0", "14 lime 1", "14 lime 2"];
const CAR: [&str; 4] = ["14 car 0", "14 car 1", "14 car 2", "14 car 3"];
pub(super) const WALKER: [&str; 5] = ["14 walker 0", "14 walker 1", "14 walker 2", "14 walker 3", "14 walker 4"];
pub(super) const WET: [&str; 5] = ["14 umbrella 0", "14 umbrella 1", "14 umbrella 2", "14 umbrella 3", "14 umbrella 4"];

/// Everything on the round.
pub(super) fn plan() -> &'static [Thing] {
    static PLAN: OnceLock<Vec<Thing>> = OnceLock::new();
    PLAN.get_or_init(lay)
}

fn lay() -> Vec<Thing> {
    let mut all: Vec<Thing> = vec![];
    let mut put = |what: &'static str, x: f32, y: f32, way: f32, yaw: f32, lane: Lane| all.push(Thing { what, x, y, way, yaw, lane });
    let (right, left) = (-PI * 0.5, PI * 0.5);
    let on_bridge = |way: f32| (way - RIVER).abs() < BANK;
    for i in 0..(LOOP / BED) as i32 {
        let way = BED * (i as f32 + 0.5);
        put(if on_bridge(way) { "14 bridge bed" } else { "14 street bed" }, 0.0, 0.0, way, 0.0, Lane::Street);
        put("14 wires", 0.0, 0.0, way, 0.0, Lane::Street);
    }
    // Houses on the right. Gaps: an alley, and the river.
    let mut row = |list: &[(usize, f32)], from: f32, x: f32, yaw: f32| {
        let mut way = from;
        for &(k, gap) in list {
            way += gap + WIDE[k] * 0.5;
            put(HOUSE[k], x, PAVE, way, yaw, Lane::Street);
            way += WIDE[k] * 0.5;
        }
        way
    };
    // The stop lies before number 10; the first house on the right begins 12 m behind it.
    let end = row(&[(10, 0.0), (0, 0.0), (3, 0.0), (1, 0.0), (5, 0.0), (2, 0.0), (7, 0.0), (4, 0.0), (6, 0.0), (11, 0.0), (9, 0.0), (8, 9.0), (0, 0.0), (5, 0.0), (10, 0.0), (1, 0.0), (3, 0.0), (6, 0.0), (11, 0.0)], -5.0, FRONT.0, right);
    debug_assert!(end < RIVER - BANK - QUAY, "the houses on the right stand on the quay: {end}");
    row(&[(4, 0.0), (7, 0.0), (2, 0.0), (11, 0.0), (0, 0.0), (9, 0.0), (5, 0.0), (6, 0.0), (1, 0.0), (8, 0.0)], RIVER + BANK + QUAY, FRONT.0, right);
    // On the left houses, a park, houses.
    row(&[(9, 0.0), (7, 0.0), (6, 0.0), (2, 0.0), (1, 0.0), (8, 0.0), (11, 0.0), (5, 0.0), (0, 0.0), (6, 0.0), (3, 0.0)], 2.6, FRONT.1, left);
    row(&[(4, 0.0)], 166.2, FRONT.1, left);
    row(&[(3, 0.0), (9, 0.0), (7, 0.0), (4, 0.0), (1, 0.0), (8, 0.0), (6, 9.0), (2, 0.0), (5, 0.0), (0, 0.0)], RIVER + BANK + QUAY, FRONT.1, left);
    put("14 park", -9.0, 0.0, 136.0, 0.0, Lane::Street);
    put("14 river", 0.0, 0.0, RIVER, 0.0, Lane::Street);
    // The stop, on the side of the doors.
    put("14 shelter", 4.55, PAVE, 0.6, right, Lane::Street);
    put("14 stop sign", 2.75, PAVE, 7.4, right, Lane::Street);
    put("14 pillar", 3.75, PAVE, -10.2, right, Lane::Street);
    put("14 letter box", 5.3, PAVE, 9.4, right, Lane::Street);
    for (k, way) in [22.0f32, 38.0, 54.0, 70.0, 86.0, 102.0, 150.0, 166.0, 294.0, 310.0, 326.0, 342.0, 358.0].into_iter().enumerate() {
        put(TREE[k % 3], KERB.1 - 0.95, PAVE, way, k as f32 * 1.3, Lane::Street);
    }
    for (k, way) in [30.0f32, 62.0, 94.0, 140.0, 172.0, 302.0, 334.0].into_iter().enumerate() {
        put(TREE[(k + 1) % 3], 3.0, PAVE, way, k as f32 * 2.1, Lane::Street);
    }
    for (k, (x, way)) in [(-20.0f32, 116.0f32), (-17.0, 128.0), (-34.0, 120.0), (-42.0, 134.0), (-19.0, 146.0), (-33.0, 154.0), (-46.0, 152.0), (-28.0, 162.0)].into_iter().enumerate() {
        put(TREE[k % 3], x, 0.0, way, k as f32 * 1.7, Lane::Street);
    }
    for (k, way) in [14.0f32, 19.5, 34.0, 48.5, 66.0, 81.0, 98.0, 176.0, 292.0, 299.0, 318.0, 347.0, 353.0].into_iter().enumerate() {
        put(CAR[k % 4], -7.45, 0.0, way, if k % 3 == 1 { 0.03 } else { 0.0 }, Lane::Street);
    }
    put("14 pillar", 3.75, PAVE, 117.0, right, Lane::Street);
    put("14 pillar", -9.6, PAVE, 306.0, left, Lane::Street);
    put("14 letter box", 5.55, PAVE, 74.0, right, Lane::Street);
    for (x, way, yaw) in [(5.45f32, 20.0f32, right), (5.45, 90.0, right), (-10.9, 60.0, left), (5.45, 330.0, right)] {
        put("14 bicycle", x, PAVE, way, yaw, Lane::Street);
    }
    // Whoever is on foot this morning: umbrellas if it rains, see `drawn`.
    for (k, (x, way, v)) in [(4.3f32, 26.0f32, 1.3f32), (4.9, 44.0, -1.2), (3.9, 46.0, -1.2), (4.6, 78.0, 1.5), (-10.4, 33.0, 1.3), (-10.0, 71.0, -1.4), (4.4, 106.0, -1.3), (-10.6, 96.0, 1.2), (4.7, 160.0, 1.4), (-6.8, 218.0, -1.3), (2.85, 246.0, 1.3), (4.5, 300.0, -1.2), (-10.2, 322.0, 1.4), (4.1, 340.0, 1.3), (4.8, 352.0, -1.4)].into_iter().enumerate() {
        put(WALKER[k % 5], x, PAVE, way, if v > 0.0 { PI } else { 0.0 }, Lane::Walks(v));
    }
    for i in 0..3 {
        let way = ROOFS * (i as f32 + 0.5) / 3.0;
        put(["14 roofs 0", "14 roofs 1", "14 roofs 2"][i], 0.0, 0.0, way, 0.0, Lane::Roofs);
    }
    put("14 hills 0", 0.0, 0.0, HILLS * 0.25, 0.0, Lane::Hills);
    put("14 hills 1", 0.0, 0.0, HILLS * 0.75, 0.0, Lane::Hills);
    all
}

// ---------------------------------------------------------------- The street

pub(in crate::sets) const SETTS: u32 = 0xc3c2c4;
pub(in crate::sets) const SLABS: u32 = 0xb4ada0;

/// Something that shines when it is wet: see `fs_wet` in water.wgsl, which goes by the roughness.
pub(in crate::sets) fn soaked(m: Mat) -> Mat {
    Mat { rough: 0.13, ..m }
}

/// Cobbles from corner to corner. `k` is chosen so that a piece of 32 m ends where the next begins.
fn cobbles(b: &mut Builder, x: (f32, f32), z: (f32, f32), y: f32, k: f32) {
    // In pieces, so that far away the grain does not swim.
    let n = ((z.1 - z.0) / 8.0).round().max(1.0) as i32;
    for i in 0..n {
        let (a, c) = (lerp(z.0, z.1, i as f32 / n as f32), lerp(z.0, z.1, (i + 1) as f32 / n as f32));
        let q = [(x.0, c), (x.1, c), (x.1, a), (x.0, a)].map(|q| b.vert(v(q.0, y, q.1), Vec3::Y, p2(q.0, q.1) * k));
        b.quad_idx(q[0], q[1], q[2], q[3]);
    }
}

fn flat(b: &mut Builder, x: (f32, f32), z: (f32, f32), y: f32) {
    b.quad(v(x.0, y, z.1), v(x.1, y, z.1), v(x.1, y, z.0), v(x.0, y, z.0));
}

/// Two rails with the groove beside them, `mid` being the middle of the track, and finer setts between.
fn track(b: &mut Builder, mid: f32, half: f32, k: f32) {
    b.with(soaked(Mat::hex(0xa9aab2, layer::COBBLE, 0.8)));
    cobbles(b, (mid - 0.68, mid + 0.68), (-half, half), 0.004, k * 1.5);
    for s in [-1.0f32, 1.0] {
        let x = mid + s * 0.7175;
        b.with(paint(0x5a5f66));
        flat(b, (x - 0.075, x + 0.075), (-half, half), 0.006);
        b.with(shiny(0xc2c8cc, 0.24));
        flat(b, (x - 0.032 + s * 0.012, x + 0.032 + s * 0.012), (-half, half), 0.010);
    }
}

/// A pavement of slabs between `x.0` and `x.1`, with its kerb on the side of `kerb`.
fn pavement(b: &mut Builder, x: (f32, f32), kerb: f32, half: f32) {
    b.with(soaked(paint(SLABS)));
    flat(b, x, (-half, half), PAVE);
    b.with(paint(SLABS).tint(0.70));
    let n = (half * 2.0 / 0.8) as i32;
    for i in 0..n {
        let z = -half + 0.8 * i as f32;
        flat(b, x, (z - 0.008, z + 0.008), PAVE + 0.003);
    }
    let m = ((x.1 - x.0) / 0.8).round() as i32;
    for i in 1..m {
        let q = lerp(x.0, x.1, i as f32 / m as f32);
        flat(b, (q - 0.008, q + 0.008), (-half, half), PAVE + 0.003);
    }
    b.with(paint(0xc9c4b8)).cube(v(kerb, PAVE * 0.5 - 0.09, 0.0), v(0.085, PAVE * 0.5 + 0.095, half), 0.0);
}

/// Thirty-two metres of street without anything on it.
fn street_bed() -> Mesh {
    let mut b = Builder::new();
    let half = BED * 0.5;
    // Twenty-five repeats of the stones on one piece.
    let k = 25.0 / (BED * 0.52);
    b.with(soaked(Mat::hex(SETTS, layer::COBBLE, 0.8)));
    cobbles(&mut b, (KERB.1, KERB.0), (-half, half), 0.0, k);
    track(&mut b, 0.0, half, k);
    track(&mut b, OTHER, half, k);
    // Gutters.
    b.with(soaked(paint(0x8f9299)));
    flat(&mut b, (KERB.0 - 0.42, KERB.0), (-half, half), 0.005);
    flat(&mut b, (KERB.1, KERB.1 + 0.42), (-half, half), 0.005);
    pavement(&mut b, (KERB.0, FRONT.0 + 0.5), KERB.0 + 0.085, half);
    pavement(&mut b, (FRONT.1 - 0.5, KERB.1), KERB.1 - 0.085, half);
    for z in [-11.0f32, 5.0] {
        for x in [KERB.0 - 0.24, KERB.1 + 0.24] {
            b.with(paint(0x5a6064)).cube(v(x, 0.006, z), v(0.16, 0.006, 0.26), 0.0);
            b.with(paint(0x3f464a));
            for i in 0..5 {
                flat(&mut b, (x - 0.12, x + 0.12), (z - 0.215 + 0.1 * i as f32, z - 0.180 + 0.1 * i as f32), 0.0135);
            }
        }
    }
    b.finish()
}

/// The same on the bridge: narrower, with a parapet, lamps, and nothing on either side.
fn bridge_bed() -> Mesh {
    let mut b = Builder::new();
    let half = BED * 0.5;
    let k = 25.0 / (BED * 0.52);
    let (r, l) = (3.55, -7.25);
    b.with(soaked(Mat::hex(SETTS, layer::COBBLE, 0.8)));
    cobbles(&mut b, (-5.75, KERB.0), (-half, half), 0.0, k);
    track(&mut b, 0.0, half, k);
    track(&mut b, OTHER, half, k);
    pavement(&mut b, (KERB.0, r), KERB.0 + 0.085, half);
    pavement(&mut b, (l, -5.75), -5.75 - 0.085, half);
    let rail = railing();
    for (x, out) in [(r, 1.0f32), (l, -1.0)] {
        b.with(paint(0xc9c4b8)).cube(v(x + out * 0.10, -0.32, 0.0), v(0.22, 0.52, half), 0.0);
        for i in 0..8 {
            b.mesh.append(&rail, Mat4::from_translation(v(x + out * 0.05, 0.20, -half + 2.0 + 4.0 * i as f32)));
        }
        for z in [-8.0f32, 8.0] {
            b.with(courses(0xb9b0a0)).cube(v(x + out * 0.05, 0.62, z), v(0.24, 0.52, 0.24), 0.0);
            b.with(paint(0xc9c4b8)).cube(v(x + out * 0.05, 1.17, z), v(0.29, 0.05, 0.29), 0.0);
            b.push(Mat4::from_translation(v(x + out * 0.05, 1.20, z)));
            candelabra(&mut b);
            b.pop();
        }
        // The side of the deck, with rivets nobody counts.
        b.with(paint(0x55777a)).cube(v(x + out * 0.26, -1.30, 0.0), v(0.10, 0.62, half), 0.0);
        b.with(paint(0x486669));
        for i in 0..16 {
            b.cube(v(x + out * 0.37, -1.30, -half + 1.0 + 2.0 * i as f32), v(0.03, 0.58, 0.06), 0.0);
        }
    }
    b.finish()
}

/// Three lamps on one stem.
pub(in crate::sets) fn candelabra(b: &mut Builder) {
    b.with(paint(0x4d6a6e));
    b.lathe(&[(0.13, 0.0), (0.10, 0.10), (0.052, 0.22), (0.040, 1.9), (0.060, 1.94), (0.034, 2.0), (0.028, 2.42)], 10, false);
    for s in [-1.0f32, 1.0] {
        b.tube(&[v(0.0, 1.95, 0.0), v(0.0, 1.90, s * 0.22), v(0.0, 2.02, s * 0.36), v(0.0, 2.14, s * 0.36)], &[0.022, 0.019, 0.017, 0.017], 6, 1.0, Vec3::X, true);
    }
    for (y, z) in [(2.55f32, 0.0f32), (2.26, -0.36), (2.26, 0.36)] {
        b.with(lamp(0xffe9c0, 7.0)).blob(2, |d| v(0.0, y, z) + d * 0.125);
        b.with(paint(0x4d6a6e)).lathe_at(v(0.0, y, z), &[(0.075, 0.095), (0.020, 0.150), (0.0, 0.175)], 8);
    }
}

/// The wires over both tracks, and at the far end of the piece the mast that holds them.
fn wires() -> Mesh {
    let mut b = Builder::new();
    let half = BED * 0.5;
    let x = 2.72;
    b.with(paint(0x5a6d70));
    b.cylinder(v(x, 0.0, -half), v(x, 7.1, -half), 0.095, 0.062, 9, true);
    b.push(Mat4::from_translation(v(x, PAVE, -half)));
    b.lathe(&[(0.17, 0.0), (0.17, 0.42), (0.13, 0.50), (0.12, 0.92), (0.095, 0.98)], 9, true);
    b.pop();
    b.blob(1, |d| v(x, 7.18, -half) + d * 0.10);
    // The arm reaches over both tracks and is hung from the top.
    b.tube(&[v(x, 5.85, -half), v(OTHER - 0.4, 5.75, -half)], &[0.036, 0.026], 7, 1.0, Vec3::Y, true);
    b.tube(&[v(x, 7.0, -half), v(-1.2, 5.84, -half)], &[0.011; 2], 4, 1.0, Vec3::Y, false);
    b.tube(&[v(x, 7.0, -half), v(OTHER, 5.79, -half)], &[0.011; 2], 4, 1.0, Vec3::Y, false);
    // A lamp on the other side, for people on foot.
    b.tube(&[v(x, 4.2, -half), v(x + 0.30, 4.62, -half), v(x + 0.85, 4.70, -half)], &[0.030, 0.026, 0.022], 7, 1.0, Vec3::Z, true);
    b.push(Mat4::from_translation(v(x + 0.85, 4.40, -half)));
    b.lathe(&[(0.225, 0.0), (0.205, 0.05), (0.085, 0.19), (0.040, 0.28), (0.0, 0.30)], 14, false);
    b.with(lamp(0xffe9c0, 9.0));
    b.lathe(&[(0.0, -0.085), (0.090, -0.060), (0.130, 0.0), (0.130, 0.02)], 12, false);
    b.pop();
    b.with(paint(0x47525a));
    for q in [0.0f32, OTHER] {
        b.cylinder(v(q, WIRE + 0.05, -half), v(q, 5.80, -half), 0.012, 0.012, 5, false);
        b.with(paint(0xd9cbb0)).cylinder(v(q, 5.45, -half), v(q, 5.60, -half), 0.034, 0.034, 7, true);
        b.with(paint(0x47525a));
        let sag = |t: f32, d: f32, y: f32| v(q, y - 4.0 * d * t * (1.0 - t), lerp(-half, half, t));
        let run: Vec<Vec3> = (0..=8).map(|i| sag(i as f32 / 8.0, 0.05, WIRE)).collect();
        b.tube(&run, &[0.011; 9], 4, 1.0, Vec3::Y, false);
        let hang: Vec<Vec3> = (0..=10).map(|i| sag(i as f32 / 10.0, 0.42, 5.78)).collect();
        b.tube(&hang, &[0.0085; 11], 4, 1.0, Vec3::Y, false);
        for i in 1..5 {
            let t = i as f32 / 5.0;
            b.beam(sag(t, 0.05, WIRE), sag(t, 0.42, 5.78), 0.007, 0.007, Vec3::X, 0.0);
        }
    }
    b.finish()
}

// ---------------------------------------------------------------- Houses

/// A dozen of them; the street makes do with that.
fn houses() -> Vec<Mesh> {
    let shop = |name, goods, paint, ink, awning, right| Ground::Shop(Shop { name, goods, paint, ink, awning, right, lit: 0.34, card: "OPEN" });
    let d = House::default();
    let list = [
        House { floors: 3, bays: 3, color: 0xf0dfba, balconies: true, tile: 0x5f6f80, ground: shop("CRUMB", Goods::Bread, 0x2f5f54, 0xf6e6c4, Some((0xd9593a, 0xf4ede0)), true), ..d },
        House { floors: 3, bays: 2, skin: Skin::Brick, color: 0xb4634a, top: Top::Steps, tile: 0xb9684a, sash: Sash::Grid, ground: Ground::Door(0x2f5f54, "9"), ..d },
        House { floors: 3, bays: 4, color: 0xbfd0cc, tile: 0x5f6f80, ground: shop("MAPS, OLD AND NEW", Goods::Books, 0x35506a, 0xf4e2b8, None, false), ..d },
        House { floors: 2, bays: 3, color: 0xe2ab8c, top: Top::Eaves, tile: 0xb9684a, shutters: Some(0x4f7a6c), ground: shop("FERN & FELLOW", Goods::Flowers, 0x4f7a5a, 0xfff1d6, Some((0x4f8a72, 0xf4ede0)), true), ..d },
        House { floors: 4, bays: 5, skin: Skin::Stone, color: 0xd6ccb8, top: Top::Flat, storey: 3.2, ground: shop("TIN MOON CAFE", Goods::Tables, 0x7a3a34, 0xf4d99a, Some((0x7a3a34, 0xecd9b0)), false), ..d },
        House { floors: 3, bays: 3, skin: Skin::Brick, color: 0x9a5a48, tile: 0x54636f, sash: Sash::Two, ground: shop("HATS, MOSTLY", Goods::Hats, 0x3f3f5c, 0xf4d99a, None, true), ..d },
        House { floors: 2, bays: 3, color: 0xe6c588, top: Top::Eaves, tile: 0xa85c42, shutters: Some(0x55796e), sash: Sash::Grid, ground: Ground::Door(0x8a3a36, "22"), ..d },
        House { floors: 4, bays: 2, color: 0xb7c4a4, top: Top::Steps, tile: 0x5f6f80, ground: shop("TEA", Goods::Tea, 0x4a5a48, 0xf4e2b8, None, true), ..d },
        House { floors: 3, bays: 4, skin: Skin::Brick, color: 0xc4835a, top: Top::Flat, sash: Sash::Two, ground: Ground::Shut(0x6f8a94), ..d },
        House { floors: 4, bays: 4, color: 0xeee6d6, balconies: true, tile: 0x5f6f80, ground: Ground::Door(0x35506a, "31"), ..d },
        House { floors: 3, bays: 3, skin: Skin::Stone, color: 0xcfc0a4, tile: 0x5a6a72, ground: shop("MARROW'S STAMPS", Goods::Stamps, 0x5a4a6a, 0xf4e2b8, Some((0x6a5a80, 0xf0e4c8)), false), ..d },
        House { floors: 2, bays: 4, color: 0xd8dcc4, top: Top::Eaves, tile: 0xb9684a, shutters: Some(0x9a4a3a), ground: shop("GREENS", Goods::Fruit, 0x6a7a3c, 0xfff1d6, Some((0xe0a83c, 0xf4ede0)), true), ..d },
    ];
    list.into_iter().enumerate().map(|(i, h)| house(&House { wide: WIDE[i], seed: 200 + i as u64, home: 0.42, ..h }).whole()).collect()
}

/// A row of houses one only sees from afar: walls with windows painted on them. It is `len` long and
/// looks along +Z, with the foot of its walls at 0.
pub(in crate::sets) fn terrace(b: &mut Builder, len: f32, r: &mut Rng, tall: f32) {
    let walls = [0xe4d6b6, 0xc7cfc4, 0xd9b494, 0xb87a60, 0xcdc4b0, 0xb4c2c0, 0xdcc48c];
    let roofs = [0x64737f, 0xb06a4e, 0x586772, 0xa85e46];
    let mut x = -len * 0.5;
    while x < len * 0.5 - 4.0 {
        let w = r.range(7.0, 12.5).min(len * 0.5 - x);
        let h = tall * r.range(0.78, 1.18);
        let c = walls[r.below(7)];
        let mid = x + w * 0.5;
        b.with(lime(c)).cube(v(mid, h * 0.5 - 1.0, -4.0), v(w * 0.5, h * 0.5 + 1.0, 4.0), 0.0);
        let up = r.range(2.2, 3.4);
        b.with(paint(roofs[r.below(4)]));
        let q = |x: f32, y: f32, z: f32| v(mid + x * w * 0.5, h + y, z);
        if r.chance(0.7) {
            b.quad(q(-1.04, -0.1, 0.35), q(1.04, -0.1, 0.35), q(1.04, up, -3.8), q(-1.04, up, -3.8));
            b.quad(q(1.04, -0.1, -8.0), q(-1.04, -0.1, -8.0), q(-1.04, up, -3.8), q(1.04, up, -3.8));
            b.with(lime(c));
            b.tri3(q(1.0, 0.0, 0.0), q(1.0, 0.0, -8.0), q(1.0, up, -3.8));
            b.tri3(q(-1.0, 0.0, -8.0), q(-1.0, 0.0, 0.0), q(-1.0, up, -3.8));
        } else {
            b.quad(q(-1.0, 0.0, 0.1), q(1.0, 0.0, 0.1), q(1.0, up, -1.0), q(-1.0, up, -1.0));
            b.quad(q(-1.0, up, -1.0), q(1.0, up, -1.0), q(1.0, up, -8.0), q(-1.0, up, -8.0));
        }
        for _ in 0..1 + r.below(2) {
            let cx = mid + r.s() * w * 0.4;
            b.with(paint(0xa56e58)).cube(v(cx, h + up * 0.7 + 0.7, -3.0 + r.s()), v(0.35, 1.1, 0.35), 0.0);
        }
        let (nx, ny) = ((w / 2.4).round() as i32, ((h - 1.2) / 3.1).floor() as i32);
        for j in 0..ny {
            for i in 0..nx {
                let c = p2(mid + ((i as f32 + 0.5) / nx as f32 - 0.5) * w, 1.9 + 3.1 * j as f32);
                b.with(glass(r.chance(0.35).then_some((0xffcf8a, 0.8))));
                bills::field(b, (c.x - 0.55, c.x + 0.55), (c.y - 0.85, c.y + 0.85), 0.03);
            }
        }
        x += w;
    }
}

/// The river from bank to bank, with whatever swims in it and stands along it.
fn river() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(77);
    let far = 150.0;
    // Water is always wet: the shader mirrors it whatever the weather.
    b.with(Mat { rough: 0.05, ..paint(0x5f8f94) });
    let n = 10;
    for i in 0..n {
        flat(&mut b, (lerp(-far, far, i as f32 / n as f32), lerp(-far, far, (i + 1) as f32 / n as f32)), (-BANK, BANK), WATER);
    }
    for _ in 0..150 {
        let (x, z) = (r.s() * far * 0.95, r.s() * BANK * 0.94);
        let (l, t) = (r.range(1.0, 4.6), r.range(0.05, 0.16));
        b.with(Mat { rough: 0.05, emissive: 0.05, ..paint([0x8fbdbf, 0x4d7a82, 0xb4d4d2][r.below(3)]) });
        b.quad(v(x - l, WATER + 0.02, z), v(x, WATER + 0.02, z + t), v(x + l, WATER + 0.02, z), v(x, WATER + 0.02, z - t));
    }
    for (z, yaw) in [(BANK, PI), (-BANK, 0.0)] {
        // Walls of the quay, a strip of paving, a row of houses on each side of the street.
        for (x0, x1) in [(-far, -7.4), (3.75, far)] {
            let (mid, half) = ((x0 + x1) * 0.5, (x1 - x0) * 0.5);
            b.at(v(mid, 0.0, z), turn(yaw));
            b.with(courses(0xb0a792));
            b.quad(v(-half, WATER - 1.0, 0.0), v(half, WATER - 1.0, 0.0), v(half, PAVE, 0.0), v(-half, PAVE, 0.0));
            b.with(paint(0xd0c9ba)).cube(v(0.0, PAVE + 0.10, -0.2), v(half, 0.16, 0.30), 0.0);
            b.with(paint(SLABS)).quad(v(-half, PAVE, 0.0), v(half, PAVE, 0.0), v(half, PAVE, -QUAY), v(-half, PAVE, -QUAY));
            // Steps down to where the boats used to leave.
            b.with(paint(0xc2baa8));
            for i in 0..9 {
                b.cube(v(half * 0.35 + 0.5 * i as f32, WATER + 3.6 - 0.42 * i as f32, 0.55), v(0.26, 0.21, 0.55), 0.0);
            }
            b.pop();
            let edge = if x0 < 0.0 { -FRONT.1 + 9.4 } else { FRONT.0 + 9.4 };
            let len = far - edge;
            b.at(v(if x0 < 0.0 { -(edge + len * 0.5) } else { edge + len * 0.5 }, PAVE, z + z.signum() * QUAY), turn(yaw));
            terrace(&mut b, len, &mut r, 12.5);
            b.pop();
        }
    }
    // Another bridge, further down, for people who took the wrong one.
    for (x, w) in [(112.0f32, 4.0f32), (-124.0, 5.0)] {
        b.with(courses(0xbcb29c)).cube(v(x, -0.7, 0.0), v(w, 0.75, BANK), 0.0);
        for i in 0..5 {
            let z = -BANK + BANK * 2.0 * i as f32 / 4.0;
            b.cube(v(x, WATER * 0.5 - 0.6, z), v(w, -WATER * 0.5, 1.6), 0.0);
        }
        for i in 0..4 {
            // Arches, seen from both sides.
            let (z0, z1) = (-BANK + 23.0 * i as f32 + 1.6, -BANK + 23.0 * (i + 1) as f32 - 1.6);
            for s in [-1.0f32, 1.0] {
                for k in 0..8 {
                    let f = |t: f32| { let a = PI * (1.0 - t); v(x + s * w, WATER + 2.2 + a.sin() * 3.6, lerp(z0, z1, 0.5 + a.cos() * 0.5)) };
                    let (p, q) = (f(k as f32 / 8.0), f((k + 1) as f32 / 8.0));
                    let c = [p, q, q.with_y(-1.4), p.with_y(-1.4)];
                    if s < 0.0 { b.quad(c[0], c[1], c[2], c[3]) } else { b.quad(c[1], c[0], c[3], c[2]) }
                }
            }
        }
        for i in 0..7 {
            b.with(lamp(0xffe9c0, 6.0));
            b.blob(1, |d| v(x, 3.4, -BANK + 7.0 + 13.0 * i as f32) + d * 0.32);
            b.with(paint(0x4d6a6e)).cube(v(x, 1.6, -BANK + 7.0 + 13.0 * i as f32), v(0.06, 1.6, 0.06), 0.0);
        }
    }
    boat(&mut b, v(26.0, WATER, -14.0), 0.35, 0x3f6f8a, 15.0);
    boat(&mut b, v(-46.0, WATER, 16.0), PI - 0.2, 0xb5523c, 18.0);
    boat(&mut b, v(70.0, WATER, 24.0), 2.9, 0x55796e, 12.0);
    b.finish()
}

/// A barge that has all day. Its bow points along +X.
pub(in crate::sets) fn boat(b: &mut Builder, at: Vec3, yaw: f32, c: u32, len: f32) {
    b.at(at, turn(yaw));
    let l = len * 0.5;
    b.push(Mat4::from_rotation_x(-PI * 0.5));
    let hull = [p2(-l, -1.7), p2(l * 0.72, -1.9), p2(l * 0.94, -1.1), p2(l, 0.0), p2(l * 0.94, 1.1), p2(l * 0.72, 1.9), p2(-l, 1.7)];
    b.with(paint(c)).prism(&hull, -0.4, 1.0);
    b.with(paint(0xf0e6cf)).prism(&hull.map(|q| q * 1.012), 0.80, 1.06);
    b.with(paint(0x9a7a58)).prism(&hull.map(|q| q * 0.93), 0.9, 1.08);
    b.pop();
    b.with(paint(0xf0e6cf)).cube(v(-l * 0.62, 2.0, 0.0), v(l * 0.24, 0.95, 1.25), 0.05);
    b.with(paint(c).tint(1.15)).cube(v(-l * 0.62, 3.02, 0.0), v(l * 0.28, 0.08, 1.45), 0.02);
    b.with(glass(Some((0xffcf8a, 0.9))));
    for s in [-1.0f32, 1.0] {
        b.at(v(-l * 0.62, 2.15, s * 1.26), turn(if s > 0.0 { 0.0 } else { PI }));
        for x in [-0.55f32, 0.0, 0.55] {
            bills::field(b, (x * l * 0.28 - 0.32, x * l * 0.28 + 0.32), (-0.3, 0.42), 0.0);
        }
        b.pop();
    }
    b.with(paint(0x8a6a4c));
    for i in 0..3 {
        b.cube(v(-l * 0.18 + l * 0.30 * i as f32, 1.25, 0.0), v(l * 0.12, 0.32, 1.1), 0.03);
    }
    b.pop();
}

/// Sixty metres of park on the left: a fence, grass, a path, and a bandstand without a band.
fn park() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(31);
    let half = 30.0;
    b.with(paint(0x8f9a58));
    flat(&mut b, (-47.0, 0.0), (-half, half), 0.02);
    for _ in 0..60 {
        let (x, z, s) = (-r.f() * 45.0 - 1.0, r.s() * (half - 1.0), r.range(0.5, 2.2));
        b.with(paint([0x9fa85e, 0x818e50, 0xb0a458, 0xc99a48][r.below(4)]));
        b.quad(v(x - s, 0.03, z), v(x, 0.03, z + s * 0.6), v(x + s, 0.03, z), v(x, 0.03, z - s * 0.6));
    }
    b.with(paint(0xd2c19c));
    flat(&mut b, (-47.0, 0.0), (-2.0, 2.0), 0.035);
    b.push(Mat4::from_translation(v(-24.0, 0.036, 0.0)));
    b.disc(0.0, 8.5, 28, true);
    b.pop();
    let rail = railing();
    for i in 0..15 {
        let z = -half + 2.0 + 4.0 * i as f32;
        if z.abs() > 2.5 {
            b.mesh.append(&rail, Mat4::from_translation(v(-0.2, 0.02, z)));
        }
    }
    // The bandstand.
    b.push(Mat4::from_translation(v(-24.0, 0.0, 0.0)));
    b.with(courses(0xc2b8a2)).lathe(&[(4.3, 0.0), (4.3, 0.75), (0.0, 0.75)], 8, true);
    b.with(paint(0xf0e6cf));
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU;
        b.cylinder(v(a.cos() * 3.8, 0.75, a.sin() * 3.8), v(a.cos() * 3.8, 3.9, a.sin() * 3.8), 0.085, 0.070, 8, false);
        let q = (i + 1) as f32 / 8.0 * TAU;
        b.beam(v(a.cos() * 3.8, 1.6, a.sin() * 3.8), v(q.cos() * 3.8, 1.6, q.sin() * 3.8), 0.05, 0.07, Vec3::Y, 0.0);
        b.beam(v(a.cos() * 3.8, 3.9, a.sin() * 3.8), v(q.cos() * 3.8, 3.9, q.sin() * 3.8), 0.10, 0.28, Vec3::Y, 0.0);
    }
    b.with(paint(0x6fa392)).lathe(&[(4.6, 3.95), (4.35, 4.25), (2.9, 5.0), (1.2, 5.7), (0.42, 6.05), (0.0, 7.1)], 8, true);
    b.with(paint(0x5a8a7c)).lathe(&[(4.6, 3.95), (0.0, 4.6)].iter().rev().map(|q| (q.0, q.1)).collect::<Vec<_>>(), 8, true);
    b.pop();
    for z in [-12.0f32, -7.0, 8.0, 14.0] {
        b.at(v(-4.2, 0.0, z), turn(PI * 0.5));
        b.with(boards(0x8a6a4c)).cube(v(0.0, 0.45, 0.0), v(0.80, 0.025, 0.20), 0.0);
        b.cube(v(0.0, 0.75, -0.20), v(0.80, 0.14, 0.02), 0.0);
        b.with(paint(0x4d6a6e));
        for x in [-0.65f32, 0.65] {
            b.cube(v(x, 0.30, -0.05), v(0.03, 0.30, 0.18), 0.0);
        }
        b.pop();
    }
    // Houses on the far side of it.
    b.at(v(-47.0, 0.0, 0.0), turn(PI * 0.5));
    terrace(&mut b, half * 2.0, &mut r, 13.0);
    b.pop();
    b.finish()
}

/// A hundred metres of roofs behind the houses, on both sides. They stand where the street never comes.
fn roofs(seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    for s in [-1.0f32, 1.0] {
        b.at(v(s * 92.0, 0.0, 0.0), turn(-s * PI * 0.5));
        terrace(&mut b, 100.0, &mut r, 17.0);
        b.pop();
        // Something taller, now and then.
        let (z, x) = (r.s() * 30.0, s * 104.0);
        match (seed as usize + (s > 0.0) as usize) % 4 {
            0 => {
                // A tower with a clock that is five minutes slow. The whole city lives by it.
                b.with(courses(0xc2a98a)).cube(v(x, 17.0, z), v(3.4, 18.0, 3.4), 0.0);
                b.with(paint(0xe6dcc4)).cube(v(x, 35.4, z), v(3.9, 0.5, 3.9), 0.0);
                b.with(paint(0x6fa392));
                b.at(v(x, 35.8, z), turn(PI * 0.25));
                b.lathe(&[(5.0, 0.0), (3.4, 3.0), (1.5, 5.5), (1.3, 7.4), (0.0, 13.0)], 4, true);
                b.pop();
                b.at(v(x - s * 3.45, 31.0, z), turn(-s * PI * 0.5));
                dial(&mut b, 2.2, 8.25, 0x8a6a4c, 0.25);
                b.pop();
            }
            1 => {
                b.with(courses(0xa86a52)).cylinder(v(x, 0.0, z), v(x, 38.0, z), 2.1, 1.35, 12, true);
                b.with(paint(0xe6dcc4)).cylinder(v(x, 33.0, z), v(x, 34.4, z), 1.62, 1.60, 12, false);
            }
            2 => {
                b.with(paint(0x7f959a));
                b.cylinder(v(x, 0.0, z), v(x, 21.0, z), 10.0, 10.0, 20, true);
                b.with(paint(0x6a8086));
                for i in 0..10 {
                    let a = i as f32 / 10.0 * TAU;
                    b.beam(v(x + a.cos() * 10.6, 0.0, z + a.sin() * 10.6), v(x + a.cos() * 10.6, 25.0, z + a.sin() * 10.6), 0.35, 0.35, Vec3::X, 0.0);
                }
            }
            _ => {
                // Flats from the year everybody was in a hurry.
                b.with(lime(0xd3cdc0)).cube(v(x, 20.0, z), v(6.0, 21.0, 11.0), 0.0);
                for j in 0..12 {
                    for i in 0..8 {
                        b.at(v(x - s * 6.05, 3.0 + 3.1 * j as f32, z - 8.75 + 2.5 * i as f32), turn(-s * PI * 0.5));
                        b.with(glass(r.chance(0.3).then_some((0xffe2b0, 0.8))));
                        bills::field(&mut b, (-0.85, 0.85), (-0.8, 0.8), 0.0);
                        b.pop();
                    }
                }
            }
        }
    }
    b.finish()
}

/// The hills on both sides, as a theatre would do them: flats, one behind the other, paler and paler.
fn hills(seed: u64) -> Mesh {
    let mut b = Builder::new();
    let half = HILLS * 0.25;
    for s in [-1.0f32, 1.0] {
        for (k, (x, c, low, high)) in [(196.0f32, 0x9db4b6u32, 20.0f32, 30.0f32), (184.0, 0x89a6a4, 11.0, 24.0), (172.0, 0x7d9a8c, 5.0, 15.0)].into_iter().enumerate() {
            b.with(paint(c));
            let n = 48;
            let ridge = |i: i32| {
                let t = i as f32 / n as f32;
                // It ends as high as it begins, or the next one would not fit.
                let a = (t + seed as f32 * 0.5) * TAU;
                let q = 0.5 + 0.5 * ((a + k as f32 * 1.7 + s).sin() * 0.6 + (a * 3.0 + k as f32 * 2.3 - s * 0.7).sin() * 0.25 + (a * 7.0 + k as f32).sin() * 0.10);
                v(s * x, low + (high - low) * q, lerp(-half, half, t))
            };
            for i in 0..n {
                let (p, q) = (ridge(i), ridge(i + 1));
                let c = [p.with_y(-12.0), q.with_y(-12.0), q, p];
                if s < 0.0 { b.quad(c[1], c[0], c[3], c[2]) } else { b.quad(c[0], c[1], c[2], c[3]) }
            }
        }
        // Houses that have climbed up to where the air is better.
        let mut r = Rng::new(seed * 7 + (s > 0.0) as u64);
        for _ in 0..42 {
            let (z, y) = (r.s() * half * 0.96, r.range(1.0, 10.0));
            let (w, h) = (r.range(1.4, 3.0), r.range(2.0, 4.2));
            b.at(v(s * (171.4 - y * 0.02), y, z), turn(-s * PI * 0.5));
            b.with(paint([0xe0d6c0, 0xd0c4b0, 0xc9a890][r.below(3)]));
            bills::field(&mut b, (-w, w), (0.0, h), 0.0);
            b.with(paint([0x9a7468, 0x7a8890][r.below(2)]));
            bills::patch(&mut b, &[p2(-w * 1.1, h), p2(w * 1.1, h), p2(w * 0.7, h + 1.5), p2(-w * 0.7, h + 1.5)], 0.01);
            b.with(glass(Some((0xffcf8a, 1.0))));
            bills::field(&mut b, (-w * 0.45, -w * 0.10), (h * 0.35, h * 0.70), 0.02);
            b.pop();
        }
    }
    b.finish()
}

// ---------------------------------------------------------------- The stop

/// A roof of glass on iron, 4.2 m long, with a bench and the big poster. It looks along +Z, and the
/// back of it is at -0.70. The poster is on the right of whoever sits there and has a lamp of its own.
pub(in crate::sets) fn shelter() -> Mesh {
    let mut b = Builder::new();
    let (w, d, h) = (2.1, 0.70, 2.42);
    let iron = paint(0x33706a);
    b.with(iron);
    for x in [-w, -w / 3.0, w / 3.0, w] {
        b.cube(v(x, h * 0.5, -d), v(0.035, h * 0.5, 0.035), 0.0);
        b.tube(&[v(x, h - 0.35, -d), v(x, h - 0.05, -d + 0.12), v(x, h + 0.10, -d + 0.45), v(x, h + 0.08, d * 0.9)], &[0.028, 0.028, 0.026, 0.020], 6, 1.0, Vec3::X, true);
    }
    b.cube(v(-w, h * 0.5, d * 0.55), v(0.035, h * 0.5, 0.035), 0.0);
    for (y, z) in [(h + 0.105, -d + 0.45), (h + 0.085, d * 0.9), (h - 0.30, -d)] {
        b.cube(v(0.0, y, z), v(w + 0.06, 0.022, 0.030), 0.0);
    }
    b.cube(v(0.0, 0.42, -d), v(w, 0.022, 0.022), 0.0);
    b.cube(v(0.0, 1.32, -d), v(w, 0.014, 0.018), 0.0);
    // A board with the name of the stop along the front.
    b.with(iron).cube(v(0.0, h + 0.24, d * 0.92), v(1.55, 0.135, 0.030), 0.01);
    for (z, yaw) in [(d * 0.92 + 0.032, 0.0f32), (d * 0.92 - 0.032, PI)] {
        b.at(v(0.0, h + 0.24, z), turn(yaw));
        b.with(paint(0xf4e2b8));
        bills::Hand::sign(0.165).write(&mut b, "LONG HILL", p2(0.18, 0.0), 0.0);
        bills::oval(&mut b, p2(-1.05, 0.0), Vec2::splat(0.105), 0.0);
        b.with(iron);
        bills::Hand::heavy(0.115).write(&mut b, "14", p2(-1.05, 0.0), 0.002);
        b.pop();
    }
    // Light under the roof.
    b.with(paint(0xdde4dc)).cube(v(0.0, h + 0.03, -0.12), v(1.45, 0.020, 0.055), 0.0);
    // The bench: slats, and an arm in the middle so that nobody gets ideas.
    for i in 0..4 {
        b.with(varnish(0xc98d54).tint([1.0, 0.94, 1.05, 0.97][i]));
        b.beam(v(-w + 0.25, 0.46, -0.52 + 0.095 * i as f32), v(0.75, 0.46, -0.52 + 0.095 * i as f32), 0.080, 0.026, Vec3::Y, 0.008);
    }
    b.with(iron);
    for x in [-1.65f32, -0.60, 0.55] {
        b.cube(v(x, 0.225, -0.38), v(0.030, 0.225, 0.16), 0.0);
    }
    b.tube(&[v(-0.60, 0.47, -0.20), v(-0.60, 0.66, -0.22), v(-0.60, 0.66, -0.50), v(-0.60, 0.47, -0.52)], &[0.014; 4], 6, 1.0, Vec3::X, true);
    // Glass: its edges, and strokes of light on it.
    b.with(Mat { emissive: 0.12, ..paint(0xcfe0de) });
    for (x, len) in [(-1.65f32, 0.55f32), (-1.52, 0.18), (-0.35, 0.60), (0.95, 0.45)] {
        for (o, t) in [(0.0f32, 0.030f32), (0.095, 0.010)] {
            bills::patch(&mut b, &[p2(x + o, 0.75), p2(x + o + t, 0.75), p2(x + o + t + len * 0.6, 0.75 + len * 2.0), p2(x + o + len * 0.6, 0.75 + len * 2.0)], -d);
        }
    }
    b.finish()
}

/// The poster in the shelter, 1.16 by 1.70 m, printed on both sides, in a case with a lamp in it. It
/// stands on the origin across the pavement and looks along +Z and -Z.
pub(in crate::sets) fn showcase(lit: f32) -> Mesh {
    let mut b = Builder::new();
    b.with(paint(0x33706a));
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * 0.635, 1.20, 0.0), v(0.045, 1.20, 0.075), 0.01);
        b.cube(v(0.0, 1.30 + s * 0.90, 0.0), v(0.66, 0.045, 0.075), 0.01);
    }
    for yaw in [0.0f32, PI] {
        b.at(v(0.0, 1.30, 0.0), turn(yaw));
        b.push(Mat4::from_translation(v(0.0, 0.0, 0.060)));
        bills::breach(&mut b, 1.18, 1.72, lit);
        b.pop();
        b.pop();
    }
    b.finish()
}

/// A pole with a round sign on it and a timetable nobody believes.
pub(in crate::sets) fn stop_sign() -> Mesh {
    let mut b = Builder::new();
    b.with(paint(0x33706a)).cylinder(Vec3::ZERO, v(0.0, 2.95, 0.0), 0.034, 0.030, 9, true);
    b.lathe(&[(0.085, 0.0), (0.080, 0.05), (0.034, 0.10)], 10, false);
    for yaw in [0.0f32, PI] {
        b.at(v(0.0, 2.68, 0.0), turn(yaw));
        b.push(Mat4::from_translation(v(0.0, 0.0, 0.020)));
        b.with(paint(0xe0b45a));
        bills::oval(&mut b, Vec2::ZERO, Vec2::splat(0.275), 0.0);
        b.with(paint(0x33706a));
        bills::oval(&mut b, Vec2::ZERO, Vec2::splat(0.245), 0.002);
        b.with(paint(0xf4e2b8));
        bills::Hand::heavy(0.235).write(&mut b, "14", Vec2::ZERO, 0.004);
        b.pop();
        b.pop();
    }
    b.with(paint(0xe0b45a));
    b.at(v(0.0, 2.68, 0.0), Quat::from_rotation_x(PI * 0.5));
    b.lathe(&[(0.262, -0.020), (0.280, -0.016), (0.280, 0.016), (0.262, 0.020)], 26, true);
    b.pop();
    b.with(paint(0x33706a)).cube(v(0.0, 1.52, 0.045), v(0.175, 0.255, 0.018), 0.008);
    b.push(Mat4::from_translation(v(0.0, 1.52, 0.064)));
    b.with(paint(0xf4ede0));
    bills::field(&mut b, (-0.155, 0.155), (-0.235, 0.235), 0.0);
    b.with(paint(0x33706a));
    bills::Hand::sign(0.042).write(&mut b, "14 HARBOUR", p2(0.0, 0.195), 0.001);
    b.with(paint(0x7a8088));
    for i in 0..11 {
        for c in 0..4 {
            bills::field(&mut b, (-0.130 + 0.068 * c as f32, -0.086 + 0.068 * c as f32), (0.140 - 0.032 * i as f32, 0.151 - 0.032 * i as f32), 0.001);
        }
    }
    b.pop();
    b.finish()
}

// ---------------------------------------------------------------- All models of the round

/// Every model with its name, for the world to keep.
pub(super) fn models() -> Vec<(&'static str, Model)> {
    let far = 260.0;
    let mut all: Vec<(&'static str, Model)> = vec![];
    let mut add = |name: &'static str, m: Mesh, far: f32| all.push((name, Model::simple(name, m, far)));
    add("14 street bed", street_bed(), far);
    add("14 bridge bed", bridge_bed(), far);
    add("14 wires", wires(), far);
    for (i, m) in houses().into_iter().enumerate() {
        add(HOUSE[i], m, far);
    }
    let coats = [0xc79a4b, 0x5a6a80, 0xa0563f, 0x6b7a5a, 0x8a5a78];
    let tops = [0xd9593a, 0x3f7f84, 0xe0a83c, 0x5a5a7a, 0xe9dcc0];
    for i in 0..5 {
        add(WALKER[i], walker(None, coats[i], 60 + i as u64), 120.0);
        add(WET[i], walker(Some(tops[i]), coats[i], 60 + i as u64), 120.0);
    }
    for (i, c) in [0x5f8f8a, 0xe0b45a, 0xb5523c, 0xe9e0cc].into_iter().enumerate() {
        add(CAR[i], car(c), 160.0);
    }
    add("14 bicycle", bicycle(0x4f8a8a), 90.0);
    add("14 letter box", letter_box(), 90.0);
    let mut stop = shelter();
    stop.append(&showcase(0.0), Mat4::from_rotation_translation(turn(PI * 0.5), v(2.35, 0.0, -0.02)));
    add("14 shelter", stop, 160.0);
    add("14 stop sign", stop_sign(), 120.0);
    let bill = |c: u32, ink: u32, top: &'static str, low: &'static str| {
        move |b: &mut Builder| {
            b.with(paint(c));
            bills::field(b, (-0.29, 0.29), (-0.42, 0.42), 0.0);
            b.with(paint(ink));
            bills::Hand::sign(0.13).fit(top, 0.50).write(b, top, p2(0.0, 0.26), 0.002);
            bills::oval(b, p2(0.0, 0.0), Vec2::splat(0.13), 0.002);
            bills::Hand::small(0.055).fit(low, 0.50).write(b, low, p2(0.0, -0.28), 0.002);
        }
    };
    let game = |b: &mut Builder| bills::breach(b, 0.58, 0.86, 0.0);
    let (choir, dance, moon, lost) = (bill(0x3f7f84, 0xf4e2b8, "CHOIR", "SINGERS WANTED, ANY VOICE"), bill(0xe0a83c, 0x7a3a34, "DANCING", "SATURDAYS AT THE HARBOUR"), bill(0x34456f, 0xf6e3a8, "MOON TEA", "STILL UP?"), bill(0xf1ead8, 0xb5523c, "LOST CAT", "ANSWERS TO NOTHING"));
    add("14 pillar", pillar(&[&game, &choir, &dance, &game, &moon, &lost, &game, &choir]), 120.0);
    add("14 park", park(), far);
    // What is far away casts no shadow: the hills would lie on everything.
    let mut quiet = |name: &'static str, m: Mesh| all.push((name, Model { shell: true, ..Model::simple(name, m, 420.0) }));
    quiet("14 river", river());
    for (i, name) in ["14 roofs 0", "14 roofs 1", "14 roofs 2"].into_iter().enumerate() {
        quiet(name, roofs(i as u64 + 1));
    }
    quiet("14 hills 0", hills(1));
    quiet("14 hills 1", hills(2));
    for (i, tone) in [v(1.0, 0.66, 0.16), v(1.0, 0.50, 0.13), v(0.96, 0.80, 0.22)].into_iter().enumerate() {
        all.push((TREE[i], tree(TREE[i], tone, 80 + i as u64)));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_round_closes_on_itself() {
        for t in plan() {
            let (len, pace, _) = t.lane.round();
            if let Lane::Walks(_) = t.lane {
                continue;
            }
            assert!((0.0..=len).contains(&t.way) || t.way > -15.0, "{} is off the map", t.what);
            for gone in [0.0f32, 100.0, 333.0] {
                let (a, c) = (t.at(gone, 0.0), t.at(gone + len / pace, 0.0));
                assert_eq!(a.is_some(), c.is_some(), "{}", t.what);
                if let (Some(a), Some(c)) = (a, c) {
                    assert!((a - c).abs() < 0.01, "{}: {a} {c}", t.what);
                }
            }
        }
    }

    #[test]
    fn every_model_of_the_round_exists() {
        let names: Vec<&str> = models().iter().map(|m| m.0).collect();
        for t in plan() {
            assert!(names.contains(&t.what), "no model called {}", t.what);
        }
    }
}
