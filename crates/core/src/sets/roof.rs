//! The roof of the office. Officially nobody comes up here, so there are herbs in mugs, a washing line,
//! a loft that is full of tools as far as the management knows, and four chairs round a cable drum.
//!
//! It is as large as the floor below and lies the same way: x is east, and in the east is the sea.
//!
//! ```text
//!   tank on the   |            ducts                 machine
//!   house over    | door
//!   the stairs    |____ washing ______________________ pole
//!                      \                               _________
//!   herbs               \   ______________            | the best |
//!                 (H)    \_|  deck, drum, |___________|  place   | railing, and the sun
//!   loft                    |  four chairs |          |_________|
//!                                                       skylight
//!            tomatoes      beans      sunflowers
//! ```
//!
//! The best place is the folding chair at the railing. It has been there for years, and so has whoever
//! sits on it.

use super::office_bits::*;
use super::office_town as town;
use super::roof_things as things;
use super::Air;
use crate::math::*;
use crate::mesh::*;
use crate::scene::{DrawList, Env, Inst, Light};
use crate::world::{Placer, Spot, World};
use glam::{Quat, Vec2, Vec3};

pub const AT: Vec3 = Vec3::new(-8000.0, 0.0, 0.0);
/// Half the length, half the depth, and how high one stands above the street.
pub(super) const X: f32 = 13.0;
pub(super) const Z: f32 = 9.0;
const UP: f32 = 56.0;
/// How high the parapet is, and where a railing takes its place.
pub(super) const EDGE: f32 = 0.98;
const RAIL: (f32, f32) = (-4.6, 2.0);

/// What a stretch may turn, by the name in [`World::knobs`].
///
/// - `roof lamp`: 0 off, 1 on. By itself it burns until the sun is up.
/// - `roof bulbs`: 0 to 1, the string of bulbs over the deck. By itself it is off: somebody would see it.
/// - `pizza`: what lies on the drum. 0 nothing, 1 a box, 2 the box open, 3 the plan inside of its lid, 4 and
///   what everybody brings. By itself there is a box at noon.
pub const KNOBS: [&str; 3] = ["roof lamp", "roof bulbs", "pizza"];

/// The middle of the drum, and of the crate the lamp stands on.
pub(super) const DRUM: Vec3 = Vec3::new(1.2, 0.0, 1.1);
pub(super) const LAMP: Vec3 = Vec3::new(11.35, 0.0, -0.45);
/// Half the deck, and how high it lies.
pub(super) const BOARDS: (f32, f32) = (2.35, 2.05);
pub(super) const DECK: f32 = 0.09;
/// A pole stands at every corner of the deck, so far from the middle of the drum.
pub(super) const POLES: (f32, f32) = (2.62, 2.32);
/// The letter on the gravel.
const PAD: Vec3 = Vec3::new(-6.75, 0.0, 1.35);

const N: f32 = 0.0;
const E: f32 = -PI * 0.5;
const S: f32 = PI;
const W: f32 = PI * 0.5;
/// Where one stands or sits, measured from [`AT`], and which way one looks.
pub(super) const SPOTS: [(&str, f32, f32, f32); 12] = [
    ("roof", 5.6, -1.0, E),
    ("roof door", -7.55, -6.40, E),
    ("roof you", DRUM.x - 1.02, DRUM.z, E),
    ("roof 1", DRUM.x, DRUM.z - 1.02, S),
    ("roof 2", DRUM.x + 1.02, DRUM.z, W),
    ("roof 3", DRUM.x, DRUM.z + 1.02, N),
    ("roof 4", DRUM.x + 1.05, DRUM.z - 1.30, 2.45),
    ("roof edge", 12.05, -3.55, E),
    ("roof chair", 11.25, -1.45, E),
    ("roof lamp", 10.55, -0.45, E),
    ("roof herbs", -11.45, -0.60, W),
    ("roof loft", -10.8, 5.55, N),
];

/// Height of the floor at a place measured from [`AT`].
pub fn floor(l: Vec3) -> f32 {
    // Pallets, laid by somebody who had nothing better to do in July.
    if (l.x - DRUM.x).abs() < BOARDS.0 && (l.z - DRUM.z).abs() < BOARDS.1 { DECK } else { 0.0 }
}

/// The air at a place measured from [`AT`]: the real sky, and no meadow under it.
pub fn env(_eye: Vec3, air: &Air) -> Env {
    let sun = crate::game::sun_at(air.hour);
    let early = smoothstep(9.0, 6.8, air.hour) * smoothstep(3.5, 5.0, air.hour);
    Env {
        land: false,
        sun,
        moon: Vec3::new(-0.45, 0.40, 0.60).normalize(),
        clouds: lerp(lerp(0.42, 0.58, early), 1.0, air.storm),
        // In the morning the mist lies on the bay, and the town stands in it up to its knees.
        fog_density: lerp(lerp(0.00055, 0.00150, early), 0.0026, air.storm),
        fog_falloff: lerp(0.012, 0.024, early),
        fog_base: -UP,
        shafts: lerp(0.5, 1.0, early),
        ..Env::default()
    }
}

/// The lamp, the bulbs, the box on the drum, and the town after dark.
pub fn draw(w: &World, _eye: Vec3, air: &Air, list: &mut DrawList) {
    let id = |name: &str| w.moving[name];
    let here = |p: Vec3| Inst::new(AT + p, 0.0, 1.0);
    let high = crate::game::sun_at(air.hour).y;
    let gone = smoothstep(0.12, -0.06, high).max(0.7 * air.storm);
    let on = w.knob("roof lamp").unwrap_or(smoothstep(0.16, 0.10, high));
    if on > 0.02 {
        let p = LAMP + Vec3::Y * 0.42;
        list.props.push((id("roof lamp light"), here(p).glow(on)));
        list.lights.push(Light { size: 0.12, ..Light::new(AT + p + Vec3::Y * 0.30, 5.5, Vec3::new(1.0, 0.70, 0.38) * lerp(2.2, 4.0, gone) * on) });
    }
    let bulbs = w.knob("roof bulbs").unwrap_or(0.0);
    if bulbs > 0.02 {
        list.props.push((id("roof bulbs"), here(Vec3::ZERO).glow(bulbs)));
        for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let p = DRUM + Vec3::new(x * POLES.0 * 0.6, 2.45, z * POLES.1 * 0.6);
            list.lights.push(Light { size: 0.5, ..Light::new(AT + p, 5.0, Vec3::new(1.0, 0.76, 0.48) * lerp(0.6, 2.2, gone) * bulbs) });
        }
    }
    let stage = w.knob("pizza").unwrap_or(if (11.0..15.0).contains(&air.hour) { 1.0 } else { 0.0 }) as usize;
    if stage > 0 {
        let top = DRUM + Vec3::new(-0.05, DECK + 0.72, 0.0);
        list.props.push((id("pizza box") + (stage.min(4) - 1) as u16, here(top)));
    }
    town::live(w, AT - Vec3::Y * UP, gone, air, list);
}

/// Keeps people out of a box: from, to along x, from, to along z, how high.
fn keep_out(p: &mut Placer, b: [f32; 4], high: f32) {
    let c = Vec2::new(b[0] + b[1], b[2] + b[3]) * 0.5;
    p.wall(xz(AT) + c, Vec2::new(b[1] - b[0], b[3] - b[2]) * 0.5, 0.0, -1.0, high);
}

pub(crate) fn build(p: &mut Placer) {
    for (name, x, z, yaw) in SPOTS {
        let l = Vec3::new(x, 0.0, z);
        p.w.spots.insert(name, Spot { pos: AT + l + Vec3::Y * floor(l), yaw });
    }
    let put = |p: &mut Placer, name: &'static str, m: Mesh| {
        let id = p.model(name, m, 420.0);
        p.lib.place(id, Inst::new(AT, 0.0, 1.0));
    };
    put(p, "roof", ground());
    put(p, "parapet", parapet());
    put(p, "stair house", things::house());
    put(p, "roof ducts", things::ducts());
    put(p, "washing", things::washing());
    put(p, "loft", things::loft());
    put(p, "garden", things::garden());
    put(p, "best place", things::best_place());
    put(p, "drum", things::drum());
    let mut lit = Builder::new();
    put(p, "string of bulbs", things::bulbs(&mut lit));
    p.mover("roof bulbs", lit.finish(), 200.0);
    let mut light = Builder::new();
    things::lamp(&mut light, true);
    p.mover("roof lamp light", light.finish(), 200.0);
    let first = (1..5).map(|i| p.model("pizza box", things::pizza(i), 200.0)).min().expect("boxes");
    p.w.moving.insert("pizza box", first);
    for (b, high) in [
        ([-X - 0.5, X + 0.5, -Z - 0.5, -Z + 0.30], EDGE),
        ([-X - 0.5, X + 0.5, Z - 0.30, Z + 0.5], EDGE),
        ([-X - 0.5, -X + 0.30, -Z, Z], EDGE),
        ([X - 0.30, X + 0.5, -Z, Z], EDGE),
        // The house over the stairs, the ducts, the machine that hums.
        ([-12.3, -8.5, -8.3, -4.7], 6.0),
        ([-2.2, 9.4, -8.45, -7.35], 1.1),
        ([6.2, 8.0, -7.4, -5.9], 1.2),
        // Loft, beds, shelf, crate, skylight.
        ([-11.9, -9.7, 3.3, 4.7], 1.9),
        ([-6.4, 5.2, 7.25, 8.35], 0.8),
        ([-12.65, -12.2, -2.2, 1.0], 1.0),
        ([LAMP.x - 0.24, LAMP.x + 0.24, LAMP.z - 0.24, LAMP.z + 0.24], 0.6),
        ([7.9, 9.7, 5.6, 7.4], 0.8),
    ] {
        keep_out(p, b, high);
    }
    p.post(AT + DRUM, 0.62, 0.85);
    p.post(AT + things::POLE, 0.10, 3.0);
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        p.post(AT + DRUM + Vec3::new(x * POLES.0, 0.0, z * POLES.1), 0.17, 0.5);
    }
    town::town(p, AT - Vec3::Y * UP);
}

// ---------------------------------------------------------------- What it stands on

const GRAVEL: u32 = 0xdccbaa;
const SLAB: u32 = 0xf3e9d6;

/// A round thing lying on the ground that is not quite round. What it is made of is up to the caller.
fn puddle(b: &mut Builder, c: Vec3, r: f32, k: f32, seed: u32) {
    let p = |i: i32| {
        let a = i as f32 / 26.0 * TAU;
        let far = r * (0.62 + 0.30 * (a * 2.0 + seed as f32).sin() * 0.6 + 0.34 * noise2(a.cos() * 1.4 + seed as f32 * 3.7, a.sin() * 1.4, seed)) * k;
        c + v(a.cos() * far * 1.25, 0.0, a.sin() * far)
    };
    for i in 0..26 {
        b.tri3(c, p(i + 1), p(i));
    }
}
/// A flat ring on the ground.
fn ring(b: &mut Builder, c: Vec3, r0: f32, r1: f32) {
    let q = |i: i32, r: f32| { let a = i as f32 / 64.0 * TAU; c + v(a.cos() * r, 0.0, a.sin() * r) };
    for i in 0..64 {
        b.quad(q(i, r0), q(i + 1, r0), q(i + 1, r1), q(i, r1));
    }
}

fn ground() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(56);
    // The bed: felt first, gravel on it, lighter where people walk.
    let (nx, nz) = (52, 36);
    let start = b.mesh.verts.len() as u32;
    let stones = Mat::hex(GRAVEL, layer::GRAVEL, 0.95);
    for k in 0..=nz {
        for i in 0..=nx {
            let q = v(-X + 2.0 * X * i as f32 / nx as f32, 0.0, -Z + 2.0 * Z * k as f32 / nz as f32);
            let edge = smoothstep(1.6, 0.2, (X - q.x.abs()).min(Z - q.z.abs()));
            let worn = smoothstep(0.02, 0.30, fbm2(q.x * 0.22, q.z * 0.22, 3, 0.5, 12));
            b.with(stones.tint(1.02 + 0.10 * worn - 0.20 * edge));
            b.vert(q, Vec3::Y, Vec2::new(q.x, q.z));
        }
    }
    for k in 0..nz as u32 {
        for i in 0..nx as u32 {
            let a = start + k * (nx as u32 + 1) + i;
            b.quad_idx(a + nx as u32 + 1, a + nx as u32 + 2, a + 1, a);
        }
    }
    let clear = |x: f32, z: f32| {
        let deck = (x - DRUM.x).abs() < BOARDS.0 + 0.85 && (z - DRUM.z).abs() < BOARDS.1 + 0.85;
        let best = x > 4.2 && (-1.8..-0.1).contains(&z) || x > 8.7 && (-4.6..1.9).contains(&z);
        !(deck || best || (x - PAD.x).hypot(z - PAD.z) < 2.5)
    };
    // Stones one can see: flat ones everywhere, round ones along the foot of the wall.
    const TONES: [u32; 6] = [0xefe6d2, 0xb7a88e, 0xf7f0e0, 0xa3957e, 0xd8b697, 0xc3c6c2];
    for _ in 0..5200 {
        let (x, z) = (r.range(-X + 0.35, X - 0.35), r.range(-Z + 0.35, Z - 0.35));
        if !clear(x, z) {
            continue;
        }
        let s = r.range(0.012, 0.036);
        b.with(paint(TONES[r.below(6)]));
        let a = r.f() * TAU;
        let q = |k: f32, l: f32| v(x + (a + k).cos() * s * l, 0.005, z + (a + k).sin() * s * l);
        b.quad(q(0.0, 1.0), q(4.7, 0.7), q(3.2, 1.1), q(1.6, 0.8));
    }
    for _ in 0..900 {
        let t = r.f() * (X + Z) * 4.0;
        let off = 0.16 + 0.42 * r.f() * r.f();
        let (x, z) = if t < X * 2.0 { (t - X, -Z + off) } else if t < X * 4.0 { (t - X * 3.0, Z - off) } else if t < X * 4.0 + Z * 2.0 { (-X + off, t - X * 4.0 - Z) } else { (X - off, t - X * 4.0 - Z * 3.0) };
        if !clear(x, z) {
            continue;
        }
        let s = r.range(0.020, 0.058);
        b.with(paint(TONES[r.below(6)]));
        b.at(v(x, s * 0.35, z), Quat::from_rotation_y(r.f() * TAU));
        b.push(glam::Mat4::from_scale(v(s * 1.25, s * 0.7, s)));
        b.blob(1, |d| d);
        b.pop();
        b.pop();
    }
    // Slabs from the door to the deck, one for every step; round the deck; and to the best place.
    let slab = |b: &mut Builder, c: Vec3, w: f32, d: f32, turn: f32, r: &mut Rng| {
        b.with(paint(SLAB).tint(r.range(0.90, 1.02)));
        b.at(c, Quat::from_rotation_y(turn));
        b.cube(v(0.0, 0.010, 0.0), v(w * 0.5 - 0.012, 0.016, d * 0.5 - 0.012), 0.008);
        // Some have a corner that somebody dropped something on.
        if r.chance(0.16) {
            b.with(paint(SLAB).tint(0.80));
            let (x, z) = (r.s().signum() * (w * 0.5 - 0.014), r.s().signum() * (d * 0.5 - 0.014));
            let k = r.range(0.10, 0.22);
            let (p, q, e) = (v(x, 0.0268, z), v(x - x.signum() * k, 0.0268, z), v(x, 0.0268, z - z.signum() * k * 0.8));
            if x.signum() * z.signum() > 0.0 { b.tri3(p, e, q); } else { b.tri3(p, q, e); }
        }
        b.pop();
    };
    for i in 0..9 {
        let t = i as f32 / 8.0;
        let q = v(lerp(-7.55, -2.55, t), 0.0, lerp(-6.4, -0.55, t * t * (3.0 - 2.0 * t)));
        let turn = r.s() * 0.10 - 0.30 * smoothstep(0.1, 0.5, t) * smoothstep(1.0, 0.6, t);
        slab(&mut b, q, 0.86, 0.62, turn, &mut r);
    }
    let mut field = |b: &mut Builder, x: (f32, f32), z: (f32, f32), nx: usize, nz: usize| {
        let (w, d) = ((x.1 - x.0) / nx as f32, (z.1 - z.0) / nz as f32);
        for i in 0..nx {
            for k in 0..nz {
                slab(b, v(x.0 + w * (i as f32 + 0.5), 0.0, z.0 + d * (k as f32 + 0.5)), w, d, 0.0, &mut r);
            }
        }
    };
    let (x0, x1, z0, z1) = (DRUM.x - BOARDS.0, DRUM.x + BOARDS.0, DRUM.z - BOARDS.1, DRUM.z + BOARDS.1);
    let one = 0.80;
    field(&mut b, (x0 - one, x1 + one), (z0 - one, z0), 8, 1);
    field(&mut b, (x0 - one, x1 + one), (z1, z1 + one), 8, 1);
    field(&mut b, (x0 - one, x0), (z0, z1), 1, 5);
    field(&mut b, (x1, x1 + one), (z0, z1), 1, 5);
    field(&mut b, (x1 + one, 8.76), (z0 - one, z0 + one), 6, 2);
    field(&mut b, (8.76, X - 0.14), (-4.55, 1.85), 5, 8);
    // An H in a ring. The insurance believes it is for helicopters. Halvard painted it himself.
    b.with(paint(0xd2c6b0));
    b.at(PAD + Vec3::Y * 0.010, Quat::IDENTITY);
    b.disc(0.0, 2.42, 56, true);
    b.pop();
    b.with(paint(0x6fa39d));
    ring(&mut b, PAD + Vec3::Y * 0.0125, 1.88, 2.12);
    b.at(PAD + Vec3::Y * 0.0125, Quat::from_rotation_y(-0.22));
    b.with(paint(0xf8f1e2));
    for (x, z, w, d) in [(-0.66f32, 0.0f32, 0.19f32, 1.10f32), (0.66, 0.0, 0.19, 1.10), (0.0, 0.0, 0.48, 0.18)] {
        mat(&mut b, x - w, x + w, z - d, z + d, 0.0);
    }
    // Eleven winters have been at it.
    for _ in 0..190 {
        let (a, far) = (r.f() * TAU, 2.2 * r.f().sqrt());
        let s = r.range(0.02, 0.09);
        b.with(paint(0xd2c6b0).tint(r.range(0.94, 1.04)));
        let q = v(a.cos() * far, 0.0018 + 0.00001 * s, a.sin() * far);
        let t = r.f() * TAU;
        let p = |k: f32, l: f32| q + v((t + k).cos() * s * l, 0.0, (t + k).sin() * s * l * 0.6);
        b.quad(p(0.0, 1.3), p(4.6, 0.7), p(3.1, 1.1), p(1.5, 0.6));
    }
    b.pop();
    // Wednesday's rain has not quite gone. What stands in it is sky.
    for (i, (x, z, size, y)) in [(-3.6f32, 4.9f32, 1.05f32, 0.007f32), (-9.2, -1.9, 0.70, 0.007), (6.4, 3.2, 1.25, 0.007), (11.0, 4.0, 0.85, 0.007), (9.75, -3.25, 0.62, 0.0282), (2.1, -4.9, 0.95, 0.007), (-5.6, -1.2, 0.45, 0.007)].into_iter().enumerate() {
        let c = v(x, y, z);
        b.with(paint(if y > 0.02 { SLAB } else { GRAVEL }).tint(0.66));
        puddle(&mut b, c, size, 1.16, i as u32 + 3);
        b.with(Mat { metal: 0.92, ..Mat::hex(0xc4d6dc, layer::NONE, 0.07) });
        puddle(&mut b, c + Vec3::Y * 0.0015, size, 1.0, i as u32 + 3);
    }
    // Whatever wants to grow here does.
    for _ in 0..150 {
        let t = r.f() * (X + Z) * 4.0;
        let off = 0.17 + 0.12 * r.f();
        let (x, z) = if t < X * 2.0 { (t - X, -Z + off) } else if t < X * 4.0 { (t - X * 3.0, Z - off) } else if t < X * 4.0 + Z * 2.0 { (-X + off, t - X * 4.0 - Z) } else { (X - off, t - X * 4.0 - Z * 3.0) };
        weeds(&mut b, v(x, 0.0, z), r.range(0.6, 1.3), &mut r);
    }
    for (x, z) in [(-9.3f32, 0.9f32), (-4.3, 2.6), (-5.2, 3.7), (6.0, 0.5), (8.3, 2.3), (5.1, -2.5), (-2.4, 4.4), (4.9, 4.4), (-7.9, -3.2), (8.4, -5.2)] {
        weeds(&mut b, v(x, 0.0, z), r.range(0.9, 1.4), &mut r);
    }
    // The deck: planks with air between them, on joists.
    let (hx, hz) = BOARDS;
    b.with(paint(0x8a7a66));
    mat(&mut b, DRUM.x - hx, DRUM.x + hx, DRUM.z - hz, DRUM.z + hz, 0.03);
    let n = 26;
    for i in 0..n {
        let z = DRUM.z - hz + hz * 2.0 * (i as f32 + 0.5) / n as f32;
        let mut x = DRUM.x - hx;
        let cut = r.range(1.4, 3.3);
        for len in [cut, hx * 2.0 - cut] {
            b.with(wood([0xdab788, 0xcfab7e, 0xe3c59c, 0xc7a27a][r.below(4)]));
            b.cube(v(x + len * 0.5, DECK - 0.012, z), v(len * 0.5 - 0.004, 0.012, hz / n as f32 - 0.006), 0.003);
            x += len;
        }
    }
    b.with(wood(0xb98f66));
    for (x, z, w, d) in [(DRUM.x, DRUM.z - hz, hx, 0.012), (DRUM.x, DRUM.z + hz, hx, 0.012), (DRUM.x - hx, DRUM.z, 0.012, hz), (DRUM.x + hx, DRUM.z, 0.012, hz)] {
        b.cube(v(x, DECK * 0.5, z), v(w, DECK * 0.5, d), 0.0);
    }
    b.finish()
}

/// A tuft of grass, now and then with a dandelion in it.
fn weeds(b: &mut Builder, at: Vec3, s: f32, r: &mut Rng) {
    for _ in 0..r.below(6) + 5 {
        let a = r.f() * TAU;
        let out = v(a.cos(), 0.0, a.sin());
        b.with(paint([0x8cb968, 0x74a55c, 0xa6c878][r.below(3)]));
        b.tuft(at + out * 0.03 * s, Vec3::Y + out * r.range(0.2, 0.9), out, r.range(0.09, 0.20) * s, 0.0075, 0.5);
    }
    if r.chance(0.30) {
        let top = at + v(r.s() * 0.03, r.range(0.13, 0.20) * s, r.s() * 0.03);
        b.with(paint(0x9cc070)).cylinder(at, top, 0.0035, 0.003, 5, false);
        b.with(paint(0xffd04a));
        cushion(b, top, v(0.022, 0.012, 0.022), 2.0, 1);
    }
}

fn parapet() -> Mesh {
    let mut b = Builder::new();
    // With a cap one can lean on. In the east there is a railing where it was knocked down once, on
    // purpose.
    let walls = [
        (v(-X, 0.0, -Z), v(X, 0.0, -Z)),
        (v(-X, 0.0, Z), v(X, 0.0, Z)),
        (v(-X, 0.0, -Z), v(-X, 0.0, Z)),
        (v(X, 0.0, -Z), v(X, 0.0, RAIL.0)),
        (v(X, 0.0, RAIL.1), v(X, 0.0, Z)),
    ];
    for (a, e) in walls {
        b.with(paint(0xf6ecd9));
        b.beam(a.with_y(EDGE * 0.5 - 0.2), e.with_y(EDGE * 0.5 - 0.2), 0.24, EDGE + 0.36, Vec3::Y, 0.0);
        // A line of lead where the gravel meets it, and a painted one above.
        b.with(paint(0x8fa6a6));
        b.beam(a.with_y(0.08), e.with_y(0.08), 0.27, 0.16, Vec3::Y, 0.0);
        b.with(paint(0x8fbcb6));
        b.beam(a.with_y(0.70), e.with_y(0.70), 0.246, 0.07, Vec3::Y, 0.0);
        let d = (e - a).normalize();
        let n = ((e - a).length() / 1.30).round().max(1.0) as i32;
        for i in 0..n {
            let q = |k: f32| a.lerp(e, k / n as f32).with_y(EDGE);
            let (p0, p1) = (q(i as f32) - if i == 0 { d * 0.14 } else { -d * 0.006 }, q(i as f32 + 1.0) + if i == n - 1 { d * 0.14 } else { -d * 0.006 });
            b.with(paint(0xe8dcc6).tint(0.95 + 0.08 * hash01(i, (a.x + a.z) as i32, 6)));
            b.beam(p0, p1, 0.38, 0.07, Vec3::Y, 0.014);
        }
    }
    b.with(paint(0xe8dcc6));
    b.beam(v(X, -0.05, RAIL.0), v(X, -0.05, RAIL.1), 0.24, 0.34, Vec3::Y, 0.0);
    b.with(paint(0x5f8f8c));
    let n = 34;
    for i in 0..=n {
        let z = lerp(RAIL.0 + 0.02, RAIL.1 - 0.02, i as f32 / n as f32);
        let thick = if i % 17 == 0 { 0.020 } else { 0.0085 };
        b.cylinder(v(X, 0.10, z), v(X, EDGE - 0.01, z), thick, thick, 6, false);
    }
    for (y, t) in [(0.20f32, 0.012f32), (0.86, 0.010), (EDGE, 0.024)] {
        b.tube(&[v(X, y, RAIL.0), v(X, y, RAIL.1)], &[t; 2], 8, 1.0, Vec3::Y, true);
    }
    // What goes down from here: fourteen rows of windows, for whoever leans out too far.
    let (x, z) = (X + 0.10, Z + 0.10);
    for (n, wide) in [(Vec3::Z, x), (Vec3::NEG_Z, x), (Vec3::X, z), (Vec3::NEG_X, z)] {
        let f = Face::new(n * if n.x.abs() > 0.5 { x } else { z }, n);
        b.with(paint(0xe9dcc6));
        f.pane(&mut b, (-wide, wide), (-UP, 0.0), 0.0);
        for k in 0..14 {
            let y = -3.4 - 3.9 * k as f32;
            b.with(paint(0x86a3b0));
            f.pane(&mut b, (-wide + 0.8, wide - 0.8), (y, y + 2.1), 0.02);
        }
    }
    // Ivy, which has come up fourteen floors to see what there is.
    ivy(&mut b, &Face::new(v(-X + 0.125, 0.0, 6.4), Vec3::X), (-1.9, 1.7), 0.95, 9);
    ivy(&mut b, &Face::new(v(-3.6, 0.0, -Z + 0.125), Vec3::Z), (-1.5, 1.3), 0.93, 10);
    ivy(&mut b, &Face::new(v(X - 0.125, 0.0, 7.2), Vec3::NEG_X), (-1.4, 1.2), 0.93, 11);
    b.finish()
}

/// Climbs a wall that looks along `f`, from the ground up, between two places along it.
pub(super) fn ivy(b: &mut Builder, f: &Face, x: (f32, f32), high: f32, seed: u64) {
    let mut r = Rng::new(seed);
    f.pen(b, 0.0, 0.0, 0.0);
    for _ in 0..((x.1 - x.0) * 5.0) as usize {
        let mut q = v(r.range(x.0, x.1), 0.0, 0.006);
        // The middle of it gets highest.
        let up = high * r.range(0.55, 1.12) * (1.0 - 0.45 * ((q.x - (x.0 + x.1) * 0.5) / (x.1 - x.0) * 2.0).powi(2));
        let mut lean = r.s() * 0.4;
        let mut way = vec![q];
        let mut k = 0;
        while q.y < up {
            lean = (lean + r.s() * 0.35).clamp(-0.9, 0.9);
            q += v(lean, 1.0, 0.0).normalize() * 0.075;
            way.push(q);
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let a = side * r.range(0.4, 1.3);
            let len = r.range(0.070, 0.115) * (1.15 - 0.45 * q.y / up);
            let c = [0x6fa35f, 0x5f9560, 0x86b86c, 0x7dae5e, 0xa9c878][r.below(5)];
            leaf(b, q + Vec3::Z * 0.010, v(a.sin(), a.cos() * 0.5 - 0.25, 0.42), v(0.0, 0.25, 1.0), len, len * 0.92, 0.18, c);
            k += 1;
        }
        b.with(paint(0x8a7355)).tube(&way, &vec![0.0045; way.len()], 4, 1.0, Vec3::Z, true);
    }
    b.pop();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Library;
    use crate::sets::Zone;

    fn alone() -> (World, Library) {
        let mut lib = Library::default();
        (World::only(Zone::Roof, &mut lib), lib)
    }

    #[test]
    fn one_can_walk_everywhere() {
        town::walkable(&alone().0, AT, Vec2::new(-7.0, -5.4), &SPOTS, 1.2);
    }

    #[test]
    fn it_stays_within_its_means() {
        let (w, lib) = alone();
        let tris: usize = lib.statics.iter().map(|(m, _)| lib.models[*m as usize].lods[0].0.solid.tris()).sum();
        assert!(tris < 900_000, "{tris} triangles");
        for hour in [5.5, 6.4, 12.4] {
            let mut list = DrawList::default();
            draw(&w, Vec3::ZERO, &Air { hour, ..Default::default() }, &mut list);
            assert!(list.lights.len() <= 40);
        }
    }

    #[test]
    fn the_sun_rises_out_of_the_sea() {
        let s = env(Vec3::ZERO, &Air { hour: 6.1, ..Default::default() }).sun;
        assert!(s.x > 0.95 && (0.0..0.1).contains(&s.y), "{s}");
    }
}
