//! The roof of the office. Officially nobody comes up here, so there are herbs in mugs, a washing line,
//! a loft that is full of tools as far as the management knows, and four chairs round a cable drum.
//!
//! It is as large as the floor below and lies the same way: x is east, and in the east is the sea.
//! The best place is the folding chair at the railing. It has been there for years, and so has whoever
//! sits on it.

use super::office_bits::*;
use super::office_town as town;
use super::Air;
use crate::kit::brass;
use crate::math::*;
use crate::mesh::*;
use crate::scene::{DrawList, Env, Inst, Light};
use crate::world::{Placer, Spot, World};
use glam::{Quat, Vec2, Vec3};

pub const AT: Vec3 = Vec3::new(-8000.0, 0.0, 0.0);
/// Half the length, half the depth, and how high one stands above the street.
const X: f32 = 13.0;
const Z: f32 = 9.0;
const UP: f32 = 56.0;
/// How high the parapet is, and where a railing takes its place.
const EDGE: f32 = 0.98;
const RAIL: (f32, f32) = (-4.6, 2.0);

/// What a stretch may turn, by the name in [`World::knobs`].
///
/// - `roof lamp`: 0 off, 1 on. By itself it burns until the sun is up.
/// - `pizza`: what lies on the drum. 0 nothing, 1 a box, 2 the box open, 3 the plan inside of its lid, 4 and
///   what everybody brings. By itself there is a box at noon.
pub const KNOBS: [&str; 2] = ["roof lamp", "pizza"];

/// The middle of the drum, and of the crate the lamp stands on.
const DRUM: Vec3 = Vec3::new(1.2, 0.0, 1.1);
const LAMP: Vec3 = Vec3::new(11.35, 0.0, -0.45);
const DECK: f32 = 0.09;

const N: f32 = 0.0;
const E: f32 = -PI * 0.5;
const S: f32 = PI;
const W: f32 = PI * 0.5;
/// Where one stands or sits, measured from [`AT`], and which way one looks.
const SPOTS: [(&str, f32, f32, f32); 10] = [
    ("roof", 5.2, -1.6, E),
    ("roof door", -7.55, -6.40, E),
    ("roof you", DRUM.x - 1.02, DRUM.z, E),
    ("roof 1", DRUM.x, DRUM.z - 1.02, S),
    ("roof 2", DRUM.x + 1.02, DRUM.z, W),
    ("roof 3", DRUM.x, DRUM.z + 1.02, N),
    ("roof 4", DRUM.x + 1.05, DRUM.z - 1.30, 2.45),
    ("roof edge", 12.05, -3.55, E),
    ("roof chair", 11.25, -1.45, E),
    ("roof lamp", 10.55, -0.45, E),
];

/// Height of the floor at a place measured from [`AT`].
pub fn floor(l: Vec3) -> f32 {
    // Pallets, laid by somebody who had nothing better to do in July.
    let on = |c: Vec3, hx: f32, hz: f32| (l.x - c.x).abs() < hx && (l.z - c.z).abs() < hz;
    if on(DRUM, 2.35, 2.05) { DECK } else { 0.0 }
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

/// The lamp, the box on the drum, and the town after dark.
pub fn draw(w: &World, _eye: Vec3, air: &Air, list: &mut DrawList) {
    let id = |name: &str| w.moving[name];
    let here = |p: Vec3, yaw: f32| Inst::new(AT + p, yaw, 1.0);
    let high = crate::game::sun_at(air.hour).y;
    let gone = smoothstep(0.12, -0.06, high).max(0.7 * air.storm);
    let on = w.knob("roof lamp").unwrap_or(smoothstep(0.16, 0.10, high));
    if on > 0.02 {
        let p = LAMP + Vec3::Y * 0.42;
        list.props.push((id("roof lamp light"), here(p, 0.0).glow(on)));
        list.lights.push(Light { size: 0.12, ..Light::new(AT + p + Vec3::Y * 0.30, 6.0, Vec3::new(1.0, 0.70, 0.38) * lerp(2.5, 5.5, gone) * on) });
    }
    let box_ = w.knob("pizza").unwrap_or(if (11.0..15.0).contains(&air.hour) { 1.0 } else { 0.0 }) as usize;
    let top = DRUM + Vec3::Y * (DECK + 0.72);
    if box_ > 0 {
        list.props.push((id("pizza box") + (box_.min(4) - 1) as u16, here(top + Vec3::new(-0.05, 0.0, 0.0), 0.0)));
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
    put(p, "stair house", house());
    put(p, "roof things", things());
    put(p, "drum", drum());
    let one = |f: &dyn Fn(&mut Builder)| {
        let mut b = Builder::new();
        f(&mut b);
        b.finish()
    };
    p.mover("roof lamp light", one(&|b| lamp(b, true)), 200.0);
    let first = (1..5).map(|i| p.model("pizza box", pizza(i), 200.0)).min().expect("boxes");
    p.w.moving.insert("pizza box", first);
    for (b, high) in [
        ([-X - 0.5, X + 0.5, -Z - 0.5, -Z + 0.30], EDGE),
        ([-X - 0.5, X + 0.5, Z - 0.30, Z + 0.5], EDGE),
        ([-X - 0.5, -X + 0.30, -Z, Z], EDGE),
        ([X - 0.30, X + 0.5, -Z, Z], EDGE),
        // The house over the stairs, the tank's legs, the ducts.
        ([-12.3, -8.5, -8.3, -4.7], 2.8),
        ([-6.0, -2.9, -8.2, -5.1], 5.6),
        ([-2.2, 9.4, -8.45, -7.35], 1.1),
        ([6.2, 8.0, -7.4, -5.9], 1.2),
        // Loft, beds, shelf, crate.
        ([-11.9, -9.7, 3.3, 4.7], 1.9),
        ([-6.4, 5.2, 7.25, 8.35], 0.8),
        ([-12.65, -12.2, -2.2, 1.0], 1.0),
        ([LAMP.x - 0.24, LAMP.x + 0.24, LAMP.z - 0.24, LAMP.z + 0.24], 0.6),
        ([7.9, 9.7, 5.6, 7.4], 0.8),
    ] {
        keep_out(p, b, high);
    }
    p.post(AT + DRUM, 0.62, 0.85);
    p.post(AT + Vec3::new(4.4, 0.0, -4.4), 0.10, 3.0);
    town::town(p, AT - Vec3::Y * UP);
}

// ---------------------------------------------------------------- What it stands on

fn ground() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(56);
    // Gravel: felt first, then a bed, then some thousand stones that can be seen.
    for i in 0..13 {
        for k in 0..9 {
            let (x, z) = (-X + 2.0 * i as f32, -Z + 2.0 * k as f32);
            b.with(paint(0xc9c2b2).tint(0.95 + 0.09 * hash01(i, k, 2)));
            mat(&mut b, x, x + 2.0, z, z + 2.0, 0.0);
        }
    }
    for _ in 0..2600 {
        let (x, z) = (r.range(-X + 0.35, X - 0.35), r.range(-Z + 0.35, Z - 0.35));
        let s = r.range(0.012, 0.034);
        b.with(paint([0xdcd6c6, 0xb3ac9c, 0xe9e4d6, 0xa49c8e, 0xcdb9a0][r.below(5)]));
        let a = r.f() * TAU;
        let q = |k: f32, l: f32| v(x + (a + k).cos() * s * l, 0.004, z + (a + k).sin() * s * l);
        b.quad(q(0.0, 1.0), q(4.7, 0.7), q(3.2, 1.1), q(1.6, 0.8));
    }
    // Slabs from the door to the drum, and on to the best place.
    let slab = |b: &mut Builder, x: f32, z: f32, r: &mut Rng| {
        b.with(paint(0xe0dacb).tint(r.range(0.94, 1.03)));
        b.cube(v(x, 0.012, z), v(0.36, 0.016, 0.36), 0.008);
    };
    for i in 0..9 {
        let t = i as f32 / 8.0;
        slab(&mut b, lerp(-7.7, -1.9, t), lerp(-6.4, 0.2, t * t * (3.0 - 2.0 * t)), &mut r);
    }
    for i in 0..9 {
        slab(&mut b, 4.15 + 0.80 * i as f32, lerp(0.7, -1.1, i as f32 / 8.0), &mut r);
    }
    // The deck: planks with air between them, on joists.
    let (hx, hz) = (2.35f32, 2.05f32);
    b.with(paint(0x8a7a66));
    mat(&mut b, DRUM.x - hx, DRUM.x + hx, DRUM.z - hz, DRUM.z + hz, 0.03);
    let n = 26;
    for i in 0..n {
        let z = DRUM.z - hz + hz * 2.0 * (i as f32 + 0.5) / n as f32;
        let mut x = DRUM.x - hx;
        let cut = r.range(1.4, 3.3);
        for len in [cut, hx * 2.0 - cut] {
            b.with(wood([0xd3b086, 0xc9a67c, 0xdcbd96, 0xbd9a72][r.below(4)]));
            b.cube(v(x + len * 0.5, DECK - 0.012, z), v(len * 0.5 - 0.004, 0.012, hz / n as f32 - 0.006), 0.003);
            x += len;
        }
    }
    b.with(wood(0xb98f66));
    for (x, z, w, d) in [(DRUM.x, DRUM.z - hz, hx, 0.012), (DRUM.x, DRUM.z + hz, hx, 0.012), (DRUM.x - hx, DRUM.z, 0.012, hz), (DRUM.x + hx, DRUM.z, 0.012, hz)] {
        b.cube(v(x, DECK * 0.5, z), v(w, DECK * 0.5, d), 0.0);
    }
    // The parapet, with a cap one can lean on. In the east there is a railing where it was knocked
    // down once, on purpose.
    let walls = [
        (v(-X, 0.0, -Z), v(X, 0.0, -Z)),
        (v(-X, 0.0, Z), v(X, 0.0, Z)),
        (v(-X, 0.0, -Z), v(-X, 0.0, Z)),
        (v(X, 0.0, -Z), v(X, 0.0, RAIL.0)),
        (v(X, 0.0, RAIL.1), v(X, 0.0, Z)),
    ];
    for (a, e) in walls {
        b.with(paint(0xeae2d2));
        b.beam(a.with_y(EDGE * 0.5 - 0.2), e.with_y(EDGE * 0.5 - 0.2), 0.24, EDGE + 0.36, Vec3::Y, 0.0);
        b.with(paint(0xd8cfbd));
        let d = (e - a).normalize() * 0.14;
        b.beam((a - d).with_y(EDGE), (e + d).with_y(EDGE), 0.38, 0.07, Vec3::Y, 0.014);
        // A line of lead where the gravel meets it.
        b.with(paint(0x9aa3a4));
        b.beam(a.with_y(0.10), e.with_y(0.10), 0.27, 0.20, Vec3::Y, 0.0);
    }
    b.with(paint(0xe0dacb));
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
    b.finish()
}

/// The house over the stairs: plaster, a tin roof, a door with a porthole, a ladder nobody climbs.
fn house() -> Mesh {
    let mut b = Builder::new();
    let (x0, x1, z0, z1, h) = (-12.2f32, -8.6f32, -8.2f32, -4.8f32, 2.66f32);
    b.with(paint(0xf1e8d6));
    block(&mut b, (x0, x1), (0.0, h), (z0, z1), 0.0);
    b.with(paint(0x9cbfba));
    block(&mut b, (x0 - 0.012, x1 + 0.012), (0.0, 0.62), (z0 - 0.012, z1 + 0.012), 0.0);
    b.with(paint(0xb9c4c2));
    block(&mut b, (x0 - 0.16, x1 + 0.16), (h, h + 0.10), (z0 - 0.16, z1 + 0.16), 0.02);
    b.with(paint(0xa9b6b4));
    for i in 0..9 {
        let x = lerp(x0, x1, (i as f32 + 0.5) / 9.0);
        block(&mut b, (x - 0.018, x + 0.018), (h + 0.10, h + 0.14), (z0 - 0.15, z1 + 0.15), 0.0);
    }
    // The door looks to the east.
    let f = Face::new(v(x1, 0.0, -6.40), Vec3::X);
    f.pen(&mut b, 0.0, 0.0, 0.0);
    b.with(paint(0x5d8283));
    for s in [-1.0f32, 1.0] {
        block(&mut b, (s * 0.52 - 0.05, s * 0.52 + 0.05), (0.0, 2.14), (0.0, 0.07), 0.006);
    }
    block(&mut b, (-0.57, 0.57), (2.08, 2.18), (0.0, 0.07), 0.006);
    b.with(gloss(0x74a39f));
    block(&mut b, (-0.47, 0.47), (0.03, 2.08), (0.0, 0.045), 0.006);
    b.with(brass());
    b.at(v(0.0, 1.55, 0.045), Quat::from_rotation_x(PI * 0.5));
    b.lathe(&[(0.150, 0.0), (0.185, 0.0), (0.185, 0.022), (0.150, 0.022), (0.150, 0.0)], 22, true);
    b.pop();
    b.with(gloss(0xcfe6ea));
    spot(&mut b, v(0.0, 1.55, 0.050), 0.152, 22);
    b.with(brass());
    b.cylinder(v(0.36, 1.0, 0.04), v(0.36, 1.0, 0.10), 0.012, 0.012, 7, true);
    b.cylinder(v(0.36, 1.0, 0.10), v(0.25, 1.0, 0.10), 0.011, 0.011, 7, true);
    b.with(paint(0xe0dacb));
    block(&mut b, (-0.70, 0.70), (0.0, 0.05), (0.0, 0.62), 0.008);
    // NO ACCESS, says the management. The brick that keeps it open says otherwise.
    b.with(paint(0xfaf4e2));
    card(&mut b, v(0.0, 0.92, 0.0465), 0.44, 0.20);
    b.with(paint(0xc4543f));
    write_at(&mut b, v(0.0, 0.955, 0.0475), "NO ACCESS", 0.052, 0.18);
    b.with(paint(INK));
    write_at(&mut b, v(0.0, 0.880, 0.0475), "MIND THE BASIL", 0.030, 0.16);
    b.with(paint(0xc4765a)).cube(v(0.62, 0.055 + 0.05, 0.30), v(0.055, 0.050, 0.110), 0.006);
    // Over it a lamp in a cage.
    b.with(steel(0x8f9c9e)).cylinder(v(0.0, 2.36, 0.0), v(0.0, 2.36, 0.12), 0.035, 0.035, 10, true);
    b.with(gloss(0xf4e6c6));
    cushion(&mut b, v(0.0, 2.36, 0.19), v(0.060, 0.060, 0.075), 2.2, 2);
    b.pop();
    // Pipes, a meter, and the ladder to the tin.
    b.with(paint(0xd2cabb));
    for z in [-7.75f32, -7.60] {
        b.cylinder(v(x1 + 0.07, 0.0, z), v(x1 + 0.07, 2.5, z), 0.035, 0.035, 8, true);
    }
    b.with(paint(0xa9b6b4)).cube(v(x1 + 0.09, 1.25, -7.10), v(0.075, 0.20, 0.14), 0.012);
    b.with(paint(0x8fa3a4));
    for x in [-11.35f32, -10.95] {
        b.cylinder(v(x, 0.05, z1 + 0.12), v(x, h + 0.55, z1 + 0.12), 0.014, 0.014, 6, true);
    }
    for i in 0..10 {
        let y = 0.30 + 0.28 * i as f32;
        b.cylinder(v(-11.35, y, z1 + 0.12), v(-10.95, y, z1 + 0.12), 0.010, 0.010, 5, false);
    }
    // On the tin: an aerial, a chair for the weather, a gull made of plastic that frightens nobody.
    b.with(paint(0x8fa3a4));
    b.cylinder(v(-11.7, h, -7.6), v(-11.7, h + 2.3, -7.6), 0.018, 0.014, 6, true);
    for i in 0..6 {
        let y = h + 1.35 + 0.17 * i as f32;
        let w = 0.52 - 0.055 * i as f32;
        b.cylinder(v(-11.7 - w, y, -7.6), v(-11.7 + w, y, -7.6), 0.007, 0.007, 4, true);
    }
    b.at(v(-9.3, h + 0.10, -5.35), Quat::from_rotation_y(1.1));
    pigeon(&mut b, 0.0);
    b.pop();

    // ---- The tank: staves, hoops, a hat of tin. It has been leaking since before the firm.
    let c = v(-4.45, 0.0, -6.65);
    b.with(paint(0x8a9698));
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        b.beam(c + v(x * 1.12, 0.0, z * 1.12), c + v(x * 0.98, 2.05, z * 0.98), 0.11, 0.11, Vec3::Z, 0.008);
        b.cube(c + v(x * 1.12, 0.03, z * 1.12), v(0.14, 0.03, 0.14), 0.008);
    }
    for (a, e) in [((-1.0f32, 1.0f32), (1.0f32, 1.0f32)), ((-1.0, -1.0), (1.0, -1.0)), ((-1.0, -1.0), (-1.0, 1.0)), ((1.0, -1.0), (1.0, 1.0))] {
        let p = |q: (f32, f32), y: f32| c + v(q.0 * lerp(1.12, 0.98, y / 2.05), y, q.1 * lerp(1.12, 0.98, y / 2.05));
        b.beam(p(a, 0.35), p(e, 1.85), 0.035, 0.035, Vec3::Y, 0.0);
        b.beam(p(e, 0.35), p(a, 1.85), 0.035, 0.035, Vec3::Y, 0.0);
        b.beam(p(a, 2.0), p(e, 2.0), 0.10, 0.14, Vec3::Y, 0.0);
    }
    b.with(wood(0xb08a62));
    b.cylinder(c + Vec3::Y * 2.08, c + Vec3::Y * 2.18, 1.42, 1.42, 28, true);
    let n = 30;
    for i in 0..n {
        let a = (i as f32 + 0.5) / n as f32 * TAU;
        let d = v(a.cos(), 0.0, a.sin());
        let t = [0xc29a70u32, 0xb38b62, 0xcba57c, 0xa9835c][(i * 7) % 4];
        b.with(wood(t));
        b.at(c + d * 1.26 + Vec3::Y * 3.35, Quat::from_rotation_y(PI * 0.5 - a));
        b.cube(Vec3::ZERO, v(1.26 * PI / n as f32 - 0.004, 1.17, 0.045), 0.010);
        b.pop();
    }
    for y in [2.34f32, 2.72, 3.22, 3.78, 4.34] {
        b.with(paint(0x7d8a8c));
        b.lathe(&[(1.312, y - 0.022), (1.322, y - 0.022), (1.322, y + 0.022), (1.312, y + 0.022)].map(|p: (f32, f32)| p), 32, true);
    }
    let start = b.mesh.verts.len();
    b.with(paint(0xa9b6b4));
    b.lathe(&[(1.46, 4.50), (1.48, 4.54), (0.10, 5.32), (0.0, 5.34)], 24, true);
    b.with(paint(0x8f9d9d));
    b.lathe(&[(0.0, 4.49), (1.46, 4.50)], 24, true);
    // The hoops and the hat were turned round the origin: put them where the tank is.
    for q in &mut b.mesh.verts[start..] {
        q.pos[0] += c.x;
        q.pos[2] += c.z;
    }
    b.finish()
}

/// Everything else people have carried up fifty-eight steps.
fn things() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(58);
    // ---- Air for fourteen floors, through one duct.
    let tin = paint(0xc3cdcc);
    let seam = paint(0xa5b2b2);
    let z = -7.90;
    for i in 0..8 {
        let (a, e) = (-2.1 + 1.40 * i as f32, -2.1 + 1.40 * (i + 1) as f32);
        b.with(tin);
        block(&mut b, (a, e), (0.34, 1.02), (z - 0.42, z + 0.42), 0.0);
        b.with(seam);
        block(&mut b, (e - 0.025, e + 0.025), (0.315, 1.045), (z - 0.445, z + 0.445), 0.0);
        b.with(paint(0x8a9698));
        block(&mut b, (a + 0.66, a + 0.74), (0.0, 0.34), (z - 0.34, z + 0.34), 0.0);
    }
    b.with(tin);
    b.cylinder(v(-1.2, 1.0, z), v(-1.2, 1.62, z), 0.20, 0.20, 16, true);
    b.with(seam);
    b.at(v(-1.2, 1.62, z), Quat::IDENTITY);
    b.lathe(&[(0.0, -0.02), (0.34, 0.0), (0.33, 0.06), (0.12, 0.20), (0.0, 0.22)], 18, true);
    b.pop();
    for x in [2.4f32, 5.0] {
        b.with(tin);
        b.at(v(x, 1.02, z), Quat::IDENTITY);
        b.tube(&[Vec3::ZERO, v(0.0, 0.34, 0.0), v(0.0, 0.52, 0.10), v(0.0, 0.56, 0.32)], &[0.17, 0.17, 0.18, 0.21], 14, 1.0, Vec3::X, true);
        b.with(paint(0x74868a));
        b.at(v(0.0, 0.56, 0.324), Quat::IDENTITY);
        spot(&mut b, Vec3::ZERO, 0.175, 14);
        b.pop();
        b.pop();
    }
    // The machine that hums, with its fan.
    b.at(v(7.1, 0.0, -6.65), Quat::IDENTITY);
    b.with(paint(0xdcd8cc));
    block(&mut b, (-0.82, 0.82), (0.14, 1.16), (-0.66, 0.66), 0.03);
    b.with(paint(0x8a9698));
    block(&mut b, (-0.76, 0.76), (0.0, 0.14), (-0.58, 0.58), 0.0);
    for i in 0..11 {
        card(&mut b, v(0.0, 0.28 + 0.070 * i as f32, 0.6615), 1.36, 0.026);
    }
    b.at(v(0.0, 1.165, 0.0), Quat::IDENTITY);
    b.with(paint(0x74868a)).disc(0.0, 0.50, 26, true);
    b.with(paint(0xb9c4c2));
    for k in 0..5 {
        let rad = 0.10 + 0.10 * k as f32;
        let p: Vec<Vec3> = (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; v(a.cos() * rad, 0.03, a.sin() * rad) }).collect();
        b.tube(&p, &[0.008; 25], 4, 1.0, Vec3::Y, false);
    }
    for k in 0..4 {
        b.at(Vec3::Y * 0.012, Quat::from_rotation_y(k as f32 / 4.0 * TAU + 0.3) * Quat::from_rotation_x(0.30));
        b.cube(v(0.25, 0.0, 0.0), v(0.20, 0.004, 0.09), 0.0);
        b.pop();
    }
    b.pop();
    b.pop();

    // ---- The washing line, from the house to a pole. It is somebody's Thursday.
    let (a, e) = (v(-8.50, 2.30, -4.95), v(4.4, 2.42, -4.4));
    b.with(paint(0xb9c4c2)).cylinder(e.with_y(0.0), e + Vec3::Y * 0.12, 0.032, 0.026, 9, true);
    b.with(paint(0x8a9698)).cylinder(e.with_y(0.0), e.with_y(0.10), 0.16, 0.10, 12, true);
    let on = |t: f32| a.lerp(e, t) - Vec3::Y * 0.36 * 4.0 * t * (1.0 - t);
    let rope: Vec<Vec3> = (0..=30).map(|i| on(i as f32 / 30.0)).collect();
    b.with(paint(0xf4ede0)).tube(&rope, &[0.0055; 31], 4, 1.0, Vec3::Y, false);
    let along = (e - a).with_y(0.0).normalize();
    let yaw = (-along.z).atan2(along.x);
    // Where, how wide, how long, what colour, and how much of the wind it takes.
    for (i, (t, w, h, c, blow)) in [
        (0.30f32, 0.62f32, 0.95f32, 0xf4ede0u32, 0.20f32), (0.375, 0.62, 0.95, 0x8fbcb8, 0.24), (0.46, 0.44, 0.60, 0xe59a7c, 0.17), (0.525, 0.34, 0.52, 0xffcf7a, 0.15),
        (0.60, 0.70, 1.02, 0xe9dcc0, 0.22), (0.69, 0.40, 0.56, 0x7fa9c0, 0.16),
    ].into_iter().enumerate() {
        let n = 7;
        b.at(on(t), Quat::from_rotation_y(yaw));
        for back in [false, true] {
            b.with(paint(c).tint(if back { 0.86 } else { 1.0 }));
            let start = b.mesh.verts.len() as u32;
            for k in 0..=n {
                let y = k as f32 / n as f32;
                for j in 0..=n {
                    let x = j as f32 / n as f32 - 0.5;
                    let z = blow * y * y * (1.0 + 0.4 * (x * 9.0 + i as f32).sin()) + 0.014 * (x * 26.0 + i as f32).sin() * (1.0 - 0.5 * y);
                    let slope = v(-0.36 * (x * 26.0 + i as f32).cos(), blow * 1.4 * y, 1.0).normalize();
                    b.vert(v(x * w, -h * y, z), if back { -slope } else { slope }, Vec2::new(x, y));
                }
            }
            for k in 0..n {
                for j in 0..n {
                    let q = start + k * (n + 1) + j;
                    if back { b.quad_idx(q, q + 1, q + n + 2, q + n + 1); } else { b.quad_idx(q, q + n + 1, q + n + 2, q + 1); }
                }
            }
        }
        b.with(wood(0xd9b683));
        for s in [-0.42f32, 0.42] {
            b.cube(v(s * w, -0.012, 0.0), v(0.007, 0.034, 0.010), 0.0);
        }
        b.pop();
    }
    // Socks, and one glove, dark. The other one of the pair is not here.
    for (t, c) in [(0.775f32, 0xe0503au32), (0.800, 0xe0503a), (0.835, 0x5f918f)] {
        b.at(on(t), Quat::from_rotation_y(yaw));
        b.with(paint(c));
        b.tube(&[v(0.0, 0.0, 0.0), v(0.0, -0.14, 0.012), v(0.01, -0.20, 0.025), v(0.075, -0.235, 0.035)], &[0.036, 0.034, 0.036, 0.024], 8, 0.55, Vec3::Z, true);
        b.with(wood(0xd9b683)).cube(v(0.0, 0.0, 0.0), v(0.007, 0.030, 0.026), 0.0);
        b.pop();
    }
    b.at(on(0.885), Quat::from_rotation_y(yaw));
    b.with(cloth(0x4a545c));
    cushion(&mut b, v(0.0, -0.085, 0.006), v(0.045, 0.062, 0.014), 2.8, 2);
    for i in 0..4 {
        b.cylinder(v(-0.032 + 0.021 * i as f32, -0.13, 0.008), v(-0.036 + 0.024 * i as f32, -0.215 + 0.012 * (i as f32 - 1.5).abs(), 0.014), 0.0105, 0.0085, 6, true);
    }
    b.cylinder(v(0.040, -0.075, 0.006), v(0.078, -0.135, 0.010), 0.0105, 0.0085, 6, true);
    b.with(wood(0xd9b683)).cube(v(0.0, -0.010, 0.006), v(0.007, 0.032, 0.022), 0.0);
    b.pop();

    // ---- The loft. TOOLS, it says on the door. The tools are cooing.
    b.at(v(-10.8, 0.0, 4.0), Quat::IDENTITY);
    b.with(wood(0xb98f66));
    for x in [-0.95f32, 0.95] {
        for z in [-0.52f32, 0.52] {
            block(&mut b, (x - 0.04, x + 0.04), (0.0, 0.55), (z - 0.04, z + 0.04), 0.0);
        }
    }
    b.with(paint(0x8fb5b0));
    block(&mut b, (-1.05, 1.05), (0.50, 1.62), (-0.60, 0.60), 0.0);
    b.with(paint(0x7fa6a1));
    for i in 0..15 {
        let x = -1.05 + 0.15 * i as f32;
        block(&mut b, (x - 0.005, x + 0.005), (0.50, 1.62), (-0.606, 0.606), 0.0);
    }
    b.with(paint(0xc9775c));
    let (e0, e1) = (0.80f32, 0.44f32);
    b.quad(v(-1.2, 1.56, e0), v(1.2, 1.56, e0), v(1.2, 1.56 + e1, 0.0), v(-1.2, 1.56 + e1, 0.0));
    b.quad(v(1.2, 1.56, -e0), v(-1.2, 1.56, -e0), v(-1.2, 1.56 + e1, 0.0), v(1.2, 1.56 + e1, 0.0));
    b.with(paint(0x9c5f4a));
    b.quad(v(1.2, 1.555, e0), v(-1.2, 1.555, e0), v(-1.2, 1.555 + e1, 0.0), v(1.2, 1.555 + e1, 0.0));
    b.with(paint(0x8fb5b0));
    for x in [-1.05f32, 1.05] {
        let s = x.signum();
        let (p, q, t) = (v(x, 1.60, 0.60 * s), v(x, 1.60, -0.60 * s), v(x, 1.60 + e1 * 0.86, 0.0));
        b.tri3(p, q, t);
    }
    for i in 0..5 {
        let x = -0.70 + 0.35 * i as f32;
        b.with(paint(0x5f6f72));
        b.at(v(x, 1.30, 0.608), Quat::IDENTITY);
        spot(&mut b, Vec3::ZERO, 0.095, 16);
        card(&mut b, v(0.0, -0.055, 0.0), 0.190, 0.11);
        b.pop();
    }
    b.with(wood(0xd3b086));
    block(&mut b, (-0.95, 0.95), (1.165, 1.190), (0.60, 0.84), 0.004);
    b.with(paint(0xfaf4e2));
    card(&mut b, v(0.0, 0.86, 0.610), 0.62, 0.22);
    b.with(paint(INK));
    write_at(&mut b, v(0.0, 0.86, 0.6112), "TOOLS", 0.115, 0.18);
    for (x, yaw, tilt) in [(-0.62f32, 0.3f32, 0.1f32), (-0.18, -0.5, -0.1), (0.58, 0.1, 0.35)] {
        b.at(v(x, 1.190, 0.73), Quat::from_rotation_y(yaw));
        pigeon(&mut b, tilt);
        b.pop();
    }
    b.at(v(0.35, 1.56 + e1 - 0.01, 0.0), Quat::from_rotation_y(1.9));
    pigeon(&mut b, 0.0);
    b.pop();
    b.pop();
    // Those who have come for the crumbs.
    for (x, z, yaw, tilt) in [(-8.9f32, 5.6f32, 0.6f32, 0.9f32), (-8.3, 5.1, 2.4, 0.0), (-9.2, 6.4, -1.0, 1.0), (4.9, 3.9, 2.6, 0.5), (X, 5.2, 1.9, 0.0), (X, 4.5, 1.2, 0.2)] {
        b.at(v(x, if x > 12.0 { EDGE + 0.035 } else { 0.0 }, z), Quat::from_rotation_y(yaw));
        pigeon(&mut b, tilt);
        b.pop();
    }

    // ---- Halvard's garden: three troughs at the south wall, tomatoes, beans, and sunflowers that look
    // to the east like everybody up here.
    for (i, x) in [-4.9f32, -0.6, 3.7].into_iter().enumerate() {
        b.at(v(x, 0.0, 7.80), Quat::IDENTITY);
        b.with(wood([0xc9a67c, 0xbd9a72, 0xd3b086][i]));
        for z in [-0.46f32, 0.46] {
            for k in 0..3 {
                b.cube(v(0.0, 0.09 + 0.165 * k as f32, z), v(1.42, 0.078, 0.018), 0.004);
            }
        }
        for s in [-1.42f32, 1.42] {
            for k in 0..3 {
                b.cube(v(s, 0.09 + 0.165 * k as f32, 0.0), v(0.018, 0.078, 0.46), 0.004);
            }
        }
        b.with(paint(0x7a5c46));
        mat(&mut b, -1.41, 1.41, -0.45, 0.45, 0.45);
        match i {
            0 => {
                for k in 0..5 {
                    let q = v(-1.1 + 0.55 * k as f32, 0.45, r.s() * 0.12);
                    b.with(wood(0xd3b086)).cylinder(q, q + Vec3::Y * 1.15, 0.010, 0.008, 5, true);
                    for j in 0..9 {
                        let a = j as f32 * 2.4;
                        let out = v(a.cos(), 0.35, a.sin());
                        leaf(&mut b, q + Vec3::Y * (0.12 + 0.105 * j as f32), out, Vec3::Y, 0.21, 0.12, 0.45, [0x6fa866, 0x5f9a5c, 0x82b872][j % 3]);
                        if j % 2 == 1 {
                            b.with(gloss([0xe0503a, 0xe8703a, 0x9cba5c][(j + k) % 3]));
                            cushion(&mut b, q + v(a.cos() * 0.085, 0.10 + 0.10 * j as f32, a.sin() * 0.085), Vec3::splat(0.030), 2.0, 1);
                        }
                    }
                }
            }
            1 => {
                for k in 0..26 {
                    let q = v(r.s() * 1.3, 0.45, r.s() * 0.36);
                    let a = k as f32 * 2.4;
                    for j in 0..3 {
                        let d = v((a + j as f32 * 2.1).cos(), 0.9, (a + j as f32 * 2.1).sin());
                        leaf(&mut b, q, d, Vec3::Y, r.range(0.17, 0.27), 0.085, 0.55, [0x8fc06f, 0x6fa866, 0xa9cf82][k % 3]);
                    }
                }
            }
            _ => {
                for k in 0..4 {
                    let q = v(-1.0 + 0.66 * k as f32, 0.45, r.s() * 0.15);
                    let h = [1.42f32, 1.72, 1.55, 1.28][k];
                    let bend = v(0.10, 0.0, 0.0);
                    b.with(paint(0x7fae5f));
                    b.tube(&[q, q + v(0.01, h * 0.6, 0.0), q + v(0.03, h * 0.95, 0.0), q + v(0.03, h, 0.0) + bend], &[0.017, 0.015, 0.013, 0.012], 7, 1.0, Vec3::Z, true);
                    for j in 0..6 {
                        let a = j as f32 * 2.4;
                        leaf(&mut b, q + v(0.01, h * (0.18 + 0.12 * j as f32), 0.0), v(a.cos(), 0.35, a.sin()), Vec3::Y, 0.30, 0.19, 0.55, [0x6fa866, 0x82b872][j % 2]);
                    }
                    // The face, a little below the sun.
                    b.at(q + v(0.03, h, 0.0) + bend, Quat::from_rotation_y(PI * 0.5) * Quat::from_rotation_x(-0.10));
                    for ring in 0..2 {
                        for j in 0..15 {
                            let a = (j as f32 + 0.5 * ring as f32) / 15.0 * TAU;
                            let d = v(a.cos(), a.sin(), 0.10 + 0.16 * ring as f32);
                            leaf(&mut b, d * 0.070 * v(1.0, 1.0, 0.0) + Vec3::Z * 0.006 * ring as f32, d, Vec3::Z, 0.125 - 0.018 * ring as f32, 0.052, 0.0, [0xffc53a, 0xffb02e][ring]);
                        }
                    }
                    b.with(paint(0x7a5236));
                    cushion(&mut b, v(0.0, 0.0, 0.012), v(0.082, 0.082, 0.026), 2.2, 2);
                    b.with(paint(0x5f3f2c));
                    cushion(&mut b, v(0.0, 0.0, 0.026), v(0.046, 0.046, 0.018), 2.0, 2);
                    b.pop();
                }
            }
        }
        b.pop();
    }
    // Herbs in mugs that have been declared lost downstairs: three boards against the west wall.
    b.at(v(-12.42, 0.0, -0.6), Quat::from_rotation_y(PI * 0.5));
    b.with(wood(0xc9a67c));
    for (k, y) in [0.30f32, 0.62, 0.94].into_iter().enumerate() {
        let z = 0.17 - 0.13 * k as f32;
        block(&mut b, (-1.55, 1.55), (y - 0.022, y), (z - 0.10, z + 0.10), 0.004);
    }
    for s in [-1.45f32, 0.0, 1.45] {
        b.beam(v(s, 0.0, 0.26), v(s, 0.96, -0.12), 0.030, 0.045, Vec3::Z, 0.0);
    }
    const LOST: [u32; 7] = [0xd98c64, 0x5f918f, 0xe0b45e, 0xf4ede0, 0xc4665a, 0x5f8fa8, 0xd9a0a0];
    for (k, y) in [0.30f32, 0.62, 0.94].into_iter().enumerate() {
        let z = 0.17 - 0.13 * k as f32;
        for i in 0..9 {
            let x = -1.36 + 0.34 * i as f32;
            let c = LOST[(i * 3 + k * 2) % 7];
            mug(&mut b, v(x, y, z), r.f() * TAU, c, None);
            b.with(paint(0x6b4f3c));
            b.at(v(x, y + 0.080, z), Quat::IDENTITY);
            b.disc(0.0, 0.0352, 10, true);
            let green = [0x7fb56a, 0x5f9a5c, 0x9cc77c, 0x8fae8a, 0x6fa866][(i + k) % 5];
            let tall = [0.10f32, 0.16, 0.07, 0.13][(i * 5 + k) % 4];
            for j in 0..9 {
                let a = j as f32 * 2.4;
                let q = v(a.cos(), 0.0, a.sin()) * 0.020;
                if (i + k) % 3 == 1 {
                    b.with(paint(green));
                    b.tuft(q, Vec3::Y + q * 9.0, q.normalize_or(Vec3::X), tall * 1.25, 0.0045, 0.25);
                } else {
                    leaf(&mut b, q * 0.5 + Vec3::Y * tall * 0.10 * j as f32, v(a.cos(), 0.9, a.sin()), Vec3::Y, 0.062, 0.036, 0.35, green);
                }
            }
            b.pop();
        }
    }
    b.pop();

    // ---- A skylight, over what must be the cupboard, and a deck chair that has given up.
    b.at(v(8.8, 0.0, 6.5), Quat::IDENTITY);
    b.with(paint(0xd8d2c4));
    block(&mut b, (-0.86, 0.86), (0.0, 0.34), (-0.86, 0.86), 0.01);
    b.with(gloss(0xa9cfd8));
    let top = v(0.0, 0.78, 0.0);
    for i in 0..4 {
        let q = |k: usize| { let a = (k as f32 + 0.5) * PI * 0.5; v(a.cos(), 0.0, a.sin()) * 0.80 * 2f32.sqrt() + Vec3::Y * 0.34 };
        b.tri3(q(i + 1), q(i), top);
    }
    b.with(paint(0x8fa3a4));
    for i in 0..4 {
        let a = (i as f32 + 0.5) * PI * 0.5;
        b.beam(v(a.cos(), 0.0, a.sin()) * 0.80 * 2f32.sqrt() + Vec3::Y * 0.35, top + Vec3::Y * 0.01, 0.035, 0.035, Vec3::Y, 0.0);
    }
    b.pop();

    // ---- The best place. A folding chair, a crate, a lamp, and its cable all the way to the door.
    let s = SPOTS.iter().find(|s| s.0 == "roof chair").expect("a chair");
    b.at(v(s.1, 0.0, s.2), Quat::from_rotation_y(s.3));
    folding_chair(&mut b);
    b.pop();
    b.at(LAMP, Quat::IDENTITY);
    b.with(wood(0xb98f66));
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        block(&mut b, (x * 0.19 - 0.018, x * 0.19 + 0.018), (0.0, 0.40), (z * 0.19 - 0.018, z * 0.19 + 0.018), 0.0);
    }
    b.with(wood(0xcfa87a));
    for k in 0..3 {
        let y = 0.07 + 0.135 * k as f32;
        for s in [-1.0f32, 1.0] {
            b.cube(v(0.0, y, s * 0.205), v(0.215, 0.048, 0.010), 0.003);
            b.cube(v(s * 0.205, y, 0.0), v(0.010, 0.048, 0.205), 0.003);
        }
    }
    for k in 0..4 {
        b.cube(v(-0.162 + 0.108 * k as f32, 0.408, 0.0), v(0.049, 0.010, 0.214), 0.003);
    }
    b.at(Vec3::Y * 0.42, Quat::IDENTITY);
    lamp(&mut b, false);
    b.pop();
    mug(&mut b, v(0.13, 0.42, 0.14), 0.7, 0xf4ede0, Some(0x8a5f43));
    b.pop();
    let cable: Vec<Vec3> = {
        let p = [LAMP + v(-0.06, 0.45, 0.10), LAMP + v(-0.27, 0.36, 0.14), LAMP + v(-0.34, 0.012, 0.18), v(9.6, 0.012, -2.2), v(6.2, 0.012, -3.4), v(1.8, 0.012, -4.4), v(-3.0, 0.012, -4.1), v(-7.2, 0.012, -5.2), v(-8.55, 0.012, -5.72)];
        (0..=70).map(|i| curve(&p, i as f32 / 70.0)).map(|q| q.with_y(q.y.max(0.012))).collect()
    };
    b.with(cloth(0x9c6b52)).tube(&cable, &[0.0065; 71], 5, 1.0, Vec3::Y, true);
    b.finish()
}

/// Slats and a frame like an X. It has folded up under three people, and never under Halvard.
fn folding_chair(b: &mut Builder) {
    let m = wood(0xa9794f);
    b.at(v(0.0, 0.0, 0.07), Quat::IDENTITY);
    for s in [-1.0f32, 1.0] {
        b.with(m);
        b.beam(v(s * 0.225, 0.0, -0.26), v(s * 0.215, 0.88, 0.30), 0.022, 0.040, Vec3::Z, 0.004);
        b.beam(v(s * 0.200, 0.0, 0.27), v(s * 0.200, 0.46, -0.17), 0.022, 0.036, Vec3::Z, 0.004);
        b.with(brass()).cylinder(v(s * 0.186, 0.235, 0.045), v(s * 0.240, 0.235, 0.045), 0.012, 0.012, 8, true);
    }
    for i in 0..6 {
        b.with(wood([0xb98a5c, 0xad7d52][i % 2]));
        b.cube(v(0.0, 0.452, -0.175 + 0.070 * i as f32), v(0.205, 0.009, 0.029), 0.004);
    }
    for (y, z) in [(0.70f32, 0.186f32), (0.78, 0.236), (0.86, 0.287)] {
        b.with(wood(0xb98a5c));
        b.at(v(0.0, y, z), Quat::from_rotation_x(0.56));
        b.cube(Vec3::ZERO, v(0.215, 0.032, 0.008), 0.004);
        b.pop();
    }
    b.with(m);
    b.cylinder(v(-0.22, 0.10, -0.196), v(0.22, 0.10, -0.196), 0.010, 0.010, 7, true);
    // A blanket over the back, for later in the year.
    b.with(cloth(0xc98f77));
    b.at(v(0.0, 0.80, 0.262), Quat::from_rotation_x(0.56));
    for (z, k) in [(0.016f32, 1.0f32), (-0.016, 0.9)] {
        b.with(cloth(0xc98f77).tint(k));
        b.cube(v(0.03, -0.06, z), v(0.150, 0.155, 0.006), 0.004);
        b.with(cloth(0xf1e0bf).tint(k));
        b.cube(v(0.03, -0.15, z), v(0.151, 0.014, 0.0068), 0.0);
    }
    b.pop();
    b.pop();
}

/// The lamp that is always on for whoever is last: a brass foot, a shade of amber glass, a chain to
/// pull. `lit`: only what shines, to be put over the other.
fn lamp(b: &mut Builder, lit: bool) {
    let shade = [(0.126f32, 0.250f32), (0.118, 0.300), (0.078, 0.352), (0.030, 0.372)];
    if lit {
        b.with(Mat::glow(0xffb04a, 1.9));
        b.lathe(&rounded(&shade.map(|p| (p.0 + 0.0015, p.1 + 0.001)), 10), 20, false);
        b.with(Mat::glow(0xffe2a8, 4.0));
        cushion(b, v(0.0, 0.275, 0.0), v(0.030, 0.036, 0.030), 2.0, 2);
        return;
    }
    b.with(brass());
    b.lathe(&rounded(&[(0.0, 0.0), (0.088, 0.0), (0.084, 0.014), (0.036, 0.030), (0.014, 0.060), (0.012, 0.150), (0.020, 0.170), (0.010, 0.200), (0.009, 0.262)], 20), 16, false);
    b.with(gloss(0xd9a865));
    b.lathe(&rounded(&shade, 10), 20, false);
    b.with(gloss(0xf4dfb4));
    b.lathe(&rounded(&[(0.028, 0.368), (0.075, 0.349), (0.115, 0.298), (0.1235, 0.250)], 8), 20, false);
    b.with(brass());
    b.lathe(&[(0.0, 0.398), (0.008, 0.396), (0.012, 0.386), (0.032, 0.372)], 12, false);
    let chain: Vec<Vec3> = (0..=6).map(|i| v(0.058, 0.262 - 0.020 * i as f32, 0.030)).collect();
    b.tube(&chain, &[0.0022; 7], 4, 1.0, Vec3::Z, false);
    cushion(b, v(0.058, 0.136, 0.030), Vec3::splat(0.0075), 2.0, 1);
    b.with(gloss(0xf7f1e3));
    cushion(b, v(0.0, 0.275, 0.0), v(0.028, 0.034, 0.028), 2.0, 2);
}

/// A cable drum on its side, and four things to sit on, of which none matches.
fn drum() -> Mesh {
    let mut b = Builder::new();
    b.at(DRUM + Vec3::Y * DECK, Quat::IDENTITY);
    for (y, c) in [(0.045f32, 0xc9a67cu32), (0.675, 0xd3b086)] {
        let n = 9;
        for i in 0..n {
            // Boards sawn round.
            let x0 = -0.62 + 1.24 * i as f32 / n as f32;
            let x1 = -0.62 + 1.24 * (i + 1) as f32 / n as f32 - 0.006;
            let h = |x: f32| (0.62f32 * 0.62 - x * x).max(0.0).sqrt().max(0.10);
            b.with(wood(c).tint(0.94 + 0.10 * hash01(i, 0, 3)));
            b.at(v(0.0, y - 0.045, 0.0), Quat::from_rotation_x(-PI * 0.5));
            b.prism(&[Vec2::new(x0, -h(x0)), Vec2::new((x0 + x1) * 0.5, -h((x0 + x1) * 0.5)), Vec2::new(x1, -h(x1)), Vec2::new(x1, h(x1)), Vec2::new((x0 + x1) * 0.5, h((x0 + x1) * 0.5)), Vec2::new(x0, h(x0))], 0.0, if y > 0.5 { 0.090 } else { 0.070 });
            b.pop();
        }
    }
    b.with(wood(0xb98f66)).cylinder(v(0.0, 0.06, 0.0), v(0.0, 0.64, 0.0), 0.30, 0.30, 18, false);
    b.with(paint(0x6f7d80)).cylinder(v(0.0, 0.715, 0.0), v(0.0, 0.7225, 0.0), 0.055, 0.055, 14, true);
    for i in 0..4 {
        let a = i as f32 * PI * 0.5 + 0.7;
        b.cylinder(v(a.cos() * 0.25, 0.715, a.sin() * 0.25), v(a.cos() * 0.25, 0.7235, a.sin() * 0.25), 0.020, 0.020, 8, true);
    }
    b.pop();
    let mut seat = |name: &str, f: &mut dyn FnMut(&mut Builder)| {
        let s = SPOTS.iter().find(|s| s.0 == name).expect("a seat");
        b.at(v(s.1, DECK, s.2), Quat::from_rotation_y(s.3));
        f(&mut b);
        b.pop();
    };
    // Yours came up in the lift, by itself, on a Sunday.
    seat("roof you", &mut |b| swivel(b, 0x6f9c98));
    seat("roof 1", &mut |b| plain_chair(b, 0xe0a24f));
    // Canvas, three stripes, one splinter.
    seat("roof 2", &mut |b| {
        b.at(v(0.0, 0.0, 0.07), Quat::IDENTITY);
        for s in [-1.0f32, 1.0] {
            b.with(wood(0xcfa87a));
            b.beam(v(s * 0.27, 0.0, -0.30), v(s * 0.27, 0.92, 0.36), 0.026, 0.046, Vec3::Z, 0.004);
            b.beam(v(s * 0.24, 0.0, 0.36), v(s * 0.24, 0.49, -0.26), 0.026, 0.042, Vec3::Z, 0.004);
        }
        for (y, z) in [(0.90f32, 0.345f32), (0.475, -0.245), (0.09, -0.235)] {
            b.with(wood(0xcfa87a)).cylinder(v(-0.27, y, z), v(0.27, y, z), 0.014, 0.014, 8, true);
        }
        let p = |t: f32| curve(&[v(0.0, 0.905, 0.345), v(0.0, 0.62, 0.215), v(0.0, 0.445, 0.085), v(0.0, 0.440, -0.10), v(0.0, 0.485, -0.245)], t);
        for j in 0..5 {
            let (x0, x1) = (-0.235 + 0.094 * j as f32, -0.235 + 0.094 * (j + 1) as f32);
            for i in 0..12 {
                let (q, e) = (p(i as f32 / 12.0), p((i + 1) as f32 / 12.0));
                let c = [0xe9785a, 0xf6ecd6][j % 2];
                b.with(cloth(c));
                b.quad(q + Vec3::X * x1, q + Vec3::X * x0, e + Vec3::X * x0, e + Vec3::X * x1);
                b.with(cloth(c).tint(0.8));
                let d = v(0.0, -0.004, 0.0);
                b.quad(q + d + Vec3::X * x0, q + d + Vec3::X * x1, e + d + Vec3::X * x1, e + d + Vec3::X * x0);
            }
        }
        b.pop();
    });
    // A crate for lemonade, and a cushion from the ledge downstairs.
    seat("roof 3", &mut |b| {
        b.at(v(0.0, 0.0, 0.07), Quat::IDENTITY);
        b.with(paint(0x5f8fa8));
        for y in [(0.0f32, 0.05f32), (0.17, 0.27), (0.36, 0.41)] {
            block(b, (-0.20, 0.20), y, (-0.16, 0.16), 0.006);
        }
        for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            block(b, (x * 0.18 - 0.022, x * 0.18 + 0.022), (0.0, 0.41), (z * 0.14 - 0.022, z * 0.14 + 0.022), 0.0);
        }
        b.with(paint(0xf4ede0));
        write_at(b, v(0.0, 0.220, 0.1612), "FIZZ", 0.060, 0.18);
        b.with(cloth(0xe9c06a));
        cushion(b, v(0.0, 0.440, 0.0), v(0.235, 0.034, 0.205), 4.5, 3);
        b.pop();
    });
    b.finish()
}

/// What lies on the drum: 1 a box, 2 the box open, 3 the plan inside of its lid, 4 and what everybody
/// brings.
fn pizza(stage: usize) -> Mesh {
    let mut b = Builder::new();
    let (s, h) = (0.205f32, 0.042f32);
    let card_ = paint(0xd6ab74);
    let inside = paint(0xe6c79a);
    let side = |b: &mut Builder| {
        for (n, a) in [(0, 0.0f32), (1, PI * 0.5), (2, PI), (3, -PI * 0.5)] {
            b.at(Vec3::ZERO, Quat::from_rotation_y(a));
            b.with(card_.tint(if n % 2 == 0 { 1.0 } else { 0.93 }));
            b.cube(v(0.0, h * 0.5, s - 0.002), v(s, h * 0.5, 0.002), 0.0);
            b.pop();
        }
    };
    b.with(card_);
    mat(&mut b, -s, s, -s, s, 0.0015);
    side(&mut b);
    if stage == 1 {
        b.with(card_.tint(1.06)).cube(v(0.0, h, 0.0), v(s, 0.002, s), 0.0);
        b.at(v(0.0, h + 0.0026, 0.0), Quat::from_rotation_x(-PI * 0.5));
        b.with(paint(0xb5493a));
        let ring: Vec<Vec2> = (0..=30).map(|i| { let a = i as f32 / 30.0 * TAU; Vec2::new(a.cos(), a.sin()) * 0.135 }).collect();
        line(&mut b, &ring, 0.0045);
        write_at(&mut b, v(0.0, 0.028, 0.0), "SOL'S", 0.062, 0.18);
        write_at(&mut b, v(0.0, -0.045, 0.0), "ALSO PIZZA", 0.030, 0.17);
        b.pop();
        return b.finish();
    }
    // Two slices left, and nobody wants to be the one.
    b.with(inside);
    mat(&mut b, -s + 0.004, s - 0.004, -s + 0.004, s - 0.004, 0.0030);
    for (a, d) in [(0.35f32, 0.0f32), (2.9, 0.02)] {
        b.at(v(-0.03 + d, 0.004, 0.03), Quat::from_rotation_y(a));
        let p = |r: f32, t: f32, y: f32| v(r * t.cos(), y, -r * t.sin());
        for k in 0..4 {
            let (t0, t1) = (0.19 * k as f32, 0.19 * (k + 1) as f32);
            b.with(paint(0xf0bf6a));
            b.tri3(v(0.0, 0.008, 0.0), p(0.135, t0, 0.008), p(0.135, t1, 0.008));
            b.with(paint(0xcf8a4a));
            b.quad(p(0.135, t0, 0.0), p(0.135, t1, 0.0), p(0.135, t1, 0.017), p(0.135, t0, 0.017));
            b.quad(p(0.135, t0, 0.017), p(0.135, t1, 0.017), p(0.115, t1, 0.013), p(0.115, t0, 0.013));
        }
        b.with(paint(0xc4543f));
        for (r, t) in [(0.055f32, 0.35f32), (0.090, 0.18), (0.092, 0.58)] {
            b.at(p(r, t, 0.0092), Quat::IDENTITY);
            b.disc(0.0, 0.013, 10, true);
            b.pop();
        }
        b.pop();
    }
    // The lid, laid back on the wood, inside up. It is as good as any table of a general.
    b.at(v(0.0, 0.004, -s * 2.0 - 0.004), Quat::IDENTITY);
    b.with(inside).cube(Vec3::ZERO, v(s, 0.0025, s), 0.0);
    b.with(paint(0xd6ab74)).cube(v(0.0, 0.006, -s), v(s, 0.008, 0.002), 0.0);
    b.at(v(0.0, 0.0032, 0.0), Quat::from_rotation_x(-PI * 0.5));
    if stage >= 3 {
        plan(&mut b, s, stage >= 4);
    }
    b.pop();
    if stage >= 3 {
        // The salt is the Lamplighter. Nobody has said so.
        b.with(gloss(0xf4f0e6)).cylinder(v(0.118, 0.003, -0.040), v(0.118, 0.052, -0.040), 0.013, 0.010, 10, true);
        b.with(steel(0xaab4b6)).cylinder(v(0.118, 0.052, -0.040), v(0.118, 0.062, -0.040), 0.0105, 0.0085, 10, true);
        for (x, z, c) in [(-0.050f32, -0.026f32, 0xe0503au32), (-0.066, -0.048, 0xffb648), (-0.050, -0.066, 0x5f918f), (-0.086, -0.030, 0xf4ede0)] {
            b.with(gloss(c)).cylinder(v(x, 0.003, z), v(x, 0.009, z), 0.0095, 0.0085, 10, true);
        }
        b.with(paint(0x5f8fa8)).cylinder(v(-0.02, 0.009, 0.165), v(0.115, 0.009, 0.185), 0.0050, 0.0050, 6, true);
        b.with(paint(DARK)).cylinder(v(0.115, 0.009, 0.185), v(0.140, 0.009, 0.189), 0.0050, 0.0044, 6, true);
    }
    b.pop();
    b.finish()
}
/// The Avenue as somebody draws it who has been beaten on it: two rows of lamps, a round place at the
/// end, arrows, a question mark. On the local XY plane, north up.
fn plan(b: &mut Builder, s: f32, names: bool) {
    b.with(paint(INK));
    let y = 0.048;
    for d in [-0.034f32, 0.034] {
        line(b, &[Vec2::new(-s + 0.022, y + d), Vec2::new(-0.02, y + d * 1.05), Vec2::new(0.082, y + d * 0.96)], 0.0011);
    }
    let ring = |c: Vec2, r: f32, n: usize| -> Vec<Vec2> { (0..=n).map(|i| { let a = i as f32 / n as f32 * TAU * 1.03; c + Vec2::new(a.cos(), a.sin()) * r * (1.0 + 0.03 * (a * 3.0).sin()) }).collect() };
    line(b, &ring(Vec2::new(0.128, y), 0.050, 26), 0.0011);
    for i in 0..8 {
        for d in [-0.034f32, 0.034] {
            b.with(paint(if i < 3 { INK } else { 0xd98a2e }));
            line(b, &ring(Vec2::new(-s + 0.040 + 0.030 * i as f32, y + d), 0.0052, 9), 0.0010);
            if i < 3 {
                let c = Vec2::new(-s + 0.040 + 0.030 * i as f32, y + d);
                line(b, &[c - Vec2::splat(0.0045), c + Vec2::splat(0.0045)], 0.0010);
            }
        }
    }
    // Round behind him, while somebody is loud in front.
    b.with(paint(0xc4543f));
    line(b, &[Vec2::new(-0.060, y - 0.010), Vec2::new(0.010, y - 0.062), Vec2::new(0.095, y - 0.078), Vec2::new(0.168, y - 0.050), Vec2::new(0.176, y - 0.012)], 0.0015);
    line(b, &[Vec2::new(0.166, y - 0.024), Vec2::new(0.176, y - 0.010), Vec2::new(0.186, y - 0.025)], 0.0015);
    write_at(b, v(0.152, y + 0.074, 0.0), "WHEN?", 0.019, 0.16);
    b.with(paint(INK));
    write_at(b, v(-0.090, y + 0.098, 0.0), "FRIDAY, MIDNIGHT", 0.0175, 0.16);
    line(b, &[Vec2::new(-0.185, y + 0.084), Vec2::new(0.010, y + 0.086)], 0.0009);
    if names {
        // Each in their own hand. Beside the last name stands nothing.
        for (i, (n, c, h)) in [("NELL: THE DOOR", 0x4f7f7eu32, 0.0140f32), ("TAM: THE WIKI, ALL OF IT", 0xb5493a, 0.0125), ("DOM: THE OTHER GLOVE", 0x46545c, 0.0130), ("YOU: WHAT HE SAID", 0x4f6f9a, 0.0135), ("ADDIE:", 0x46545c, 0.0135)].into_iter().enumerate() {
            b.with(paint(c));
            write_at(b, v(-s + 0.022 + long(n) * h * 0.5, -0.058 - 0.0285 * i as f32, 0.0), n, h, 0.155);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Library;
    use crate::sets::Zone;

    #[test]
    fn one_can_walk_everywhere() {
        let mut lib = Library::default();
        let w = World::only(Zone::Roof, &mut lib);
        town::walkable(&w, AT, Vec2::new(-7.0, -5.0), &SPOTS, 1.2);
    }
}
