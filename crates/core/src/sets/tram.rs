//! The tram, one car of it, and the city that goes by outside.
//!
//! The car stands still at [`AT`], its nose along -Z, and the city is pulled past it. How far it has
//! come is a [`Ride`]; [`ride`] is a timetable for scenes, but a stretch may make up its own.

use super::Air;
use crate::math::*;
use crate::scene::{part, DrawList, Env, Inst, Light, Particle, Window};
use crate::world::{Placer, Spot, World};
use glam::{Quat, Vec2, Vec3, Vec4};
use inside::{BACKS, DOOR, DOORS, FRONT, HALF, LAMPS, LEFT, NOSE, POSTER, RAIL, RIGHT, TAIL};
use whole::STREET;

mod inside;
pub(super) mod outside;
pub(super) mod whole;

pub const AT: Vec3 = Vec3::new(-8000.0, 0.0, -6000.0);

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Height of the floor at a place measured from [`AT`].
pub fn floor(_l: Vec3) -> f32 {
    0.0
}

// ---------------------------------------------------------------- The timetable

/// Where the tram is on its round and what it is doing there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ride {
    /// Metres since a stop. After [`ROUND`] of them it is at the next one, which looks the same.
    pub gone: f32,
    /// Metres a second.
    pub speed: f32,
    /// How hard it pulls away (+) or brakes (-): what the straps feel, and whoever stands.
    pub push: f32,
    /// The doors: 0 shut, 1 open.
    pub door: f32,
}

/// From stop to stop.
pub const ROUND: f32 = outside::LOOP;
/// Fifty kilometres an hour.
const FULL: f32 = 13.9;
/// How it gets there, and how it stops.
const PULL: f32 = 1.5;
const BRAKE: f32 = 1.35;
/// How long it stands at the stop, and when it is there for the first time.
const STAND: f32 = 12.0;
pub const ARRIVES: f32 = CRUISE + FULL / BRAKE;
const CRUISE: f32 = (ROUND - FULL * FULL * 0.5 * (1.0 / PULL + 1.0 / BRAKE)) / FULL;

/// A round takes about fifty seconds. At 0 the tram is in the middle of the town at full speed; the park
/// begins at 3 seconds, the bridge at 9, and at 28 ([`ARRIVES`]) it stands at the stop with its doors open.
/// Give it 34 for a tram that stands there for good.
pub fn ride(time: f32) -> Ride {
    let (up, down) = (FULL / PULL, FULL / BRAKE);
    let t = time.rem_euclid(CRUISE + down + STAND + up);
    let first = FULL * FULL * 0.5 / PULL;
    if t < CRUISE {
        return Ride { gone: first + FULL * t, speed: FULL, push: 0.0, door: 0.0 };
    }
    let t = t - CRUISE;
    if t < down {
        // The last second is the one that throws people.
        let speed = FULL - BRAKE * t;
        return Ride { gone: ROUND - speed * speed * 0.5 / BRAKE, speed, push: -BRAKE * smoothstep(0.0, 1.2, t), door: 0.0 };
    }
    let t = t - down;
    if t < STAND {
        let door = smoothstep(0.8, 1.9, t) * smoothstep(STAND - 0.6, STAND - 1.7, t);
        return Ride { gone: 0.0, speed: 0.0, push: BRAKE * 0.6 * (t * 5.0).sin() * (-t * 2.6).exp(), door };
    }
    let t = t - STAND;
    Ride { gone: PULL * t * t * 0.5, speed: PULL * t, push: PULL * smoothstep(0.0, 1.0, t) * smoothstep(up, up - 1.0, t), door: 0.0 }
}

// ---------------------------------------------------------------- Light

/// The light of an hour on a clear day.
#[derive(Clone, Copy)]
struct Hour {
    at: f32,
    /// Towards the sun, wherever it is, and what comes from there.
    sun: Vec3,
    key: Vec3,
    /// The sky in the windows, the light from the ceiling and from the floor, the haze over the town.
    glass: Vec3,
    above: Vec3,
    below: Vec3,
    haze: Vec3,
    clouds: f32,
    /// How brightly the lamps of the tram burn.
    lamps: f32,
}

const DAY: [Hour; 8] = [
    // Twenty past five: nobody, and a town made of blue paper.
    Hour { at: 5.33, sun: v3(-0.80, -0.050, -0.52), key: v3(0.0, 0.0, 0.0), glass: v3(0.20, 0.30, 0.52), above: v3(0.115, 0.135, 0.20), below: v3(0.13, 0.12, 0.13), haze: v3(0.22, 0.31, 0.52), clouds: 0.30, lamps: 0.85 },
    // The sun is up and does not know yet what for.
    Hour { at: 6.10, sun: v3(-0.84, 0.115, -0.50), key: v3(4.6, 2.75, 1.65), glass: v3(0.98, 0.80, 0.76), above: v3(0.24, 0.24, 0.31), below: v3(0.31, 0.24, 0.20), haze: v3(1.00, 0.80, 0.72), clouds: 0.35, lamps: 0.10 },
    Hour { at: 8.33, sun: v3(-0.80, 0.43, -0.42), key: v3(6.6, 5.6, 4.1), glass: v3(1.72, 1.86, 1.96), above: v3(0.33, 0.37, 0.42), below: v3(0.44, 0.36, 0.27), haze: v3(0.92, 0.99, 1.04), clouds: 0.45, lamps: 0.0 },
    Hour { at: 13.0, sun: v3(-0.30, 0.90, 0.32), key: v3(6.8, 6.3, 5.5), glass: v3(2.00, 2.20, 2.34), above: v3(0.38, 0.42, 0.47), below: v3(0.46, 0.40, 0.32), haze: v3(0.94, 1.03, 1.10), clouds: 0.45, lamps: 0.0 },
    // Five past six on a Friday.
    Hour { at: 18.08, sun: v3(0.34, 0.215, 0.92), key: v3(6.4, 3.65, 1.55), glass: v3(1.42, 1.02, 0.70), above: v3(0.27, 0.25, 0.32), below: v3(0.42, 0.28, 0.17), haze: v3(1.12, 0.78, 0.50), clouds: 0.45, lamps: 0.30 },
    Hour { at: 19.3, sun: v3(0.38, -0.050, 0.92), key: v3(0.0, 0.0, 0.0), glass: v3(0.30, 0.25, 0.42), above: v3(0.12, 0.115, 0.17), below: v3(0.14, 0.12, 0.12), haze: v3(0.36, 0.27, 0.42), clouds: 0.45, lamps: 0.9 },
    Hour { at: 21.5, sun: v3(0.40, -0.60, 0.60), key: v3(0.0, 0.0, 0.0), glass: v3(0.045, 0.060, 0.12), above: v3(0.085, 0.085, 0.12), below: v3(0.11, 0.095, 0.085), haze: v3(0.035, 0.045, 0.095), clouds: 0.45, lamps: 1.0 },
    Hour { at: 28.6, sun: v3(-0.60, -0.45, -0.60), key: v3(0.0, 0.0, 0.0), glass: v3(0.045, 0.060, 0.12), above: v3(0.085, 0.085, 0.12), below: v3(0.11, 0.095, 0.085), haze: v3(0.035, 0.045, 0.095), clouds: 0.35, lamps: 1.0 },
];

const fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn hour(h: f32) -> Hour {
    let h = if h < DAY[0].at { h + 24.0 } else { h };
    let i = DAY.iter().rposition(|d| d.at <= h).unwrap_or(0);
    let a = DAY[i];
    let b = if i + 1 < DAY.len() { DAY[i + 1] } else { Hour { at: DAY[0].at + 24.0, ..DAY[0] } };
    let t = saturate((h - a.at) / (b.at - a.at));
    let mix = |p: Vec3, q: Vec3| p.lerp(q, t);
    Hour { at: h, sun: mix(a.sun, b.sun).normalize(), key: mix(a.key, b.key), glass: mix(a.glass, b.glass), above: mix(a.above, b.above), below: mix(a.below, b.below), haze: mix(a.haze, b.haze), clouds: lerp(a.clouds, b.clouds, t), lamps: lerp(a.lamps, b.lamps, t) }
}

/// The hour with the weather over it: rain takes the sun and leaves an even grey, lamps go on.
fn sky(air: &Air) -> (Hour, f32) {
    let wet = smoothstep(0.04, 0.22, air.storm);
    let mut h = hour(air.hour);
    let grey = |c: Vec3, k: f32| Vec3::splat(c.dot(v(0.30, 0.55, 0.15))) * v(0.90, 1.00, 1.07) * k;
    let dull = 1.0 - 0.45 * air.storm;
    h.key *= 1.0 - wet;
    h.glass = h.glass.lerp(grey(h.glass, 0.62 * dull), wet);
    h.above = h.above.lerp(grey(h.above, 0.80 * dull), wet);
    h.below = h.below.lerp(grey(h.below, 0.80 * dull), wet);
    h.haze = h.haze.lerp(grey(h.haze, 0.80 * dull), wet);
    h.clouds = lerp(h.clouds, 1.0, wet);
    h.lamps = h.lamps.max(0.55 * wet);
    (h, wet)
}

/// The air at a place measured from [`AT`].
pub fn env(_eye: Vec3, air: &Air) -> Env {
    let (h, wet) = sky(air);
    let mid = (HEAD + SILL) * 0.5;
    let pane = |at: Vec3, into: Vec3, wide: f32, n: usize| Window::new(AT + at, into, wide, HEAD - SILL, h.glass).panes(n);
    let day = h.glass.max_element() > 0.0;
    Env {
        indoor: true,
        windows: if day {
            [
                pane(v(-HALF - 0.09, mid, 0.70), Vec3::X, 12.0, 6),
                pane(v(HALF + 0.09, mid, 1.40), Vec3::NEG_X, 10.4, 4),
                pane(v(0.0, mid, TAIL + 0.07), Vec3::NEG_Z, 1.94, 2),
                pane(v(0.0, mid, NOSE - 0.07), Vec3::Z, 1.20, 2),
            ]
        } else {
            [Window::default(); 4]
        },
        ambient: h.above,
        bounce: h.below,
        sun: h.sun,
        key: if h.sun.y > 0.03 { h.sun } else { h.sun.with_y(0.03).normalize() },
        key_color: h.key,
        window: Vec4::ZERO,
        sky: 1.0,
        outside: 1.0,
        gone: ride(air.time).gone,
        clouds: h.clouds,
        shafts: 0.0,
        dust: 0.0,
        // The street is wet when it rains; the river always is.
        wetness: wet.max(0.02),
        fog_density: lerp(0.0032, 0.0085, wet),
        fog_falloff: 0.0,
        fog_color: h.haze,
        ..Env::default()
    }
}

/// Where the glass begins and ends.
const SILL: f32 = 0.88;
const HEAD: f32 = 1.98;

// ---------------------------------------------------------------- What stands in it

/// Seats for two: the foot of the back, and the way one looks who sits there.
fn seats() -> Vec<(Vec3, f32)> {
    let x = -0.78;
    let mut all = vec![];
    for (i, z) in BACKS.into_iter().enumerate() {
        if i > 0 {
            all.push((v(x, 0.0, z), 0.0));
        }
        if i + 1 < BACKS.len() {
            all.push((v(x, 0.0, z), PI));
        }
    }
    all.extend([(v(x, 0.0, 3.42), PI), (v(x, 0.0, 5.28), 0.0)]);
    all
}

/// Benches along the right wall: the middle of the back, and how long they are.
fn benches() -> [(Vec3, f32); 2] {
    [(v(HALF - 0.02, 0.0, -0.98), 5.80), (v(HALF - 0.02, 0.0, 5.85), 1.62)]
}

/// How far before its back one sits.
const LAP: f32 = 0.29;

pub(crate) fn build(p: &mut Placer) {
    let place = |p: &mut Placer, m: u16, at: Vec3, yaw: f32| p.lib.place(m, Inst::new(AT + at, yaw, 1.0));
    let m = p.model("tram", inside::car(), 420.0);
    place(p, m, Vec3::ZERO, 0.0);
    let m = p.model("tram seat", inside::seat(), 60.0);
    let grip = p.model("tram grip", inside::grip(), 40.0);
    for (at, yaw) in seats() {
        place(p, m, at, yaw);
        let aisle = at + v(0.42, 0.0, if yaw == 0.0 { -0.03 } else { 0.03 });
        place(p, grip, aisle, 0.0);
    }
    for (at, len) in benches() {
        let m = p.model("tram bench", inside::bench(len), 60.0);
        place(p, m, at, PI * 0.5);
    }
    let m = p.model("tram bills", inside::stuck(), 60.0);
    place(p, m, Vec3::ZERO, 0.0);
    let m = p.model("glove", inside::glove(), 30.0);
    place(p, m, v(0.27, 0.018, 0.86), 0.7);
    let m = p.model("newspaper", inside::newspaper(), 30.0);
    place(p, m, v(-0.55, 0.463, BACKS[3] + LAP), 0.35);
    let mut face = crate::mesh::Builder::new();
    super::block::dial(&mut face, 0.092, -1.0, 0xc79a4b, 0.0);
    let m = p.model("tram clock", face.finish(), 40.0);
    place(p, m, CLOCK, 0.0);

    // What moves.
    p.moving("strap", inside::strap(), 40.0);
    p.moving("tram bowl", inside::bowl(), 60.0);
    p.moving("tram leaf", inside::leaf(), 60.0);
    p.moving("tram umbrella", inside::umbrella(), 40.0);
    p.moving("tram outline", inside::outline(), 40.0);
    p.moving("tram", whole::whole(), 260.0);
    p.moving("tram riders", whole::riders(), 160.0);
    for (k, long) in [("tram minutes", 0.066f32), ("tram hours", 0.044)] {
        let mut b = crate::mesh::Builder::new();
        b.with(super::block::paint(0x3a3438));
        super::bills::stroke(&mut b, &[Vec2::new(0.0, -0.010), Vec2::new(0.0, long)], if long > 0.05 { 0.0022 } else { 0.0034 }, 0.0);
        p.moving(k, b.finish(), 30.0);
    }
    for (i, name) in CLIP.into_iter().enumerate() {
        p.moving(name, super::bills::clip(i), 30.0);
    }
    for (name, m) in outside::models() {
        let id = p.lib.add(m);
        p.w.moving.insert(name, id);
    }

    // What one cannot walk through.
    let at = xz(AT);
    let w = |x: f32, z: f32| at + Vec2::new(x, z);
    for s in [-1.0f32, 1.0] {
        p.wall(w(s * (HALF + 0.10), 0.0), Vec2::new(0.10, TAIL), 0.0, -1.0, 3.0);
        for z in [2.20f32, 3.25] {
            p.wall(w(s * 1.02, z), Vec2::new(0.25, 0.07), 0.0, -1.0, 3.0);
        }
    }
    p.wall(w(0.0, FRONT - 0.10), Vec2::new(HALF, 0.10), 0.0, -1.0, 3.0);
    p.wall(w(0.0, TAIL + 0.10), Vec2::new(HALF, 0.10), 0.0, -1.0, 3.0);
    for (at, yaw) in seats() {
        let z = if yaw == 0.0 { -0.25 } else { 0.25 };
        p.wall(w(at.x, at.z + z), Vec2::new(0.43, 0.25), 0.0, -1.0, 0.90);
    }
    for (at, len) in benches() {
        p.wall(w(at.x - 0.23, at.z), Vec2::new(0.23, len * 0.5), 0.0, -1.0, 0.72);
    }
    p.wall(w(-0.86, TAIL - 0.30), Vec2::new(0.16, 0.16), 0.0, -1.0, 1.0);

    let mut spot = |name: &'static str, x: f32, z: f32, yaw: f32| p.w.spots.insert(name, Spot { pos: AT + v(x, 0.0, z), yaw });
    let (left, right) = (PI * 0.5, -PI * 0.5);
    spot("tram", 0.16, 0.0, 0.0);
    spot("tram you", -0.98, BACKS[3] - LAP, 0.0);
    spot("tram seat 1", -0.98, BACKS[2] + LAP, PI);
    spot("tram seat 2", -0.58, BACKS[3] - LAP, 0.0);
    spot("tram seat 3", HALF - 0.29, 0.62, left);
    spot("tram seat 4", HALF - 0.29, -2.45, left);
    // Somebody one row ahead, on the aisle, who holds a phone where we can see it.
    spot("tram stranger", -0.58, BACKS[2] - LAP, 0.0);
    spot("tram stand 1", 0.34, -2.10, left);
    spot("tram stand 2", 0.28, 1.60, PI);
    spot("tram stand 3", 0.30, 5.00, left);
    spot("tram stand 4", 0.40, -3.95, right);
    spot("tram door", 0.70, DOORS[0], right);
    spot("tram back door", 0.70, DOORS[1], right);
    spot("tram poster", 0.02, POSTER, right);
    spot("tram window", -0.50, LEFT[2].0, left);
    spot("tram driver", 0.42, FRONT + 0.55, 0.0);
    spot("tram rear", 0.10, TAIL - 0.75, PI);
    spot("tram glove", 0.27, 0.86, 0.0);
    // Where the phone is, for the card that shows the clip.
    p.w.spots.insert("tram clip", Spot { pos: AT + v(-0.285, 1.055, BACKS[2] - 0.66), yaw: -0.27 });
}

/// The clock over the driver's door.
const CLOCK: Vec3 = Vec3::new(0.86, 2.165, FRONT + 0.012);
/// The drawings of the clip on the stranger's phone, five a second.
pub const CLIP: [&str; 4] = ["clip 0", "clip 1", "clip 2", "clip 3"];

// ---------------------------------------------------------------- What moves

fn push(w: &World, list: &mut DrawList, name: &str, i: Inst) {
    if let Some(m) = w.moving.get(name) {
        list.props.push((*m, i));
    }
}

/// Everything that moves in the tram and outside of it, and its lamps. `ride` says where it is.
pub fn live(w: &World, air: &Air, ride: &Ride, list: &mut DrawList) {
    let (h, wet) = sky(air);
    list.env.gone = ride.gone;
    city(w, air, ride, wet, list);
    let t = air.time;
    // Straps: they lean when the tram pulls or brakes, and none of them quite like its neighbour.
    let lively = saturate(ride.speed / FULL);
    for (k, x) in [-RAIL.0, RAIL.0].into_iter().enumerate() {
        for i in 0..17 {
            let z = FRONT + 0.52 + 0.68 * i as f32;
            if (1.95..3.55).contains(&z) || k == 1 && DOORS.iter().any(|d| (d - z).abs() < 0.35) {
                continue;
            }
            let own = hash01(i, k as i32, 5);
            let along = (ride.push / 9.8).atan() * lerp(0.85, 1.15, own) + lively * 0.045 * (t * lerp(3.1, 3.7, own) + own * 9.0).sin();
            let across = lively * (0.075 * (t * 1.55 + 0.21 * i as f32).sin() + 0.030 * (t * 4.3 + own * 20.0).sin());
            let turn = Quat::from_rotation_x(along) * Quat::from_rotation_z(across) * Quat::from_rotation_y(0.5 * (own - 0.5));
            push(w, list, "strap", Inst::posed(AT + v(x, RAIL.1, z), turn, 1.0));
        }
    }
    // Lamps.
    let flicker = 1.0 - 0.10 * smoothstep(0.93, 1.0, noise2(t * 5.0, 0.3, 3)) * lively;
    for z in LAMPS {
        let k = h.lamps * flicker;
        push(w, list, "tram bowl", Inst::new(AT + v(0.0, 2.485, z), 0.0, 1.0).glow(0.34 + 1.5 * k));
        if k > 0.01 {
            list.lights.push(Light { size: 0.22, ..Light::new(AT + v(0.0, 2.24, z), 4.4, v(1.0, 0.77, 0.47) * 2.3 * k) });
        }
    }
    // The clock goes by the clock.
    for (name, turns, y) in [("tram hours", air.hour / 12.0, 0.0150f32), ("tram minutes", air.hour, 0.0165)] {
        push(w, list, name, Inst::posed(AT + CLOCK + Vec3::Z * y, Quat::from_rotation_z(-turns * TAU), 1.0));
    }
    for i in doors(ride.door) {
        push(w, list, "tram leaf", i);
    }
    if wet > 0.0 {
        push(w, list, "tram umbrella", Inst::new(AT + v(1.10, 0.0, -4.00), 0.35, 1.0));
        rain(air, ride, &h, list);
    }
    gleams(&h, list);
}

/// The street, the roofs and the hills, wherever they are by now.
fn city(w: &World, air: &Air, ride: &Ride, wet: f32, list: &mut DrawList) {
    let base = AT + Vec3::Y * STREET;
    for thing in outside::plan() {
        let Some(z) = thing.at(ride.gone, air.time) else { continue };
        let mut what = thing.what;
        if let (true, Some(k)) = (wet > 0.0, outside::WALKER.iter().position(|n| *n == what)) {
            what = outside::WET[k];
        }
        push(w, list, what, Inst::new(base + v(thing.x, thing.y, z), thing.yaw, 1.0));
        // Lamps on the masts throw their light in as they come by.
        if thing.what == "14 wires" && list.env.sun.y < 0.05 && z.abs() < 48.0 {
            let k = smoothstep(0.05, -0.04, list.env.sun.y);
            list.lights.push(Light::new(base + v(3.57, 4.2, z - 16.0), 11.0, v(1.0, 0.78, 0.48) * 11.0 * k));
        }
    }
    if let Some(z) = other(air.time) {
        for name in ["tram", "tram riders"] {
            push(w, list, name, Inst::new(AT + v(outside::OTHER, 0.0, z), PI, 1.0));
        }
    }
}

/// Where the other tram is: once a round it comes the other way, all lit up, and is gone in a second.
fn other(time: f32) -> Option<f32> {
    let round = CRUISE + FULL / BRAKE + STAND + FULL / PULL;
    let t = (time - 6.4 + round * 0.5).rem_euclid(round) - round * 0.5;
    let z = t * (FULL + 11.0);
    (z.abs() < 130.0).then_some(z)
}

/// The eight leaves of the doors when they are `k` open. They fold in pairs towards the frame.
pub fn doors(k: f32) -> [Inst; 8] {
    let a = k * 1.42;
    let l = DOOR * 0.25;
    std::array::from_fn(|i| {
        let (door, front, outer) = (DOORS[i / 4], i % 4 < 2, i % 2 == 0);
        // Along the wall, from the frame towards the middle.
        let s = if front { 1.0 } else { -1.0 };
        let jamb = v(HALF + 0.045, 0.0, door - s * DOOR * 0.5);
        let way = |a: f32| Quat::from_rotation_y(-s * PI * 0.5) * Quat::from_rotation_y(s * a) * Vec3::X;
        let (at, turn) = if outer { (jamb, a) } else { (jamb + way(a) * l, -a) };
        let d = way(turn);
        Inst::new(AT + at, (-d.z).atan2(d.x), 1.0)
    })
}

/// The dim outline of whoever sits on `tram you`, in the glass beside them. `k` is how clearly one sees
/// it. A stretch draws it when there is somebody to be seen.
pub fn outline(w: &World, k: f32, list: &mut DrawList) {
    let seat = v(-0.98, 0.0, BACKS[3] - LAP);
    let glass = -HALF - 0.05;
    let mut i = Inst::new(AT + v(2.0 * glass - seat.x, 0.0, seat.z), 0.0, 1.0);
    // The renderer thins it out until it is hardly there.
    i.par[1] = 0.55 * saturate(k);
    push(w, list, "tram outline", i);
}

/// What the clip shows right now: the name of a model, a card of 7 by 14 cm that looks along +Z.
pub fn clip(time: f32) -> &'static str {
    CLIP[(time * 5.0).rem_euclid(4.0) as usize % 4]
}

/// All panes: the middle of each, its width, and which side it is on.
fn panes() -> impl Iterator<Item = (Vec3, f32, f32)> {
    let mid = (HEAD + SILL) * 0.5;
    let left = LEFT.into_iter().map(move |(z, w)| (v(-HALF - 0.052, mid, z), w, -1.0f32));
    left.chain(RIGHT.into_iter().map(move |(z, w)| (v(HALF + 0.052, mid, z), w, 1.0)))
}

/// Drops on the glass, and what falls behind it.
fn rain(air: &Air, ride: &Ride, h: &Hour, list: &mut DrawList) {
    let eye = list.view.pos - AT;
    let hard = saturate(air.storm * 1.6);
    let bright = h.glass.max_element();
    let go = ride.speed / FULL;
    let half = (HEAD - SILL) * 0.5 - 0.03;
    for (p, (mid, wide, side)) in panes().enumerate() {
        if mid.distance(eye) > 7.5 {
            continue;
        }
        let rnd = |i: i32, k: u32| hash01(i, p as i32, 100 + k);
        let drop = |list: &mut DrawList, y: f32, z: f32, size: f32, tall: f32| {
            list.particles.push(Particle {
                pos: (AT + mid + v(0.0, y, z)).into(),
                size,
                vel: [0.0, size * tall, 0.0],
                stretch: if tall > 0.0 { 1.0 } else { 0.0 },
                color: (v(0.96, 1.03, 1.06) * 2.6).into(),
                opacity: 1.0,
                kind: part::DROP,
                ..Default::default()
            });
        };
        for i in 0..(46.0 + 60.0 * hard) as i32 {
            let (a, b, c) = (rnd(i, 1), rnd(i, 2), rnd(i, 3));
            drop(list, (a * 2.0 - 1.0) * half, (b - 0.5) * wide * 0.97, 0.0016 + 0.0036 * c * c * c, 0.25);
        }
        // Now and then one has grown heavy and runs: it waits, it slides, and the wind of the ride pulls it back.
        for i in 0..(5.0 + 7.0 * hard) as i32 {
            let c = rnd(i, 4);
            let life = air.time * lerp(0.10, 0.24, c) * (0.6 + 0.8 * hard) + rnd(i, 5) * 9.0;
            let n = life.floor() as i32;
            let q = life.fract();
            let f = (q * 5.0).floor() / 5.0 + smoothstep(0.35, 1.0, (q * 5.0).fract()) / 5.0;
            let z0 = (hash01(i + n * 31, p as i32, 108) - 0.5) * wide * 0.94;
            let (y, z) = (half * (1.0 - 2.0 * f), z0 + go * 0.26 * f + 0.012 * (f * 23.0 + c * 9.0).sin());
            if z.abs() > wide * 0.48 {
                continue;
            }
            drop(list, y, z, 0.0046 + 0.0018 * c, 0.6);
            // What it leaves behind breaks up into beads.
            for k in 1..9 {
                let back = f - 0.022 * k as f32;
                if back > 0.0 {
                    drop(list, half * (1.0 - 2.0 * back), z0 + go * 0.26 * back + 0.012 * (back * 23.0 + c * 9.0).sin(), 0.0024 * (1.0 - 0.085 * k as f32), if k < 4 { 1.6 } else { 0.2 });
                }
            }
        }
        // Behind the glass it comes down in strokes, slanted as fast as we go.
        let fall = v(0.0, -9.5, ride.speed);
        for i in 0..(16.0 + 22.0 * hard) as i32 {
            let deep = lerp(0.35, 5.0, rnd(i, 11));
            let t = (air.time * 1.7 + rnd(i, 12) * 5.0).fract();
            let start = v(side * deep, 2.2 + 0.4 * deep, (rnd(i, 13) - 0.5) * (wide + deep * 1.6) - ride.speed * 0.22);
            let at = mid.with_y(0.0) + start + fall * t * 0.46;
            list.particles.push(Particle {
                pos: (AT + at).into(),
                size: 0.0042 + 0.0016 * deep,
                vel: fall.into(),
                stretch: 0.017,
                color: (v(0.86, 0.96, 1.0) * bright * 0.34).into(),
                opacity: 0.0,
                kind: part::GLOW,
                ..Default::default()
            });
        }
    }
}

/// Two strokes of light on every pane, or nobody would believe that there is glass.
fn gleams(h: &Hour, list: &mut DrawList) {
    let bright = h.glass * 0.035 + v(0.010, 0.008, 0.005) * h.lamps;
    for (mid, wide, side) in panes() {
        for (z, size, k) in [(-0.22f32, 0.055f32, 1.0f32), (-0.06, 0.018, 0.8)] {
            list.particles.push(Particle {
                pos: (AT + mid - v(side * 0.030, 0.0, 0.0) + v(0.0, 0.0, wide * z)).into(),
                size,
                vel: [0.0, 0.40, 0.20],
                stretch: 1.0,
                color: (bright * k).into(),
                opacity: 0.0,
                kind: part::GLOW,
                ..Default::default()
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_timetable_has_no_jumps() {
        let mut last = ride(0.0);
        let dt = 0.02;
        for i in 1..6000 {
            let r = ride(i as f32 * dt);
            let went = (r.gone - last.gone).rem_euclid(ROUND);
            assert!((went - (r.speed + last.speed) * 0.5 * dt).abs() < 0.02, "{} s: {went} m at {} m/s", i as f32 * dt, r.speed);
            assert!((r.speed - last.speed).abs() < 0.08);
            assert!(r.door < 0.01 || r.speed < 0.01, "the doors are open at {} m/s", r.speed);
            last = r;
        }
        assert!(ride(ARRIVES + 4.0).door > 0.99);
        assert!((25.0..32.0).contains(&ARRIVES), "{ARRIVES}");
    }

    #[test]
    fn the_doors_close() {
        // Shut, the leaves fill the opening from edge to edge; open, they leave more than a metre.
        for (k, least, most) in [(0.0f32, 0.0f32, 0.02f32), (1.0, 0.95, 1.30)] {
            let l = doors(k);
            let tip = |i: usize| Vec3::from(l[i].pos) + Quat::from_array(l[i].rot) * Vec3::X * DOOR * 0.25;
            let gap = (tip(1).z - tip(3).z).abs();
            assert!((least..=most).contains(&gap), "{k}: a gap of {gap}");
        }
    }

    #[test]
    fn whoever_sits_has_a_seat() {
        let mut lib = crate::scene::Library::default();
        let w = World::only(super::super::Zone::Tram, &mut lib);
        for (name, yaw) in [("tram you", 0.0), ("tram seat 1", PI), ("tram seat 2", 0.0), ("tram seat 3", PI * 0.5), ("tram seat 4", PI * 0.5), ("tram stranger", 0.0)] {
            let s = w.spot(name);
            let back = s.pos - AT - yaw_dir(s.yaw) * LAP;
            assert_eq!(s.yaw, yaw, "{name}");
            let on_seat = seats().iter().any(|q| q.1 == s.yaw && (q.0.z - back.z).abs() < 0.01 && (q.0.x - back.x).abs() < 0.42);
            let on_bench = benches().iter().any(|q| s.yaw > 1.0 && (q.0.x - back.x).abs() < 0.03 && (q.0.z - back.z).abs() < q.1 * 0.5);
            assert!(on_seat || on_bench, "{name} hangs in the air at {back}");
        }
    }
}
