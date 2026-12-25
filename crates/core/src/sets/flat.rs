//! The flat one comes home to: a room and a half under the roof, five floors up. A small salary and
//! good taste in second-hand things.
//!
//! The plan, 7 x 5 m, north at the top:
//!
//! ```text
//!              ___ window ___
//!   books and |     bed      |  radiator, cat's place | kitchen
//!   a garden  |______________|       skylight         | sink
//!   ---------post----------post----------------------- hob
//!   table,        rug                                 | fridge
//!   wardrobe           parcel                         | coats
//!   dive chair, visor                                 | door
//!   posters   lamp              mirror     shoes
//! ```
//!
//! Walls and ceiling are painted on the inside only, and what blocks the way ends at the hip: a camera
//! may stand outside and look through. [`draw`] puts in whatever can change; [`KNOBS`] says how.

use super::Air;
use crate::cast::Gear;
use crate::math::*;
use crate::mesh::*;
use crate::people::things;
use crate::scene::{DrawList, Env, Inst, Light, Window};
use crate::world::{Placer, Spot, World};
use glam::{Quat, Vec2, Vec3};
use stuff::*;

mod fittings;
mod furniture;
mod roofs;
mod stuff;

pub const AT: Vec3 = Vec3::new(-8000.0, 0.0, 3000.0);

/// Half the width, the south wall, the low wall under the slope, the ceiling.
const W: f32 = 3.5;
const S: f32 = 2.5;
const N: f32 = -2.5;
const TOP: f32 = 2.85;
/// How high the low wall is; from there the roof goes up at half a right angle, to `RIDGE`.
const KNEE: f32 = 1.2;
const RIDGE: f32 = N + TOP - KNEE;
/// The dormer: from, to, its front wall and its ceiling.
const DORMER: [f32; 4] = [-1.75, 1.25, -2.95, 2.50];
/// The window in it: from, to, sill and lintel; and the plane of the glass.
const PANE: [f32; 4] = [-1.55, 1.05, 0.76, 2.28];
const GLASS: f32 = -3.05;
/// The window in the roof: from, to along x and along z.
const HATCH: [f32; 4] = [1.68, 2.44, -2.02, -1.22];

/// What a stretch may turn, by the name in [`World::knobs`]. What nobody touches does what the hour says.
///
/// - `up chair`, `up curtains`, `up kettle`, `up tree`, `up lamp`: 1 once it has been bought. Until then
///   something else does its job: a recliner, a bed sheet, a saucepan, a box, a candle nobody lights.
/// - `parcel`: 1 shut, 2 open. By itself there is none.
/// - `visor`: 0 not on its stand, 1 charging, 2 awake. By itself it charges, and wakes at ten past one.
/// - `lamp`, `lamp 2`: how brightly they burn, 0 to 1. By themselves from dusk to half past eleven.
/// - `curtains`: 1 drawn. Only the bought ones can be.
pub const KNOBS: [&str; 10] = ["up chair", "up curtains", "up kettle", "up tree", "up lamp", "parcel", "visor", "lamp", "lamp 2", "curtains"];

/// Height of the floor at a place measured from [`AT`].
pub fn floor(_l: Vec3) -> f32 {
    0.0
}
fn roof(z: f32) -> f32 {
    KNEE + z - N
}

// ---------------------------------------------------------------- Light

/// One hour of the day: the sun in the sky, the light that comes through the window as a patch, the sky
/// in the glass, what comes down from the ceiling and up from the floor, the haze over the roofs, and how
/// bright the painted town is.
struct Hour {
    at: f32,
    sun: Vec3,
    way: Vec3,
    key: Vec3,
    glass: Vec3,
    above: Vec3,
    below: Vec3,
    haze: Vec3,
    town: f32,
}
const fn c(r: f32, g: f32, b: f32) -> Vec3 {
    Vec3::new(r, g, b)
}
/// After midnight, before work, on a weekday morning, on a morning when nobody has to go, in the
/// afternoon, when the sun is low, at dusk, in the blue hour, at night.
const DAY: [Hour; 10] = [
    Hour { at: 0.0, sun: c(0.40, -0.80, 0.30), way: c(-0.40, 0.62, -0.72), key: c(0.13, 0.20, 0.38), glass: c(0.050, 0.070, 0.135), above: c(0.020, 0.026, 0.050), below: c(0.017, 0.018, 0.030), haze: c(0.036, 0.046, 0.095), town: 0.035 },
    Hour { at: 4.6, sun: c(0.60, -0.45, -0.60), way: c(-0.40, 0.62, -0.72), key: c(0.11, 0.17, 0.32), glass: c(0.050, 0.070, 0.135), above: c(0.020, 0.026, 0.050), below: c(0.017, 0.018, 0.030), haze: c(0.036, 0.046, 0.095), town: 0.035 },
    Hour { at: 5.6, sun: c(0.62, 0.02, -0.78), way: c(0.62, 0.20, -0.78), key: c(0.0, 0.0, 0.0), glass: c(0.34, 0.31, 0.42), above: c(0.062, 0.064, 0.090), below: c(0.056, 0.048, 0.056), haze: c(0.44, 0.33, 0.38), town: 0.24 },
    Hour { at: 7.2, sun: c(0.52, 0.27, -0.81), way: c(0.50, 0.42, -0.76), key: c(5.4, 3.95, 2.55), glass: c(1.75, 1.82, 1.90), above: c(0.190, 0.212, 0.245), below: c(0.225, 0.186, 0.148), haze: c(0.90, 0.84, 0.78), town: 0.74 },
    Hour { at: 9.8, sun: c(0.30, 0.55, -0.78), way: c(0.24, 0.47, -0.85), key: c(8.4, 7.4, 5.7), glass: c(3.10, 3.35, 3.50), above: c(0.300, 0.325, 0.350), below: c(0.420, 0.345, 0.255), haze: c(0.80, 0.93, 1.02), town: 1.0 },
    Hour { at: 14.5, sun: c(-0.34, 0.66, -0.67), way: c(-0.30, 0.60, -0.74), key: c(7.0, 6.2, 4.9), glass: c(2.60, 2.80, 2.95), above: c(0.255, 0.277, 0.300), below: c(0.330, 0.275, 0.210), haze: c(0.82, 0.92, 0.98), town: 0.95 },
    Hour { at: 17.6, sun: c(-0.55, 0.22, -0.80), way: c(-0.52, 0.34, -0.78), key: c(6.4, 3.7, 1.75), glass: c(1.45, 1.12, 0.82), above: c(0.150, 0.130, 0.140), below: c(0.190, 0.130, 0.085), haze: c(1.05, 0.74, 0.50), town: 0.70 },
    Hour { at: 19.0, sun: c(-0.62, 0.045, -0.78), way: c(-0.60, 0.20, -0.78), key: c(2.0, 0.78, 0.40), glass: c(0.62, 0.38, 0.42), above: c(0.062, 0.054, 0.086), below: c(0.060, 0.042, 0.050), haze: c(0.68, 0.34, 0.34), town: 0.30 },
    Hour { at: 20.4, sun: c(-0.62, -0.09, -0.78), way: c(-0.40, 0.62, -0.72), key: c(0.0, 0.0, 0.0), glass: c(0.115, 0.145, 0.285), above: c(0.032, 0.038, 0.072), below: c(0.026, 0.026, 0.042), haze: c(0.100, 0.115, 0.235), town: 0.085 },
    Hour { at: 22.5, sun: c(-0.20, -0.80, 0.30), way: c(-0.40, 0.62, -0.72), key: c(0.13, 0.20, 0.38), glass: c(0.050, 0.070, 0.135), above: c(0.020, 0.026, 0.050), below: c(0.017, 0.018, 0.030), haze: c(0.036, 0.046, 0.095), town: 0.035 },
];

fn hour(h: f32) -> Hour {
    let h = h.rem_euclid(24.0);
    let i = DAY.iter().rposition(|x| x.at <= h).unwrap_or(0);
    let (a, b) = (&DAY[i], &DAY[(i + 1) % DAY.len()]);
    let to = if b.at > a.at { b.at } else { 24.0 };
    let t = smoothstep(0.0, 1.0, (h - a.at) / (to - a.at));
    Hour {
        at: h,
        sun: a.sun.lerp(b.sun, t).normalize(),
        way: a.way.lerp(b.way, t).normalize(),
        key: a.key.lerp(b.key, t),
        glass: a.glass.lerp(b.glass, t),
        above: a.above.lerp(b.above, t),
        below: a.below.lerp(b.below, t),
        haze: a.haze.lerp(b.haze, t),
        town: lerp(a.town, b.town, t),
    }
}

/// How bright the storm flashes, 0 to 1: two strokes, then ten seconds of nothing.
pub fn lightning(air: &Air) -> f32 {
    if air.storm < 0.6 {
        return 0.0;
    }
    let n = (air.time / 10.0).floor();
    let t = air.time - n * 10.0 - 2.0 - 4.0 * hash01(n as i32, 0, 77);
    let one = |t: f32, len: f32| if t > 0.0 { (1.0 - t / len).max(0.0) } else { 0.0 };
    (one(t, 0.09) + 0.75 * one(t - 0.21, 0.32)).min(1.0)
}

/// The air at a place measured from [`AT`].
pub fn env(_eye: Vec3, air: &Air) -> Env {
    let h = hour(air.hour);
    let storm = saturate(air.storm);
    let flash = lightning(air);
    // Under clouds there is no sun, and what is left is grey.
    let lum = |c: Vec3| c.dot(Vec3::new(0.21, 0.72, 0.07));
    let wet = |c: Vec3, k: f32| c.lerp(Vec3::new(0.80, 1.00, 1.14) * lum(c) * k, storm);
    let glass = wet(h.glass, 0.36) + Vec3::new(1.5, 1.8, 2.4) * flash;
    let slant = Vec3::new(0.0, -1.0, 1.0).normalize();
    Env {
        indoor: true,
        windows: [
            Window::new(AT + v((PANE[0] + PANE[1]) * 0.5, (PANE[2] + PANE[3]) * 0.5, GLASS), Vec3::Z, PANE[1] - PANE[0], PANE[3] - PANE[2], glass).panes(3),
            Window::new(AT + v((HATCH[0] + HATCH[1]) * 0.5, roof((HATCH[2] + HATCH[3]) * 0.5), (HATCH[2] + HATCH[3]) * 0.5), slant, HATCH[1] - HATCH[0], (HATCH[3] - HATCH[2]) * 1.414, glass * 1.15),
            Window::default(),
            Window::default(),
        ],
        ambient: wet(h.above, 0.72),
        bounce: wet(h.below, 0.66),
        sun: h.sun,
        moon: Vec3::new(-0.34, 0.34, -0.88).normalize(),
        clouds: lerp(0.42, 1.0, storm),
        key: if flash > 0.0 { Vec3::new(-0.18, 0.55, -0.82).normalize() } else { h.way },
        key_color: h.key * (1.0 - storm) + Vec3::new(3.4, 4.2, 6.0) * flash,
        sky: 1.0,
        shafts: 0.0,
        dust: 0.0,
        fog_density: lerp(0.0042, 0.0105, storm),
        fog_falloff: 0.0,
        fog_color: wet(h.haze, 0.52) + Vec3::new(0.35, 0.42, 0.55) * flash,
        saturation: 1.05,
        ..Env::default()
    }
}

/// How dark it is outside, 0 to 1: lamps are lit by it.
fn dark(h: &Hour, storm: f32) -> f32 {
    smoothstep(0.55, 0.12, h.town).max(0.75 * storm)
}

// ---------------------------------------------------------------- What can change

/// Where things stand: name, place, and which way their front (+Z) looks.
const E: f32 = PI * 0.5;
const DIVE: (Vec3, f32) = (c(-2.42, 0.0, 1.38), 2.47);
const PERCH: (Vec3, f32) = (c(-3.13, 0.0, 0.72), E);
const TREE: (Vec3, f32) = (c(1.74, 0.0, -1.74), 0.35);
const LAMP2: (Vec3, f32) = (c(-1.72, 0.0, 2.10), 0.4);
const TABLE: (Vec3, f32) = (c(-3.13, 0.0, -0.64), E);
const LAMP: (Vec3, f32) = (c(-3.20, 0.755, -1.26), 1.15);
const KITCHEN: (Vec3, f32) = (c(3.20, 0.0, -1.16), -E);
const CLOCK: Vec3 = c(3.49, 2.16, 0.31);
const PARCEL: (Vec3, f32) = (c(0.10, 0.014, 0.42), 0.62);
const RAIL: Vec3 = c(-1.70, 2.40, -2.82);

fn on(at: (Vec3, f32), p: Vec3) -> Vec3 {
    at.0 + yaw(at.1) * p
}
fn inst(at: (Vec3, f32)) -> Inst {
    Inst::new(AT + at.0, at.1, 1.0)
}

const LAMPLIGHT: Vec3 = c(1.0, 0.62, 0.30);
/// The line of light on the visor.
const COLD: Vec3 = c(0.30, 0.78, 1.00);

/// Everything that depends on the hour, the weather or a knob. `eye` is measured from [`AT`].
pub fn draw(w: &World, eye: Vec3, air: &Air, list: &mut DrawList) {
    let h = hour(air.hour);
    let storm = saturate(air.storm);
    let dark = dark(&h, storm);
    let night = smoothstep(0.16, 0.05, h.town);
    let has = |k: &str| w.knob(k).unwrap_or(0.0) > 0.5;
    let mut put = |name: &str, i: Inst| list.props.push((w.moving[name], i));
    let mut lights: Vec<Light> = vec![];

    // ---- The town: painted, with lamps that come out at night. One sign has a loose contact.
    let origin = Inst::new(AT, 0.0, 1.0);
    let grey = lerp(h.town, h.town * 0.42, storm) + 0.5 * lightning(air);
    put("flat town", origin.glow(grey));
    if dark > 0.02 {
        put("flat town lamps", origin.glow(dark));
    }
    if storm > 0.08 {
        put("flat rain", origin.glow(1.0));
        put("flat drops", Inst::new(AT + v((PANE[0] + PANE[1]) * 0.5, (PANE[2] + PANE[3]) * 0.5, GLASS), 0.0, 1.0).glow(lerp(1.0, 0.15, night)));
        let (x, z) = ((HATCH[0] + HATCH[1]) * 0.5, (HATCH[2] + HATCH[3]) * 0.5);
        put("roof drops", Inst::posed(AT + v(x, roof(z) + 0.05, z), Quat::from_rotation_x(PI * 0.25), 1.0).glow(lerp(1.0, 0.15, night)));
    }
    let neon = 0.86 + 0.14 * (air.time * 1.9).sin() * step(0.93, hash01((air.time * 11.0) as i32, 4, 3)) - 0.5 * step(0.965, hash01((air.time * 9.0) as i32, 1, 3));
    if dark > 0.2 {
        // What the sign across the street leaves on the sill and the ceiling of the dormer.
        lights.push(Light { size: 1.1, ..Light::new(AT + v(-1.05, 1.95, -3.7), 4.6, Vec3::new(1.0, 0.24, 0.18) * 1.15 * neon * dark) });
        lights.push(Light { size: 1.1, ..Light::new(AT + v(0.75, 1.25, -3.6), 3.4, Vec3::new(0.16, 0.72, 0.70) * 0.42 * dark) });
    }

    // ---- What has been bought, and what stands there until then.
    put(if has("up chair") { "up chair" } else { "old chair" }, inst(DIVE));
    if has("up curtains") {
        let shut = has("curtains");
        for (k, x) in [("up curtains", 0.0f32), ("up curtains", DORMER[1] - DORMER[0] - 0.10)] {
            // Both hang from the outside in; the right one is turned about.
            let q = if x > 0.0 { PI } else { 0.0 };
            put(if shut { "curtains drawn" } else { k }, Inst::new(AT + RAIL + v(x, 0.0, 0.0), q, 1.0));
        }
        put("curtain rail", Inst::new(AT + RAIL, 0.0, 1.0));
    } else {
        put("old curtains", Inst::new(AT + RAIL, 0.0, 1.0));
    }
    let hob = (on(KITCHEN, fittings::HOB), KITCHEN.1 + 0.9);
    put(if has("up kettle") { "up kettle" } else { "old kettle" }, inst(hob));
    put(if has("up tree") { "up tree" } else { "old tree" }, inst(TREE));
    match w.knob("parcel").unwrap_or(0.0).round() as i32 {
        1 => put("parcel", inst(PARCEL)),
        2 => put("open parcel", inst(PARCEL)),
        _ => {}
    }

    // ---- Lamps.
    let evening = if (4.8..23.5).contains(&h.at) { smoothstep(0.10, 0.45, dark) } else { 0.0 };
    let k = w.knob("lamp").unwrap_or(evening) * air.power;
    put("flat lamp", inst(LAMP).glow(k));
    if k > 0.01 {
        let bulb = AT + on(LAMP, furniture::BULB);
        lights.push(Light { size: 0.10, ..Light::new(bulb, 5.2, LAMPLIGHT * 2.3 * k) });
        // What the table and the wall give back.
        lights.push(Light { size: 0.9, ..Light::new(AT + v(-2.35, 1.35, -1.15), 5.6, Vec3::new(1.0, 0.56, 0.30) * 1.55 * k) });
    }
    let k = w.knob("lamp 2").unwrap_or(evening) * air.power;
    if has("up lamp") {
        put("up lamp", inst(LAMP2).glow(k));
        if k > 0.01 {
            lights.push(Light { size: 0.24, ..Light::new(AT + on(LAMP2, furniture::DRUM), 5.4, Vec3::new(1.0, 0.68, 0.38) * 3.3 * k) });
        }
    } else {
        put("old lamp", inst(LAMP2));
    }

    // ---- The visor. It charges, breathing; at ten past one it is awake, whoever else is.
    let woken = if (1.16..1.75).contains(&h.at) { 2.0 } else { 1.0 };
    let awake = w.knob("visor").unwrap_or(woken);
    if awake > 0.01 {
        let at = Inst::new(AT + on(PERCH, furniture::PERCH), PERCH.1 + PI, 1.0);
        put("visor", at);
        let burn = if awake > 1.5 { 1.0 } else { lerp(0.05, 0.15, 0.5 + 0.5 * (air.time * 1.4).sin()) };
        put("visor line", at.glow(burn));
        let p = AT + on(PERCH, furniture::PERCH + v(0.0, 0.05, 0.22));
        lights.push(Light { size: 0.12, ..Light::new(p, lerp(1.4, 3.6, burn), COLD * 0.80 * burn) });
        if burn > 0.5 {
            // Enough to find one's way to it across the room.
            lights.push(Light { size: 0.9, ..Light::new(AT + v(-2.3, 0.9, 0.55), 4.2, COLD * 0.16 * burn) });
        }
    }

    // ---- The clock. It is right, unlike the one on the tower.
    let hand = |turns: f32, z: f32| Inst::posed(AT + CLOCK - v(0.022 + z, 0.0, 0.0), yaw(-E) * Quat::from_rotation_z(-turns * TAU), 1.0);
    put("short hand", hand(h.at / 12.0, 0.002));
    put("long hand", hand(h.at.fract(), 0.005));

    // ---- Whoever looks in from outside sees the room through the wall, and round it nothing.
    let out = [eye.x > W, eye.x < -W, eye.z > S, eye.z < DORMER[2] - 0.15, eye.y > TOP];
    let far = 20.0;
    let (mid, half) = (v(0.0, TOP * 0.5, (S + DORMER[2]) * 0.5), v(W, TOP * 0.5, (S - DORMER[2]) * 0.5));
    let ways = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z, Vec3::Y];
    for i in (0..5).filter(|i| out[*i]) {
        let n = ways[i];
        let face = mid + n * n.abs().dot(half);
        for d in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z, Vec3::Y, Vec3::NEG_Y] {
            // At a corner that one looks past from outside the frame would be in the way.
            let past = ways.iter().zip(&out).any(|(w, o)| *o && *w == d);
            if d.dot(n).abs() < 0.5 && !past {
                put("flat frame", Inst::posed(AT + face + d * (d.abs().dot(half) + far), rot_between(Vec3::Z, n), 1.0));
            }
        }
    }
    list.lights.extend(lights);
}
fn step(a: f32, x: f32) -> f32 {
    (x >= a) as u32 as f32
}

// ---------------------------------------------------------------- Building

/// Everywhere something happens, measured from [`AT`], and a place towards which one looks there.
const SPOTS: [(&str, Vec3, Vec3); 19] = [
    ("flat door", c(2.72, 0.0, 1.72), c(3.5, 0.0, 1.72)),
    ("flat you", c(2.55, 0.0, 1.50), c(0.10, 0.0, 0.10)),
    // The edge of the bed, feet on the floor: one sits 0.48 high.
    ("flat bed", c(-0.45, 0.0, -2.02), c(-0.45, 0.0, 0.0)),
    ("flat kitchen", c(2.52, 0.0, -0.75), c(3.5, 0.0, -0.75)),
    ("flat window", c(0.92, 0.0, -2.40), c(0.92, 0.0, -9.0)),
    ("flat mirror", c(1.95, 0.0, 1.55), c(1.95, 0.0, 9.0)),
    ("flat table", c(-2.35, 0.0, -0.72), c(-3.5, 0.0, -0.72)),
    ("flat fridge", c(2.55, 0.0, 0.31), c(3.5, 0.0, 0.31)),
    // Before the drum with the visor on it.
    ("flat visor", c(-2.42, 0.0, 0.52), c(-3.5, 0.0, 0.62)),
    // Where he is to be found, first of all on the quilt.
    ("flat cat", c(0.20, 0.515, -2.36), c(1.5, 0.515, 0.6)),
    ("cat sill", c(-0.10, 0.775, -2.93), c(-0.10, 0.775, -9.0)),
    ("cat rug", c(0.72, 0.014, 0.30), c(2.6, 0.014, 1.5)),
    ("cat door", c(1.95, 0.0, 1.62), c(3.5, 0.0, 1.70)),
    ("cat visor", c(-2.62, 0.0, 0.30), c(-3.13, 0.0, 0.62)),
    ("cat bowl", c(2.56, 0.0, 0.78), c(3.4, 0.0, 0.78)),
    ("cat bed", c(-0.05, 0.515, -2.42), c(-3.13, 0.6, 0.62)),
    // Cameras that show the place well, and what they look at.
    ("flat eye", c(2.84, 1.72, 2.40), c(-1.36, 0.85, -1.60)),
    ("flat eye dive", c(0.35, 1.25, -0.45), c(-2.75, 0.75, 1.15)),
    ("flat eye bed", c(-0.40, 1.12, -1.95), c(-3.00, 0.66, 0.70)),
];

/// A flat piece of wall, seen from the side `n` points to, whichever way round its corners come.
fn face(b: &mut Builder, n: Vec3, pts: &[Vec3]) {
    let mut p = pts.to_vec();
    if (p[1] - p[0]).cross(p[2] - p[0]).dot(n) < 0.0 {
        p.reverse();
    }
    b.facet(&p, n);
}

/// Takes away what looks out through the wall, so that a camera out there sees into the room.
fn open_to(mut m: Mesh, out: Vec3) -> Mesh {
    let p = |i: u32| Vec3::from(m.verts[i as usize].pos);
    let keep: Vec<u32> = m
        .idx
        .chunks_exact(3)
        .filter(|t| (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).normalize_or_zero().dot(out) < 0.35)
        .flatten()
        .copied()
        .collect();
    m.idx = keep;
    m
}

/// Distemper.
fn limewash(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.95)
}
/// A wall as somebody paints it who paints backgrounds: one colour, put on with a wide brush that is never
/// quite full, and a little darker where two walls meet. Four corners, or it is only a face.
fn coat(b: &mut Builder, n: Vec3, pts: &[Vec3]) {
    let &[p0, p1, p2, p3] = pts else { return face(b, n, pts) };
    let m = b.mat;
    let (nu, nv) = ((p0.distance(p1).max(p3.distance(p2)) / 0.22).ceil() as u32, (p0.distance(p3).max(p1.distance(p2)) / 0.16).ceil() as u32);
    let turned = (p1 - p0).cross(p3 - p0).dot(n) < 0.0;
    let first = b.mesh.verts.len() as u32;
    for j in 0..=nv {
        for i in 0..=nu {
            let (u, t) = (i as f32 / nu as f32, j as f32 / nv as f32);
            let p = p0.lerp(p1, u).lerp(p3.lerp(p2, u), t);
            // The brush goes from side to side.
            let q = p.x + p.z * 1.3;
            let brush = 0.045 * (fbm2(q * 0.55, p.y * 1.9 + q * 0.12, 3, 0.55, 21) - 0.5) + 0.030 * (noise2(q * 3.4, p.y * 9.0, 22) - 0.5);
            let corner = |x: f32| 0.045 * smoothstep(0.35, 0.0, x);
            let edge = corner((W - p.x.abs()).max((S - p.z).min(p.z - N).abs())) + corner(p.y);
            b.with(m.tint(1.0 + brush - edge));
            b.vert(p, n, Vec2::ZERO);
        }
    }
    for j in 0..nv {
        for i in 0..nu {
            let a = first + j * (nu + 1) + i;
            if turned { b.quad_idx(a, a + nu + 1, a + nu + 2, a + 1) } else { b.quad_idx(a, a + 1, a + nu + 2, a + nu + 1) }
        }
    }
    b.with(m);
}
const LOW: u32 = 0x82a69c;
const HIGH: u32 = 0xf4ebd6;

/// Walls, slopes, ceiling: cream above, and up to the hip the green somebody chose in another century.
fn walls() -> Mesh {
    let mut b = Builder::new();
    let [d0, d1, dz, dt] = DORMER;
    let (low, high) = (limewash(LOW), limewash(HIGH));
    for s in [-1.0f32, 1.0] {
        let n = Vec3::X * -s;
        b.with(low);
        coat(&mut b, n, &[v(s * W, 0.0, S), v(s * W, 0.0, N), v(s * W, KNEE, N), v(s * W, KNEE, S)]);
        b.with(high);
        coat(&mut b, n, &[v(s * W, KNEE, S), v(s * W, KNEE, N), v(s * W, TOP, RIDGE), v(s * W, TOP, S)]);
    }
    b.with(low);
    coat(&mut b, Vec3::NEG_Z, &[v(-W, 0.0, S), v(W, 0.0, S), v(W, KNEE, S), v(-W, KNEE, S)]);
    coat(&mut b, Vec3::Z, &[v(-W, 0.0, N), v(d0, 0.0, N), v(d0, KNEE, N), v(-W, KNEE, N)]);
    coat(&mut b, Vec3::Z, &[v(d1, 0.0, N), v(W, 0.0, N), v(W, KNEE, N), v(d1, KNEE, N)]);
    b.with(high);
    coat(&mut b, Vec3::NEG_Z, &[v(-W, KNEE, S), v(W, KNEE, S), v(W, TOP, S), v(-W, TOP, S)]);
    // The slopes, one of them with a hatch in it.
    let down = Vec3::new(0.0, -1.0, 1.0).normalize();
    let on = |x: f32, z: f32| v(x, roof(z), z);
    let slope = |b: &mut Builder, x0: f32, x1: f32, z0: f32, z1: f32| coat(b, down, &[on(x0, z0), on(x1, z0), on(x1, z1), on(x0, z1)]);
    slope(&mut b, -W, d0, N, RIDGE);
    slope(&mut b, d0, d1, N + dt - KNEE, RIDGE);
    let [h0, h1, k0, k1] = HATCH;
    slope(&mut b, d1, h0, N, RIDGE);
    slope(&mut b, h1, W, N, RIDGE);
    slope(&mut b, h0, h1, N, k0);
    slope(&mut b, h0, h1, k1, RIDGE);
    // How thick the roof is, seen in the hatch.
    let up = Vec3::new(0.0, 1.0, -1.0).normalize() * 0.16;
    for (x, n) in [(h0, Vec3::X), (h1, Vec3::NEG_X)] {
        coat(&mut b, n, &[on(x, k0), on(x, k1), on(x, k1) + up, on(x, k0) + up]);
    }
    for (z, n) in [(k0, Vec3::new(0.0, 1.0, 1.0)), (k1, Vec3::new(0.0, -1.0, -1.0))] {
        coat(&mut b, n.normalize(), &[on(h0, z), on(h1, z), on(h1, z) + up, on(h0, z) + up]);
    }
    // The ceiling.
    b.with(limewash(0xf4eddd));
    coat(&mut b, Vec3::NEG_Y, &[v(-W, TOP, RIDGE), v(W, TOP, RIDGE), v(W, TOP, S), v(-W, TOP, S)]);
    // The dormer: ceiling, cheeks, and the wall round the window.
    let z1 = N + dt - KNEE;
    coat(&mut b, Vec3::NEG_Y, &[v(d0, dt, dz), v(d1, dt, dz), v(d1, dt, z1), v(d0, dt, z1)]);
    for (x, n) in [(d0, Vec3::X), (d1, Vec3::NEG_X)] {
        b.with(high);
        coat(&mut b, n, &[v(x, KNEE, dz), v(x, KNEE, N), v(x, dt, N), v(x, dt, dz)]);
        coat(&mut b, n, &[v(x, KNEE, N), v(x, dt, z1), v(x, dt, N)]);
        b.with(low);
        coat(&mut b, n, &[v(x, 0.0, dz), v(x, 0.0, N), v(x, KNEE, N), v(x, KNEE, dz)]);
    }
    let [p0, p1, y0, y1] = PANE;
    b.with(low);
    coat(&mut b, Vec3::Z, &[v(d0, 0.0, dz), v(d1, 0.0, dz), v(d1, y0, dz), v(d0, y0, dz)]);
    for (x0, x1) in [(d0, p0), (p1, d1)] {
        b.with(low);
        coat(&mut b, Vec3::Z, &[v(x0, y0, dz), v(x1, y0, dz), v(x1, KNEE, dz), v(x0, KNEE, dz)]);
        b.with(high);
        coat(&mut b, Vec3::Z, &[v(x0, KNEE, dz), v(x1, KNEE, dz), v(x1, dt, dz), v(x0, dt, dz)]);
    }
    coat(&mut b, Vec3::Z, &[v(p0, y1, dz), v(p1, y1, dz), v(p1, dt, dz), v(p0, dt, dz)]);
    let deep = GLASS - 0.05;
    for (x, n) in [(p0, Vec3::X), (p1, Vec3::NEG_X)] {
        coat(&mut b, n, &[v(x, y0, dz), v(x, y1, dz), v(x, y1, deep), v(x, y0, deep)]);
    }
    coat(&mut b, Vec3::NEG_Y, &[v(p0, y1, dz), v(p1, y1, dz), v(p1, y1, deep), v(p0, y1, deep)]);
    // A painted line where the two colours meet, and boards along the floor.
    let mut line = |a: Vec2, c: Vec2, n: Vec3, boards: bool| {
        let (a, c) = (v(a.x, 0.0, a.y), v(c.x, 0.0, c.y));
        b.with(paint(0x5f8b86));
        face(&mut b, n, &[a + v(0.0, KNEE - 0.030, 0.0) + n * 0.002, c + v(0.0, KNEE - 0.030, 0.0) + n * 0.002, c + v(0.0, KNEE, 0.0) + n * 0.002, a + v(0.0, KNEE, 0.0) + n * 0.002]);
        if boards {
            let (h, o) = (Vec3::Y * 0.085, n * 0.016);
            b.with(paint(0xe6dcc6));
            face(&mut b, n, &[a + o, c + o, c + o + h, a + o + h]);
            face(&mut b, Vec3::Y, &[a + h, c + h, c + o + h, a + o + h]);
        }
    };
    line(w(-W, S), w(-W, N), Vec3::X, true);
    line(w(W, N), w(W, 1.16), Vec3::NEG_X, true);
    line(w(W, 2.28), w(W, S), Vec3::NEG_X, true);
    line(w(-W, S), w(W, S), Vec3::NEG_Z, true);
    line(w(-W, N), w(d0, N), Vec3::Z, true);
    line(w(d1, N), w(W, N), Vec3::Z, true);
    b.finish()
}

/// A second skin a hand's breadth outside the first, so that no sun gets in at the corners.
fn skin() -> Mesh {
    let mut b = Builder::new();
    b.with(paint(0x8a8578));
    let [d0, d1, _, dt] = DORMER;
    let [p0, p1, y0, y1] = PANE;
    let [h0, h1, k0, k1] = HATCH;
    let (o, e) = (0.07, 0.35);
    // On the roof everything is moved out along its slope.
    let on = |x: f32, z: f32| v(x, roof(z) + o * 0.707, z - o * 0.707);
    let down = Vec3::new(0.0, -1.0, 1.0).normalize();
    for (x0, x1, z0, z1) in [(-W - e, d0, N - e, RIDGE + e), (d0 - e, d1 + e, N + dt - KNEE + 0.02, RIDGE + e), (d1, h0, N - e, RIDGE + e), (h1, W + e, N - e, RIDGE + e), (h0 - e, h1 + e, N - e, k0), (h0 - e, h1 + e, k1, RIDGE + e)] {
        face(&mut b, down, &[on(x0, z0), on(x1, z0), on(x1, z1), on(x0, z1)]);
    }
    face(&mut b, Vec3::NEG_Y, &[v(-W - e, TOP + o, RIDGE - 0.05), v(W + e, TOP + o, RIDGE - 0.05), v(W + e, TOP + o, S + e), v(-W - e, TOP + o, S + e)]);
    for s in [-1.0f32, 1.0] {
        let x = s * (W + o);
        face(&mut b, Vec3::X * -s, &[v(x, -e, S + e), v(x, -e, N - o), v(x, KNEE + 0.03, N - o), v(x, TOP + 0.12, RIDGE), v(x, TOP + 0.12, S + e)]);
    }
    for (x0, x1) in [(-W - e, d0), (d1, W + e)] {
        face(&mut b, Vec3::Z, &[v(x0, -e, N - o), v(x1, -e, N - o), v(x1, KNEE + 0.06, N - o), v(x0, KNEE + 0.06, N - o)]);
    }
    // The dormer: lid, cheeks, front.
    let (back, front) = (N + dt - KNEE + 0.30, GLASS - 0.06);
    face(&mut b, Vec3::NEG_Y, &[v(d0 - o, dt + o, front), v(d1 + o, dt + o, front), v(d1 + o, dt + o, back), v(d0 - o, dt + o, back)]);
    for (x, n) in [(d0 - o, Vec3::X), (d1 + o, Vec3::NEG_X)] {
        face(&mut b, n, &[v(x, -e, front), v(x, -e, back), v(x, dt + o, back), v(x, dt + o, front)]);
    }
    for (x0, x1, a, c) in [(d0 - o, p0, -e, dt + o), (p1, d1 + o, -e, dt + o), (d0, d1, -e, y0), (d0, d1, y1, dt + o)] {
        face(&mut b, Vec3::Z, &[v(x0, a, front), v(x1, a, front), v(x1, c, front), v(x0, c, front)]);
    }
    b.finish()
}

/// Old boards, waxed, every one of them a little different. They run towards the window.
fn boards() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(9);
    b.with(paint(0x6a4a34));
    face(&mut b, Vec3::Y, &[v(-W, -0.004, S), v(W, -0.004, S), v(W, -0.004, DORMER[2]), v(-W, -0.004, DORMER[2])]);
    let n = 50;
    for i in 0..n {
        let (x0, x1) = (lerp(-W, W, i as f32 / n as f32) + 0.0012, lerp(-W, W, (i + 1) as f32 / n as f32) - 0.0012);
        let mut z = S;
        while z > DORMER[2] {
            let long = r.range(1.1, 2.6) * if z == S { r.range(0.3, 1.0) } else { 1.0 };
            let end = (z - long).max(DORMER[2]);
            let c = [0xc1925f, 0xb88955, 0xc99c6b, 0xb07f4e][r.below(4)];
            // Most are plain; on one in five the grain shows.
            let grain = r.chance(0.20);
            let m = if grain { wood(c).tint(0.92) } else { paint(c) };
            b.with(Mat { rough: 0.33, ..m }.tint(r.range(0.94, 1.05)));
            let (u, w0) = (r.f() * 7.0, r.f() * 5.0);
            let q = [(x0, z), (x1, z), (x1, end + 0.0015), (x0, end + 0.0015)].map(|(x, z)| b.vert(v(x, 0.0, z), Vec3::Y, w(u + (x - x0), w0 - z)));
            b.quad_idx(q[0], q[1], q[2], q[3]);
            z = end;
        }
    }
    b.finish()
}

/// Timber, window frames, the sill, and what hangs from the ceiling.
fn joinery() -> Mesh {
    let mut b = Builder::new();
    let [d0, d1, dz, _] = DORMER;
    let oak = wood(0x8f6342);
    // Two posts and a beam: behind them it is another room, if one wants it to be.
    b.with(oak);
    b.cube(v(0.0, TOP - 0.085, RIDGE - 0.07), v(W, 0.085, 0.070), 0.010);
    for x in [d0 - 0.065, d1 + 0.065] {
        b.cube(v(x, (TOP - 0.17) * 0.5, RIDGE - 0.07), v(0.060, (TOP - 0.17) * 0.5, 0.060), 0.010);
        b.beam(v(x, KNEE - 0.02, N + 0.02), v(x, TOP - 0.13, RIDGE - 0.09), 0.10, 0.055, Vec3::Y, 0.008);
        // A brace on each side of the opening.
        let to = if x < 0.0 { 1.0 } else { -1.0 };
        b.beam(v(x + to * 0.02, 2.22, RIDGE - 0.07), v(x + to * 0.44, TOP - 0.15, RIDGE - 0.07), 0.055, 0.070, Vec3::Z, 0.006);
    }
    // The window: a frame, three wings, a bar across each.
    let [x0, x1, y0, y1] = PANE;
    let white = paint(0xf3ecdc);
    b.with(white);
    let bar = |b: &mut Builder, a: Vec2, c: Vec2, half: f32, deep: f32| {
        let (m, s) = ((a + c) * 0.5, (c - a).abs() * 0.5);
        b.cube(v(m.x, m.y, GLASS), v(s.x.max(half), s.y.max(half), deep), 0.006);
    };
    for y in [y0 + 0.025, y1 - 0.025] {
        bar(&mut b, w(x0, y), w(x1, y), 0.025, 0.045);
    }
    for i in 0..=3 {
        let x = lerp(x0 + 0.025, x1 - 0.025, i as f32 / 3.0);
        bar(&mut b, w(x, y0), w(x, y1), if i == 0 || i == 3 { 0.025 } else { 0.042 }, 0.045);
    }
    for i in 0..3 {
        let (a, c) = (lerp(x0, x1, i as f32 / 3.0) + 0.06, lerp(x0, x1, (i + 1) as f32 / 3.0) - 0.06);
        bar(&mut b, w(a, y1 - 0.47), w(c, y1 - 0.47), 0.021, 0.022);
    }
    b.with(steel(0xb9a06a));
    for i in 1..3 {
        let x = lerp(x0, x1, i as f32 / 3.0) + 0.012;
        b.cube(v(x, y0 + 0.56, GLASS + 0.052), v(0.010, 0.055, 0.008), 0.004);
        rod(&mut b, &[v(x, y0 + 0.58, GLASS + 0.055), v(x, y0 + 0.58, GLASS + 0.085), v(x, y0 + 0.47, GLASS + 0.088)], 0.0072);
    }
    // The sill, deep enough for a cat.
    b.with(wood(0xc99f6c)).cube(v((x0 + x1) * 0.5, y0 - 0.002, (GLASS + dz) * 0.5 + 0.075), v((x1 - x0) * 0.5 + 0.10, 0.018, (dz - GLASS) * 0.5 + 0.085), 0.008);
    // The hatch in the roof.
    let [h0, h1, k0, k1] = HATCH;
    b.at(v((h0 + h1) * 0.5, roof((k0 + k1) * 0.5), (k0 + k1) * 0.5), Quat::from_rotation_x(PI * 0.25));
    let (hx, hy) = ((h1 - h0) * 0.5, (k1 - k0) * 0.5 * 1.414);
    b.with(white);
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * (hx - 0.022), 0.0, -0.10), v(0.024, hy, 0.030), 0.005);
        b.cube(v(0.0, s * (hy - 0.022), -0.10), v(hx, 0.024, 0.030), 0.005);
    }
    b.with(steel(0xb9a06a)).cube(v(0.0, -hy + 0.06, -0.055), v(0.075, 0.010, 0.010), 0.004);
    b.pop();
    // One has been meaning to put a shade on it.
    b.with(paint(0xe6dcc6));
    let at = v(0.25, TOP, 0.75);
    b.cylinder(at - Vec3::Y * 0.03, at, 0.050, 0.050, 16, true);
    rod(&mut b, &[at, at - Vec3::Y * 0.42], 0.0036);
    b.cylinder(at - Vec3::Y * 0.50, at - Vec3::Y * 0.41, 0.019, 0.017, 12, true);
    b.with(enamel(0xf2ecd8));
    b.blob(2, |d| at - Vec3::Y * 0.545 + d * v(0.031, 0.040, 0.031));
    b.finish()
}

/// Keeps people out of a box: from, to along x, from, to along z, how high.
fn keep_out(p: &mut Placer, b: [f32; 4], high: f32) {
    let c = Vec2::new(b[0] + b[1], b[2] + b[3]) * 0.5;
    p.wall(xz(AT) + c, Vec2::new(b[1] - b[0], b[3] - b[2]) * 0.5, 0.0, -1.0, high);
}

pub(crate) fn build(p: &mut Placer) {
    let fixed = |p: &mut Placer, name: &'static str, m: Mesh, at: (Vec3, f32)| {
        let id = p.model(name, m, 420.0);
        p.lib.place(id, inst(at));
    };
    // What stands at a wall is open towards it.
    let back = Vec3::NEG_Z;
    let zero = (Vec3::ZERO, 0.0);
    fixed(p, "flat walls", walls(), zero);
    fixed(p, "flat skin", skin(), zero);
    fixed(p, "flat floor", boards(), zero);
    fixed(p, "flat joinery", joinery(), zero);
    fixed(p, "flat bed", furniture::bed(), (c(-0.58, 0.0, -2.40), 0.0));
    fixed(p, "flat sill", fittings::sill(), (c(-0.25, PANE[2] + 0.016, -2.925), 0.0));
    fixed(p, "flat shelf", furniture::shelf(), (c(-2.63, 0.0, -2.33), 0.0));
    fixed(p, "flat table", open_to(furniture::table(), back), TABLE);
    fixed(p, "flat chair", furniture::chair(), (c(-2.38, 0.0, -0.98), -E + 0.30));
    fixed(p, "flat perch", furniture::perch(), PERCH);
    fixed(p, "flat rug", fittings::rug(), (c(-0.30, 0.0, 0.50), 0.0));
    fixed(p, "flat kitchen", open_to(fittings::kitchen(), back), KITCHEN);
    fixed(p, "flat fridge", open_to(fittings::fridge(), back), (c(3.19, 0.0, 0.31), -E));
    fixed(p, "flat boiler", open_to(fittings::boiler(), back), (c(3.495, 1.74, -1.86), -E));
    fixed(p, "flat radiator", fittings::radiator(12), (c(2.12, 0.0, -2.38), 0.0));
    fixed(p, "flat door", open_to(fittings::door(), back), (c(W, 0.0, 1.72), -E));
    fixed(p, "flat mat", fittings::mat(), (c(2.98, 0.0, 1.72), -E));
    fixed(p, "flat hooks", open_to(fittings::hooks(), back), (c(3.497, 1.74, 0.88), -E));
    fixed(p, "flat clock", open_to(fittings::clock(), back), (CLOCK, -E));
    fixed(p, "flat mirror", open_to(fittings::mirror(), back), (c(1.95, 0.0, S), PI));
    let from = c(3.46, 2.34, 1.02);
    fixed(p, "flat washing", fittings::washing(c(1.33, 2.36, -0.86) - from), (from, 0.0));

    // The corner with the pictures.
    let mut b = Builder::new();
    for (i, at, a) in [
        (0usize, c(-W + 0.004, 1.76, 1.86), E),
        (3, c(-W + 0.004, 1.62, 1.28), E),
        (4, c(-W + 0.004, 1.98, 1.28), E),
        (1, c(-3.02, 1.72, S - 0.004), PI),
        (2, c(-2.32, 1.62, S - 0.004), PI),
        (5, c(-2.44, 2.10, S - 0.004), PI),
    ] {
        b.at(at, yaw(a));
        fittings::hung(&mut b, i);
        b.pop();
    }
    // Two pairs of shoes on a sheet of last week's news, a basket, what belongs to him.
    b.at(c(3.24, 0.0, 0.90), yaw(-E));
    b.with(paint(0xe4e0d2)).cube(v(0.0, 0.002, 0.0), v(0.30, 0.002, 0.20), 0.0);
    b.at(v(-0.14, 0.004, 0.0), Quat::IDENTITY);
    fittings::shoes(&mut b, 0x8a4f3a);
    b.pop();
    b.at(v(0.14, 0.004, 0.01), yaw(0.06));
    fittings::shoes(&mut b, 0x4a5a7c);
    b.pop();
    b.pop();
    b.at(c(2.92, 0.0, 0.80), Quat::IDENTITY);
    for (z, col, inside) in [(-0.09f32, 0x3f6f73u32, 0x9a5a3au32), (0.09, 0xd3a24c, 0x9cc3cc)] {
        b.at(v(0.0, 0.0, z), Quat::IDENTITY);
        b.with(enamel(col)).lathe(&[(0.0, 0.0), (0.066, 0.0), (0.078, 0.040), (0.070, 0.042), (0.060, 0.012), (0.0, 0.012)], 22, false);
        b.with(paint(inside)).disc(0.028, 0.065, 18, true);
        b.pop();
    }
    b.pop();
    b.at(c(0.62, 0.0, 2.16), Quat::IDENTITY);
    b.with(paint(0xb98a52));
    for i in 0..9 {
        let (y, q) = (0.030 + 0.044 * i as f32, 0.190 + 0.0075 * i as f32);
        let ring: Vec<Vec3> = (0..=24).map(|k| { let a = k as f32 / 24.0 * TAU; v(a.cos() * q, y + 0.004 * ((k + i) % 2) as f32, a.sin() * q * 0.82) }).collect();
        b.with(paint(if i % 2 == 0 { 0xb98a52 } else { 0xc99a62 })).tube(&ring, &[0.024; 25], 6, 1.0, Vec3::Y, false);
    }
    b.with(cloth(0xefe4cc));
    pillow_at(&mut b, v(0.02, 0.385, 0.0), v(0.190, 0.085, 0.150), 0.3, 71);
    b.with(cloth(0x3f6f73));
    pillow_at(&mut b, v(-0.06, 0.430, 0.04), v(0.120, 0.055, 0.105), 1.1, 72);
    b.with(cloth(0xb5563a));
    pillow_at(&mut b, v(0.09, 0.440, -0.05), v(0.090, 0.050, 0.090), 0.2, 73);
    b.pop();
    // Books by the bed, and what one reaches for at night.
    let mut r = Rng::new(33);
    b.at(c(-1.98, 0.0, -1.60), yaw(0.2));
    let y = pile(&mut b, &mut r, 13);
    b.at(v(0.0, y, 0.0), yaw(0.5));
    mug(&mut b, 0xb5563a);
    b.pop();
    b.pop();
    fixed(p, "flat bits", b.finish(), zero);

    // Everything that comes and goes.
    let name = |p: &mut Placer, name: &'static str, m: Mesh| p.mover(name, m, 420.0);
    let (town, lamps) = roofs::town();
    for (n, m) in [("flat town", town), ("flat town lamps", lamps), ("flat frame", frame())] {
        let id = p.shell(n, m, 4000.0);
        p.w.moving.insert(n, id);
    }
    let leafy = |m: Mesh| crate::scene::Part { solid: Mesh::default(), leafy: m };
    let id = p.lib.add(crate::scene::Model { name: "flat rain", lods: vec![(leafy(roofs::rain()), 420.0)], impostor: 0.0, shell: true });
    p.w.moving.insert("flat rain", id);
    let [x0, x1, y0, y1] = PANE;
    for (n, m) in [("flat drops", roofs::drops(x1 - x0, y1 - y0, 210, 5)), ("roof drops", roofs::drops(HATCH[1] - HATCH[0], (HATCH[3] - HATCH[2]) * 1.4, 70, 6))] {
        let id = p.shell(n, m, 60.0);
        p.w.moving.insert(n, id);
    }
    name(p, "old chair", furniture::recliner());
    name(p, "up chair", furniture::proper_chair());
    let long = RAIL.y - 0.62;
    name(p, "old curtains", furniture::bed_sheet(0.92, 1.12));
    name(p, "up curtains", furniture::curtain(0.42, long, 0x4d5f8c, 5, 3));
    name(p, "curtains drawn", furniture::curtain((DORMER[1] - DORMER[0]) * 0.5 - 0.04, long, 0x4d5f8c, 9, 4));
    let mut b = Builder::new();
    b.with(steel(0xb9a06a));
    let wide = DORMER[1] - DORMER[0] - 0.10;
    b.cylinder(v(-0.04, 0.0, 0.0), v(wide + 0.04, 0.0, 0.0), 0.0115, 0.0115, 10, true);
    for x in [-0.02, wide + 0.02] {
        b.cylinder(v(x - 0.012, 0.0, 0.0), v(x + 0.012, 0.0, 0.0), 0.026, 0.026, 14, true);
    }
    name(p, "curtain rail", b.finish());
    name(p, "old kettle", furniture::saucepan());
    name(p, "up kettle", furniture::kettle());
    name(p, "old tree", furniture::cat_box());
    name(p, "up tree", furniture::cat_tree());
    name(p, "old lamp", furniture::candle());
    name(p, "up lamp", furniture::floor_lamp());
    name(p, "flat lamp", furniture::desk_lamp());
    name(p, "parcel", furniture::parcel(false));
    name(p, "open parcel", furniture::parcel(true));
    name(p, "short hand", fittings::hand(0.066, 0.0052, DARK));
    name(p, "long hand", fittings::hand(0.104, 0.0036, DARK));
    let (visor, line) = visor();
    name(p, "visor", visor);
    name(p, "visor line", line);

    // ---- Where nobody walks. Nothing is higher than the hip, or the camera would run into it.
    let hip = 1.15;
    let [d0, d1, dz, _] = DORMER;
    keep_out(p, [-W - 0.4, -W, N - 1.0, S + 0.4], hip);
    keep_out(p, [W, W + 0.4, N - 1.0, S + 0.4], hip);
    keep_out(p, [-W - 0.4, W + 0.4, S, S + 0.4], hip);
    keep_out(p, [-W, d0, N - 0.9, N + 0.32], hip);
    keep_out(p, [d1, W, N - 0.9, N + 0.27], hip);
    keep_out(p, [d0, d1, dz - 0.4, dz], hip);
    keep_out(p, [-1.72, 0.55, dz, -1.87], 0.62);
    keep_out(p, [2.90, W, -2.30, 0.60], hip);
    keep_out(p, [-W, -2.77, -1.46, 0.18], hip);
    keep_out(p, [-W, -2.90, 0.49, 0.95], 0.80);
    p.wall(xz(AT) + xz(DIVE.0) + Vec2::new(0.03, -0.04), Vec2::new(0.30, 0.86), DIVE.1, -1.0, 0.75);
    for (at, q, high) in [(TREE.0, 0.24, 0.90), (LAMP2.0, 0.20, 0.80), (c(0.62, 0.0, 2.16), 0.24, 0.60), (c(-2.38, 0.0, -0.98), 0.18, 0.80), (c(-1.98, 0.0, -1.60), 0.14, 0.60), (c(d0 - 0.065, 0.0, RIDGE - 0.07), 0.08, 2.6), (c(d1 + 0.065, 0.0, RIDGE - 0.07), 0.08, 2.6)] {
        p.post(AT + at, q, high);
    }

    // ---- Where things happen.
    for (name, at, look) in SPOTS {
        p.w.spots.insert(name, Spot { pos: AT + at, yaw: dir_yaw(look - at) });
    }
    // The fronts of things look along +Z, people along −Z.
    let dive = DIVE.0;
    p.w.spots.insert("flat dive", Spot { pos: AT + dive, yaw: DIVE.1 + PI });
    for (name, at) in [("up chair", DIVE), ("up curtains", (RAIL, 0.0)), ("up kettle", (on(KITCHEN, fittings::HOB), KITCHEN.1)), ("up tree", TREE), ("up lamp", LAMP2), ("flat parcel", PARCEL)] {
        p.w.spots.insert(name, Spot { pos: AT + at.0, yaw: at.1 });
    }
    let nest = on(TREE, furniture::NEST);
    p.w.spots.insert("cat tree", Spot { pos: AT + nest, yaw: TREE.1 + PI });
    p.w.spots.insert("cat box", Spot { pos: AT + on(TREE, Vec3::Y * furniture::BOX_TOP), yaw: TREE.1 + PI });
    p.w.spots.insert("cat parcel", Spot { pos: AT + PARCEL.0 + Vec3::Y * 0.291, yaw: PARCEL.1 + PI });
    // The visor on its stand, as somebody would wear it: looking along −Z.
    p.w.spots.insert("visor", Spot { pos: AT + on(PERCH, furniture::PERCH), yaw: PERCH.1 + PI });
}

fn pillow_at(b: &mut Builder, at: Vec3, half: Vec3, a: f32, seed: u32) {
    b.at(at, yaw(a));
    pillow(b, half, seed);
    b.pop();
}

/// The dark round a room one looks into from outside. Forty metres of it.
fn frame() -> Mesh {
    let mut b = Builder::new();
    b.with(paint(0x4a5264));
    let q = 20.0;
    b.quad(v(-q, -q, 0.0), v(q, -q, 0.0), v(q, q, 0.0), v(-q, q, 0.0));
    b.finish()
}

/// The visor people wear, off its owner; and by itself whatever shines on it.
fn visor() -> (Mesh, Mesh) {
    let mut b = Builder::new();
    things::build(Gear::Visor, &mut b);
    let all = b.finish();
    let shines = |i: &u32| all.verts[*i as usize].mat[3] > 0;
    let part = |lit: bool| Mesh { verts: all.verts.clone(), idx: all.idx.chunks_exact(3).filter(|t| t.iter().all(shines) == lit).flatten().copied().collect() };
    let mut line = part(true);
    if line.idx.is_empty() {
        // Until there is a real one: a line of light across a mask.
        let mut b = Builder::new();
        b.with(Mat::glow(0x7fe6ff, 7.0));
        let arc: Vec<Vec3> = (0..=12).map(|i| { let a = lerp(-1.1, 1.1, i as f32 / 12.0); v(a.sin() * 0.088, 0.004, -a.cos() * 0.112 + 0.004) }).collect();
        b.tube(&arc, &[0.0042; 13], 7, 1.0, Vec3::Y, true);
        line = b.finish();
    }
    (part(false), line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Library;
    use crate::sets::Zone;

    #[test]
    fn everybody_finds_their_place() {
        let mut lib = Library::default();
        let w = World::only(Zone::Flat, &mut lib);
        let tris: usize = lib.models.iter().map(|m| m.lods[0].0.solid.tris() + m.lods[0].0.leafy.tris()).sum();
        println!("{} models, {tris} triangles", lib.models.len());
        assert!(tris < 400_000);
        for m in &lib.models {
            let bad = m.lods[0].0.solid.verts.iter().filter(|v| !v.pos.iter().chain(&v.uv).all(|x| x.is_finite())).count();
            assert_eq!(bad, 0, "{} has corners that are not numbers", m.name);
        }
        for name in ["flat door", "flat you", "flat kitchen", "flat window", "flat mirror", "flat table", "flat fridge", "flat visor", "cat door", "cat rug", "cat visor"] {
            let p = w.spot(name).pos;
            let moved = (w.push_out(p, 0.30) - p).length();
            assert!(moved < 0.12, "{name} is inside something: {moved}");
        }
        for name in ["flat bed", "flat dive", "flat parcel", "flat cat", "up chair", "up curtains", "up kettle", "up tree", "up lamp"] {
            w.spot(name);
        }
        // From the door one can walk to everything, without a map.
        let door = xz(w.spot("flat you").pos);
        for to in ["flat kitchen", "flat window", "flat mirror", "flat table", "flat visor", "flat fridge"] {
            let end = xz(w.spot(to).pos);
            assert!(reaches(&w, door, end), "no way from the door to {to}");
        }
    }

    /// A flood over the floor in steps of a hand.
    fn reaches(w: &World, a: Vec2, b: Vec2) -> bool {
        let key = |p: Vec2| ((p.x * 10.0).round() as i32, (p.y * 10.0).round() as i32);
        let (goal, mut seen, mut todo) = (key(b), std::collections::HashSet::new(), vec![key(a)]);
        while let Some(k) = todo.pop() {
            if (k.0 - goal.0).abs() <= 1 && (k.1 - goal.1).abs() <= 1 {
                return true;
            }
            for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (k.0 + d.0, k.1 + d.1);
                let p = Vec3::new(n.0 as f32 * 0.1, 0.0, n.1 as f32 * 0.1);
                if (w.push_out(p, 0.28) - p).length() < 0.02 && seen.insert(n) {
                    todo.push(n);
                }
            }
        }
        false
    }

    #[test]
    fn the_day_goes_round() {
        for i in 0..96 {
            let air = Air { hour: i as f32 * 0.25, ..Default::default() };
            let e = env(Vec3::ZERO, &air);
            assert!(e.key.is_normalized() && e.sun.is_normalized(), "at {}", air.hour);
            assert!(e.key.z < -0.3, "the sun shines through the south wall at {}", air.hour);
        }
        assert!(hour(9.8).town > 0.9 && hour(1.2).town < 0.1);
    }
}
