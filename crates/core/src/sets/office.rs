//! The fourteenth floor: Breach Notices, Pell & Ardent. Twenty years of people, seen by somebody who
//! is fond of them.
//!
//! The plan, 26 x 18 m, seen from above with the north at the top:
//!
//! ```text
//!   stairs |cup-  | files  Bartleby  files | kitchen      | meeting room
//!          |board |     packing table      |   round table|  behind glass
//!   lifts  |reception                      |______________|_______ door
//!   lifts  |        shelf of files     trolley                     window
//!   (way in)
//!   badge  lockers  | you  | Osman         | Bea  | plants | post | Dom
//!   camera          | Nell | Tam           | Gwen | free   |      | behind his shelf
//!   ======================= windows, and a ledge to sit on ==================
//! ```
//!
//! What stands still is built once. What depends on the hour, the weather and the power is put on top
//! of it by [`draw`]: the lamps, which go out row by row, the screens, the clock, the rain, the city
//! after dark. [`KNOBS`] says what a stretch may turn.

use super::office_bits::*;
use super::office_city;
use super::office_shell;
use super::Air;
use crate::math::*;
use crate::mesh::*;
use crate::scene::{DrawList, Env, Inst, Light};
use crate::world::{Placer, Spot, World};
use glam::{Quat, Vec2, Vec3, Vec4};

pub const AT: Vec3 = Vec3::new(-8000.0, 0.0, -3000.0);

/// Half the length of the floor, half its depth, and how high the ceiling hangs.
pub(super) const X: f32 = 13.0;
pub(super) const Z: f32 = 9.0;
pub(super) const TOP: f32 = 3.5;
/// The wall behind reception: where it stands, and where it ends going south.
pub(super) const LOBBY: f32 = -7.6;
pub(super) const SCREEN: f32 = -1.7;
/// The east and the south wall of the stationery cupboard.
pub(super) const CUPBOARD: (f32, f32) = (-5.0, -6.5);
/// Where one stands before the door to the stairs.
pub(super) const STAIRS: (f32, f32) = (-11.4, -7.9);
/// The middle of both lifts, going south.
pub(super) const LIFTS: [f32; 2] = [-3.5, -1.0];
/// The west and the south end of the kitchen floor.
pub(super) const KITCHEN: (f32, f32) = (1.3, -4.7);
/// The west and the south wall of the meeting room, how far the west one is solid, and its door.
pub(super) const MEET: (f32, f32) = (7.0, -2.4);
pub(super) const SOLID: f32 = -5.5;
pub(super) const DOOR: (f32, f32) = (7.3, 8.45);
/// The windows to the east: meeting room, end of the aisle, Dom.
pub(super) const EAST: [f32; 3] = [-5.7, -0.4, 5.6];
/// The place on the ledge that has cushions.
pub(super) const SILL: (f32, f32) = (-1.625, 8.42);
/// How far down the street is.
pub(super) const UP: f32 = 52.0;

/// What a stretch may turn, by the name in [`World::knobs`]:
///
/// - `rows`: how many rows of lamps have gone out, 0 to [`ROWS`]. Yours is not among them. By itself
///   it follows the clock: all burn until eight, then only yours.
/// - `your lamp`: 0 to 1, the one over your desk.
/// - `flicker`: 1 makes the lamps near the hero nervous.
pub const KNOBS: [&str; 3] = ["rows", "your lamp", "flicker"];

// ---------------------------------------------------------------- Light

/// The day at one hour: where the sun stands (from the south towards the west, and up), and what it,
/// the sky in the windows, the room and the distance look like.
struct Look {
    hour: f32,
    sun: (f32, f32),
    key: Vec3,
    sky: Vec3,
    room: Vec3,
    haze: Vec3,
}
const fn c(r: f32, g: f32, b: f32) -> Vec3 {
    Vec3::new(r, g, b)
}
const DAY: [Look; 9] = [
    Look { hour: 5.0, sun: (-1.45, 0.02), key: c(0.0, 0.0, 0.0), sky: c(0.10, 0.14, 0.26), room: c(0.045, 0.055, 0.090), haze: c(0.10, 0.14, 0.24) },
    Look { hour: 7.0, sun: (-1.10, 0.20), key: c(5.0, 3.1, 1.9), sky: c(0.62, 0.66, 0.78), room: c(0.20, 0.21, 0.25), haze: c(0.62, 0.55, 0.55) },
    Look { hour: 9.0, sun: (-0.85, 0.46), key: c(7.4, 6.7, 5.5), sky: c(0.92, 1.00, 1.08), room: c(0.32, 0.34, 0.36), haze: c(0.62, 0.74, 0.80) },
    Look { hour: 12.5, sun: (-0.10, 0.92), key: c(8.4, 8.0, 7.2), sky: c(1.00, 1.08, 1.15), room: c(0.36, 0.38, 0.39), haze: c(0.60, 0.76, 0.84) },
    Look { hour: 15.5, sun: (0.62, 0.60), key: c(8.0, 7.2, 5.8), sky: c(1.00, 1.02, 1.00), room: c(0.34, 0.35, 0.36), haze: c(0.68, 0.76, 0.78) },
    Look { hour: 17.4, sun: (0.92, 0.27), key: c(8.6, 5.4, 2.6), sky: c(1.05, 0.84, 0.64), room: c(0.27, 0.25, 0.27), haze: c(0.92, 0.66, 0.46) },
    Look { hour: 18.8, sun: (1.20, 0.05), key: c(3.6, 1.5, 0.8), sky: c(0.42, 0.34, 0.46), room: c(0.105, 0.105, 0.150), haze: c(0.50, 0.32, 0.38) },
    Look { hour: 19.9, sun: (1.45, 0.02), key: c(0.0, 0.0, 0.0), sky: c(0.085, 0.11, 0.21), room: c(0.032, 0.040, 0.072), haze: c(0.060, 0.080, 0.160) },
    Look { hour: 24.0, sun: (1.45, 0.02), key: c(0.0, 0.0, 0.0), sky: c(0.050, 0.068, 0.140), room: c(0.022, 0.028, 0.054), haze: c(0.030, 0.042, 0.092) },
];

fn look(hour: f32) -> Look {
    let h = hour.rem_euclid(24.0);
    let h = if h < DAY[0].hour { 24.0 } else { h };
    let i = DAY.iter().rposition(|l| l.hour <= h).unwrap_or(0).min(DAY.len() - 2);
    let (a, b) = (&DAY[i], &DAY[i + 1]);
    let t = saturate((h - a.hour) / (b.hour - a.hour));
    Look {
        hour: h,
        sun: (lerp(a.sun.0, b.sun.0, t), lerp(a.sun.1, b.sun.1, t)),
        key: a.key.lerp(b.key, t),
        sky: a.sky.lerp(b.sky, t),
        room: a.room.lerp(b.room, t),
        haze: a.haze.lerp(b.haze, t),
    }
}

/// How bright the storm flashes right now, 0 to 1: two strokes, then eleven seconds of nothing. The
/// thunder is somebody else's, and comes about two seconds later.
pub fn lightning(air: &Air) -> f32 {
    if air.storm < 0.6 {
        return 0.0;
    }
    let n = (air.time / 11.0).floor();
    let t = air.time - n * 11.0 - 3.0 - 3.5 * hash01(n as i32, 0, 14);
    let one = |t: f32, len: f32| if t > 0.0 { (1.0 - t / len).max(0.0) } else { 0.0 };
    (one(t, 0.10) + 0.8 * one(t - 0.19, 0.34)).min(1.0)
}

/// Height of the floor at a place measured from [`AT`].
pub fn floor(_l: Vec3) -> f32 {
    0.0
}

/// The air at a place measured from [`AT`].
pub fn env(eye: Vec3, air: &Air) -> Env {
    let e = AT + eye;
    let l = look(air.hour);
    let storm = saturate(air.storm);
    let flash = lightning(air);
    let grey = Vec3::new(0.30, 0.36, 0.42);
    let sun = Vec3::new(-l.sun.0.sin() * l.sun.1.cos(), l.sun.1.sin().max(0.05), l.sun.0.cos() * l.sun.1.cos());
    // After sunset a moon stands over the bay, and draws the windows on the carpet.
    let moon = smoothstep(19.4, 20.6, l.hour) * (1.0 - storm);
    let (key, key_color) = if moon > 0.0 { (Vec3::new(0.42, 0.62, 0.72), Vec3::new(0.30, 0.44, 0.78) * 1.25 * moon) } else { (sun, l.key * (1.0 - storm)) };
    let day = l.room.lerp(grey * l.room.dot(Vec3::splat(0.34)) * 1.35, storm);
    Env {
        indoor: true,
        ambient: day * (1.0 - 0.42 * storm) + Vec3::new(0.55, 0.66, 0.90) * 0.55 * flash,
        fog_density: lerp(0.00055, 0.0021, storm),
        fog_falloff: 0.010,
        fog_base: -UP,
        fog_color: l.haze.lerp(grey * (0.12 + l.haze.dot(Vec3::splat(0.33)) * 0.60), storm) + Vec3::new(0.6, 0.7, 0.95) * flash,
        key: if flash > 0.0 { Vec3::new(-0.25, 0.55, 0.80) } else { key }.normalize(),
        key_color: key_color + Vec3::new(4.2, 5.2, 7.5) * flash,
        window: Vec4::new(e.x, 4000.0, e.z, 1.0e5),
        shafts: 0.35 * (1.0 - storm),
        sun,
        clouds: lerp(0.45, 1.0, storm),
        saturation: 1.04,
        ..Env::default()
    }
}

// ---------------------------------------------------------------- Lamps

/// Opal globes on cables, in the order in which Halvard turns them off: from the far end of the floor
/// towards your desk, a row at a time. Place of the globe, and how strong it is.
pub const ROWS: usize = LAMPS.len();
const LAMPS: [&[(Vec3, f32)]; 9] = [
    &[(c(10.0, 2.45, -6.55), 1.0), (c(10.0, 2.45, -4.75), 1.0)],
    &[(c(4.2, 2.20, -5.75), 0.9), (c(3.3, 2.50, -7.80), 0.6), (c(5.1, 2.50, -7.80), 0.6)],
    &[(c(10.5, 2.40, 5.90), 1.0), (c(9.8, 2.60, 0.30), 0.8)],
    &[(c(-3.0, 2.50, -4.60), 0.8), (c(-0.8, 2.50, -4.60), 0.8)],
    &[(c(-10.5, 2.60, -7.10), 0.8), (c(-10.9, 2.60, -2.25), 0.9), (c(-9.0, 2.40, -3.60), 0.8), (c(-10.5, 2.60, 1.20), 0.8)],
    &[(c(5.3, 2.60, 0.60), 0.8), (c(1.9, 2.60, 0.60), 0.8), (c(-1.5, 2.60, 0.60), 0.8)],
    &[(c(2.55, 2.40, 5.95), 0.9), (c(2.55, 2.40, 4.35), 0.9), (c(1.45, 2.40, 5.95), 0.9), (c(1.45, 2.40, 4.35), 0.9)],
    &[(c(-10.4, 2.60, 5.40), 0.8), (c(-6.4, 2.60, 0.60), 0.7)],
    &[(c(-3.75, 2.40, 4.35), 0.9), (c(-3.75, 2.40, 5.95), 0.9), (c(-4.85, 2.40, 4.35), 0.9)],
];
/// The one that stays on for whoever is last.
const YOURS: Vec3 = c(-4.85, 2.40, 5.95);
const GLOBE: f32 = 0.155;
const LAMPLIGHT: Vec3 = c(1.0, 0.80, 0.55);

/// Everything in the rooms that depends on the hour, the weather or a knob. `eye` is measured from
/// [`AT`].
pub fn draw(w: &World, eye: Vec3, air: &Air, list: &mut DrawList) {
    let l = look(air.hour);
    let id = |name: &str| w.moving[name];
    let night = smoothstep(17.6, 19.6, l.hour) + smoothstep(7.2, 6.0, l.hour);
    let dim = night.max(0.65 * air.storm).min(1.0);

    // ---- The lamps.
    let out = w.knob("rows").unwrap_or(if l.hour > 20.4 || l.hour < 6.0 { ROWS as f32 } else { 0.0 });
    let hero = Vec3::new(list.env.hero.x, 0.0, list.env.hero.z) - AT.with_y(0.0);
    let nervous = w.knob("flicker").unwrap_or(0.0);
    let burn = |p: Vec3, k: f32| {
        let near = smoothstep(4.0, 2.2, xz(p).distance(xz(hero))) * nervous;
        k * air.power * (1.0 - near * step(0.42, hash01((air.time * 17.0) as i32, (p.x * 10.0) as i32, 5)))
    };
    let mut lamp = |p: Vec3, k: f32| {
        if k <= 0.01 {
            return;
        }
        list.props.push((id("globe"), Inst::new(AT + p, 0.0, 1.0).glow(k)));
        let k = k * lerp(2.4, 7.6, dim);
        list.lights.push(Light { size: 0.45, ..Light::new(AT + p - Vec3::Y * 0.22, lerp(5.0, 7.5, dim), LAMPLIGHT * k) });
    };
    for (i, row) in LAMPS.iter().enumerate() {
        for (p, k) in row.iter() {
            // A row goes out within a fifth of a second, and its last lamp takes a little longer.
            lamp(*p, burn(*p, *k * saturate((i as f32 + 1.0 - out) * 5.0)));
        }
    }
    lamp(YOURS, burn(YOURS, w.knob("your lamp").unwrap_or(1.0)));

    // ---- The city.
    let c = AT - Vec3::Y * UP;
    let shine = (dim * 1.15).min(1.0);
    if shine > 0.02 {
        for i in 0..office_city::SLICES {
            list.props.push((id("city lights") + i as u16, Inst::new(c, 0.0, 1.0).glow(shine)));
        }
    }
    let turn = air.time * TAU / 360.0;
    list.props.push((id("wheel"), Inst::posed(c + office_city::WHEEL, Quat::from_rotation_z(turn), 1.0)));
    if shine > 0.02 {
        list.props.push((id("wheel lights"), Inst::posed(c + office_city::WHEEL, Quat::from_rotation_z(turn), 1.0).glow(shine)));
    }
    for i in 0..18 {
        let a = turn + i as f32 / 18.0 * TAU;
        let p = office_city::WHEEL + Vec3::new(a.cos(), a.sin(), 0.0) * 27.0;
        list.props.push((id("cabin") + (i % 3) as u16, Inst::new(c + p, 0.0, 1.0)));
    }
    // Two trams that never meet where one expects it, and the ferry, which leaves on the hour.
    let (z0, z1) = office_city::TRACK_ENDS;
    for (i, x) in office_city::TRACKS.into_iter().enumerate() {
        let t = (air.time * 7.5 + 130.0 * i as f32).rem_euclid(z1 - z0 + 60.0) - 30.0;
        let z = (if i == 0 { z0 + t } else { z1 - t }).clamp(z0, z1);
        let at = Inst::new(c + Vec3::new(x, 0.0, z), 0.0, 1.0);
        list.props.push((id("little tram"), at));
        if shine > 0.02 {
            list.props.push((id("little tram lights"), at.glow(shine)));
        }
    }
    let s = (air.time * 2.6).rem_euclid(660.0);
    let (x, yaw) = if s < 330.0 { (-70.0 + s, 0.0) } else { (260.0 - (s - 330.0), PI) };
    let at = Inst::new(c + Vec3::new(x, -2.0, 590.0 + 0.12 * x), yaw, 1.0);
    list.props.push((id("ferry"), at));
    if shine > 0.02 {
        list.props.push((id("ferry lights"), at.glow(shine)));
    }
    let _ = eye;
}
fn step(a: f32, x: f32) -> f32 {
    (x >= a) as u32 as f32
}

// ---------------------------------------------------------------- Building

const N: f32 = 0.0;
const E: f32 = -PI * 0.5;
const S: f32 = PI;
const W: f32 = PI * 0.5;

/// Everywhere something happens, measured from [`AT`]: where one stands or sits, and which way one
/// looks.
const SPOTS: [(&str, f32, f32, f32); 41] = [
    ("office", -9.4, 0.9, E),
    ("lift", -11.95, LIFTS[1], E),
    ("lift 2", -11.95, LIFTS[0], E),
    ("reception", -10.85, -3.6, E),
    ("reception seat", -8.55, -3.6, W),
    ("badge mark", -11.7, 5.4, E),
    ("badge camera", -8.75, 5.4, W),
    ("stairs", STAIRS.0, STAIRS.1, N),
    ("switch", -8.35, -5.75, E),
    ("desk you", -5.42, 5.95, E),
    ("desk nell", -5.42, 4.35, E),
    ("desk tam", -3.18, 4.35, W),
    ("desk 5", -3.18, 5.95, W),
    ("desk 6", 0.88, 4.35, E),
    ("desk 7", 0.88, 5.95, E),
    ("desk 8", 3.12, 4.35, W),
    ("desk 9", 3.12, 5.95, W),
    ("desk dom", 11.35, 5.9, W),
    ("dom guest", 9.25, 5.9, E),
    ("folder", -5.10, 7.55, N),
    ("ladder", -6.55, 2.75, S),
    ("meeting you", 10.0, -3.78, N),
    ("meeting 1", 9.06, -4.65, E),
    ("meeting 2", 9.06, -5.60, E),
    ("meeting 3", 9.06, -6.55, E),
    ("meeting 4", 10.94, -4.65, W),
    ("meeting 5", 10.94, -5.60, W),
    ("meeting 6", 10.94, -6.55, W),
    ("meeting screen", 11.45, -8.05, S),
    ("kitchen", 2.35, -7.35, S),
    ("kettle", 4.75, -7.85, N),
    ("kitchen 1", 3.55, -5.75, E),
    ("kitchen 2", 4.85, -5.75, W),
    ("sill", SILL.0 - 0.42, SILL.1, N),
    ("sill 2", SILL.0 + 0.42, SILL.1, N),
    ("window", 5.4, 7.75, S),
    ("printer", -1.9, -7.15, N),
    ("cabinet", -3.9, -7.80, N),
    ("calendar", 0.15, -7.80, N),
    ("trolley", 0.85, -1.2, E),
    ("cupboard", -6.03, -7.75, N),
];

/// Keeps people out of a box: from, to along x, from, to along z, how high.
pub(super) fn keep_out(p: &mut Placer, b: [f32; 4], high: f32) {
    let c = Vec2::new(b[0] + b[1], b[2] + b[3]) * 0.5;
    p.wall(xz(AT) + c, Vec2::new(b[1] - b[0], b[3] - b[2]) * 0.5, 0.0, -1.0, high);
}

pub(crate) fn build(p: &mut Placer) {
    for (name, x, z, yaw) in SPOTS {
        p.w.spots.insert(name, Spot { pos: AT + Vec3::new(x, 0.0, z), yaw });
    }
    let put = |p: &mut Placer, name: &'static str, m: Mesh, far: f32| {
        let id = p.model(name, m, far);
        p.lib.place(id, Inst::new(AT, 0.0, 1.0));
    };
    put(p, "office", office_shell::shell(), 420.0);
    put(p, "pigeons", office_shell::guests(), 60.0);
    for (b, high) in office_shell::solid() {
        keep_out(p, b, high);
    }
    lamps(p);
    town(p, AT - Vec3::Y * UP);
}

fn lamps(p: &mut Placer) {
    // The globe without its light, the light without the globe.
    let mut b = Builder::new();
    b.with(gloss(0xf7f1e3));
    let glass = |k: f32| rounded(&[(0.0, -GLOBE * k), (GLOBE * 0.72 * k, -GLOBE * 0.70 * k), (GLOBE * k, 0.0), (GLOBE * 0.74 * k, GLOBE * 0.68 * k), (GLOBE * 0.42, GLOBE * 0.98)], 12);
    b.lathe(&glass(1.0), 20, false);
    b.with(paint(0x5f7f80));
    b.lathe(&[(GLOBE * 0.46, GLOBE * 0.92), (GLOBE * 0.46, GLOBE * 1.12), (GLOBE * 0.16, GLOBE * 1.36), (0.0, GLOBE * 1.36)], 14, true);
    b.cylinder(Vec3::Y * GLOBE * 1.3, Vec3::Y * 0.90, 0.007, 0.007, 5, false);
    let globe = p.model("opal globe", b.finish(), 420.0);
    let mut b = Builder::new();
    b.with(Mat::glow(0xffe2b4, 2.2));
    b.lathe(&glass(1.012), 20, false);
    p.mover("globe", b.finish(), 420.0);
    // Cables, each as long as it takes, and the rose where it meets the ceiling.
    let mut b = Builder::new();
    let all = LAMPS.iter().flat_map(|r| r.iter().map(|l| l.0)).chain([YOURS]);
    for q in all {
        p.lib.place(globe, Inst::new(AT + q, 0.0, 1.0));
        b.with(paint(0x5f7f80));
        b.cylinder(q + Vec3::Y * 0.8, q.with_y(TOP), 0.007, 0.007, 5, false);
        b.cylinder(q.with_y(TOP - 0.035), q.with_y(TOP), 0.055, 0.055, 12, true);
    }
    let id = p.model("lamp cables", b.finish(), 420.0);
    p.lib.place(id, Inst::new(AT, 0.0, 1.0));
}

/// The city, with the pavement under the office at `at`. Light from outside passes through it.
pub(super) fn town(p: &mut Placer, at: Vec3) {
    let c = office_city::city();
    for m in c.day {
        let id = p.shell("city", m, 9000.0);
        p.lib.place(id, Inst::new(at, 0.0, 1.0));
    }
    for (name, m) in [("sea", c.sea), ("hills", c.hills)] {
        let id = p.shell(name, m, 9000.0);
        p.lib.place(id, Inst::new(at, 0.0, 1.0));
    }
    let first = c.night.into_iter().map(|m| p.shell("city lights", m, 9000.0)).min().expect("slices");
    p.w.moving.insert("city lights", first);
    for (name, m) in [
        ("wheel", office_city::wheel(false)),
        ("wheel lights", office_city::wheel(true)),
        ("little tram", office_city::little_tram(false)),
        ("little tram lights", office_city::little_tram(true)),
        ("ferry", office_city::ferry(false)),
        ("ferry lights", office_city::ferry(true)),
    ] {
        let id = p.shell(name, m, 9000.0);
        p.w.moving.insert(name, id);
    }
    let first = office_city::CABINS.map(|c| p.shell("cabin", office_city::cabin(c), 9000.0)).into_iter().min().expect("cabins");
    p.w.moving.insert("cabin", first);
}
