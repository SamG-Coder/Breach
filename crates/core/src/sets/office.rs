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
//!   badge  lockers  | Nell | Tam           | Gwen | free   | post | Dom
//!   camera          | you  | Osman         | Bea  | plants |      | behind his shelves
//!   ======================= windows, and a ledge to sit on ==================
//! ```
//!
//! What stands still is built once. What depends on the hour, the weather and the power is put on top
//! of it by [`draw`]: the lamps, which go out row by row, the screens, the clock, the rain, the city
//! after dark. [`KNOBS`] says what a stretch may turn, [`MOVERS`] what it may carry away.

use super::office_bits::*;
use super::office_city;
use super::office_desks;
use super::office_lobby;
use super::office_rooms;
use super::office_shell;
use super::Air;
use crate::math::*;
use crate::mesh::*;
use crate::scene::{part, DrawList, Env, Inst, Light, Particle, Window};
use crate::world::{Placer, Spot, World};
use glam::{Mat4, Quat, Vec2, Vec3};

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
/// The eye of the badge camera. It looks along -X, at whoever stands on the mark.
pub const CAMERA: Vec3 = Vec3::new(-9.60, 1.52, 5.4);

/// What a stretch may turn, by the name in [`World::knobs`]. What it has not touched does what it
/// does by itself.
///
/// - `rows`: how many rows of lamps have gone out, 0 to [`ROWS`], from the far end of the floor towards
///   your desk. Yours is not among them. By itself all burn until eight, then only yours does.
/// - `your lamp`: 0 to 1, the one over your desk.
/// - `flicker`: 1 makes the lamps near the hero nervous.
/// - `desk`: 0 your desk stands on the folder; 1 the folder is gone and the desk leans on its short leg;
///   from 1 to 2 it falls over; 3 somebody has made it a foot, and it stands straight.
/// - `wobble`: 0 to 1, how much it rocks at this moment.
/// - `lift`: 0 to 1, how far the doors at `lift` are open.
/// - `day`: 0 Monday to 5 Saturday, 6 the Monday after: the leaf of the calendar.
/// - `trolley`, `ladder`: 0 when a stretch draws it itself.
pub const KNOBS: [&str; 9] = ["rows", "your lamp", "flicker", "desk", "wobble", "lift", "day", "trolley", "ladder"];

/// Models a stretch may put anywhere, by the name in [`World::moving`]. A chair or a trolley looks
/// along -Z or runs along X; everything stands on its origin.
pub const MOVERS: [&str; 8] = ["folder", "ladder", "ladder folded", "trolley", "swivel chair", "plain chair", "power strip", "lantern"];

// ---------------------------------------------------------------- Light

/// The day at one hour: where the sun stands (from the south towards the west, and up), its colour,
/// how bright the glass of the windows is, what comes down from the ceiling and back up from the
/// floor, and what the distance looks like.
struct Look {
    hour: f32,
    sun: (f32, f32),
    key: Vec3,
    glass: Vec3,
    above: Vec3,
    below: Vec3,
    haze: Vec3,
}
const fn c(r: f32, g: f32, b: f32) -> Vec3 {
    Vec3::new(r, g, b)
}
const DAY: [Look; 9] = [
    Look { hour: 5.0, sun: (-1.45, 0.02), key: c(0.0, 0.0, 0.0), glass: c(0.12, 0.16, 0.30), above: c(0.045, 0.055, 0.095), below: c(0.028, 0.030, 0.045), haze: c(0.10, 0.14, 0.24) },
    Look { hour: 7.0, sun: (-1.05, 0.22), key: c(6.4, 4.1, 2.5), glass: c(1.90, 1.90, 2.20), above: c(0.31, 0.34, 0.41), below: c(0.38, 0.34, 0.32), haze: c(0.86, 0.76, 0.74) },
    Look { hour: 9.0, sun: (-0.80, 0.48), key: c(7.6, 6.7, 5.3), glass: c(2.80, 3.02, 3.20), above: c(0.43, 0.49, 0.53), below: c(0.54, 0.52, 0.48), haze: c(0.92, 1.03, 1.10) },
    Look { hour: 12.5, sun: (-0.10, 0.92), key: c(7.8, 7.3, 6.4), glass: c(3.00, 3.22, 3.40), above: c(0.46, 0.52, 0.56), below: c(0.56, 0.55, 0.52), haze: c(0.90, 1.05, 1.14) },
    Look { hour: 15.5, sun: (0.62, 0.62), key: c(7.8, 6.9, 5.3), glass: c(2.95, 3.05, 3.05), above: c(0.45, 0.50, 0.53), below: c(0.59, 0.54, 0.46), haze: c(0.98, 1.04, 1.04) },
    Look { hour: 17.4, sun: (0.92, 0.27), key: c(9.4, 5.5, 2.3), glass: c(3.00, 2.25, 1.62), above: c(0.35, 0.34, 0.38), below: c(0.54, 0.41, 0.28), haze: c(1.15, 0.82, 0.55) },
    Look { hour: 18.8, sun: (1.20, 0.06), key: c(4.4, 1.7, 0.8), glass: c(0.92, 0.70, 0.88), above: c(0.13, 0.13, 0.19), below: c(0.12, 0.10, 0.11), haze: c(0.55, 0.36, 0.42) },
    Look { hour: 19.9, sun: (1.45, 0.02), key: c(0.0, 0.0, 0.0), glass: c(0.15, 0.19, 0.35), above: c(0.040, 0.050, 0.088), below: c(0.030, 0.034, 0.052), haze: c(0.065, 0.085, 0.17) },
    Look { hour: 24.0, sun: (1.45, 0.02), key: c(0.0, 0.0, 0.0), glass: c(0.09, 0.12, 0.24), above: c(0.026, 0.034, 0.064), below: c(0.018, 0.022, 0.036), haze: c(0.034, 0.048, 0.100) },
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
        glass: a.glass.lerp(b.glass, t),
        above: a.above.lerp(b.above, t),
        below: a.below.lerp(b.below, t),
        haze: a.haze.lerp(b.haze, t),
    }
}
/// How much of the light of the day is gone, 0 to 1.
fn dark(l: &Look, air: &Air) -> f32 {
    (smoothstep(17.6, 19.6, l.hour) + smoothstep(7.2, 6.0, l.hour)).max(0.70 * air.storm).min(1.0)
}

/// How bright the storm flashes right now, 0 to 1: two strokes, then some ten seconds of nothing. The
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

/// The air at a place measured from [`AT`]. The light of the lamps is not in it: [`draw`] adds that.
pub fn env(eye: Vec3, air: &Air) -> Env {
    let l = look(air.hour);
    let storm = saturate(air.storm);
    let flash = lightning(air);
    let sun = Vec3::new(-l.sun.0.sin() * l.sun.1.cos(), l.sun.1.sin().max(0.05), l.sun.0.cos() * l.sun.1.cos());
    // Under the storm it is all one grey, and a third of what it was.
    let grey = |c: Vec3, k: f32| c.lerp(Vec3::new(0.80, 1.00, 1.18) * c.dot(Vec3::new(0.25, 0.60, 0.15)) * k, storm);
    // After sunset a moon stands over the bay and draws the windows on the carpet.
    let moon = smoothstep(19.4, 20.8, l.hour) * (1.0 - storm);
    let (key, key_color) = if moon > 0.0 { (Vec3::new(0.46, 0.58, 0.74), Vec3::new(0.34, 0.52, 0.95) * 0.85 * moon) } else { (sun, l.key * (1.0 - storm)) };
    let glass = grey(l.glass, 0.30) + Vec3::new(5.0, 6.0, 8.0) * flash;
    // No window shines round two corners. In the cupboard and behind reception it is a shade darker.
    let inner = smoothstep(-6.2, -6.9, eye.z) * smoothstep(-4.8, -5.3, eye.x);
    let glass = glass * (1.0 - 0.75 * inner);
    let mid = (GLASS_Y.0 + GLASS_Y.1) * 0.5;
    let high = GLASS_Y.1 - GLASS_Y.0;
    let east = |z: f32| Window::new(AT + Vec3::new(X, mid, z), Vec3::NEG_X, 2.8, high, glass * 0.95).panes(2);
    Env {
        indoor: true,
        windows: [Window::new(AT + Vec3::new(0.0, mid, Z), Vec3::NEG_Z, X * 2.0 - 0.5, high, glass).panes(16), east(EAST[0]), east(EAST[1]), east(EAST[2])],
        ambient: grey(l.above, 0.46) + Vec3::new(0.10, 0.12, 0.17) * flash,
        bounce: grey(l.below, 0.36),
        sun,
        moon: Vec3::new(0.40, 0.24, 0.88).normalize(),
        key: if flash > 0.0 { Vec3::new(-0.25, 0.45, 0.85) } else { key }.normalize(),
        key_color: key_color + Vec3::new(3.0, 3.8, 5.6) * flash,
        sky: 1.0,
        clouds: lerp(0.45, 1.0, storm),
        shafts: 0.0,
        dust: 0.35 * dark(&l, air),
        fog_density: lerp(0.00060, 0.0030, storm),
        fog_falloff: 0.008,
        fog_base: -UP,
        fog_color: grey(l.haze, 0.26) + Vec3::new(0.7, 0.85, 1.1) * flash,
        saturation: 1.05,
        ..Env::default()
    }
}
/// The glass begins and ends here.
const GLASS_Y: (f32, f32) = office_shell::GLASS;

// ---------------------------------------------------------------- Lamps

/// Opal globes on cables, in the order in which Halvard turns them off: from the far end of the floor
/// towards your desk, a row at a time. Place of the globe, and how strong it is.
pub const LAMPS: [&[(Vec3, f32)]; 9] = [
    &[(c(10.0, 2.55, -6.55), 1.0), (c(10.0, 2.55, -4.75), 1.0)],
    &[(c(10.5, 2.58, 5.90), 1.0), (c(9.8, 2.60, 0.30), 0.8)],
    &[(c(4.2, 2.20, -5.75), 0.9), (c(3.3, 2.50, -7.80), 0.6), (c(5.1, 2.50, -7.80), 0.6)],
    &[(c(5.3, 2.60, 0.60), 0.8), (c(-3.0, 2.50, -4.60), 0.8), (c(-0.8, 2.50, -4.60), 0.8)],
    &[(c(2.55, 2.58, 5.95), 0.9), (c(2.55, 2.58, 4.35), 0.9), (c(1.45, 2.58, 5.95), 0.9), (c(1.45, 2.58, 4.35), 0.9)],
    &[(c(-10.5, 2.60, -7.10), 0.8), (c(-10.9, 2.60, -2.25), 0.9), (c(-8.7, 2.40, -3.60), 0.7), (c(-10.5, 2.60, 1.20), 0.8)],
    &[(c(1.9, 2.60, 0.60), 0.8), (c(-1.5, 2.60, 0.60), 0.8)],
    &[(c(-10.4, 2.60, 5.40), 0.8), (c(-6.4, 2.60, 0.60), 0.7)],
    &[(c(-3.75, 2.58, 4.35), 0.9), (c(-3.75, 2.58, 5.95), 0.9), (c(-4.85, 2.58, 4.35), 0.9)],
];
pub const ROWS: usize = LAMPS.len();
/// The one that stays on for whoever is last.
pub const YOURS: Vec3 = c(-4.85, 2.58, 5.95);
const GLOBE: f32 = 0.155;
const LAMPLIGHT: Vec3 = c(1.0, 0.80, 0.55);
/// What else needs power, by the row it goes out with: screens, small lamps, numbers over the lifts.
const LIT: [&str; ROWS] = ["lit meeting", "lit dom", "lit kitchen", "lit bartleby", "lit east desks", "lit lobby", "lit cupboard", "lit badge", "lit west desks"];
/// Small lamps on desks: with which row they go, where the light is, and how far it reaches.
const SMALL: [(usize, Vec3, f32); 5] = [
    (5, c(-9.40, 1.42, -2.52), 2.6),
    (4, c(1.60, 1.02, 6.55), 2.2),
    (3, c(-2.02, 1.42, -8.62), 2.0),
    (6, c(-6.2, 2.40, -7.6), 3.2),
    (8, c(-4.05, 1.00, 3.90), 1.6),
];

/// Everything in the rooms that depends on the hour, the weather or a knob. `eye` is measured from
/// [`AT`].
pub fn draw(w: &World, eye: Vec3, air: &Air, list: &mut DrawList) {
    let l = look(air.hour);
    let gone = dark(&l, air);
    let id = |name: &str| w.moving[name];
    let here = |p: Vec3, yaw: f32| Inst::new(AT + p, yaw, 1.0);

    // ---- The lamps.
    let out = w.knob("rows").unwrap_or(if l.hour > 20.0 || l.hour < 6.5 { ROWS as f32 } else { 0.0 });
    let hero = Vec3::new(list.env.hero.x, 0.0, list.env.hero.z) - AT.with_y(0.0);
    let nervous = w.knob("flicker").unwrap_or(0.0);
    let burn = |p: Vec3, k: f32| {
        let near = smoothstep(4.2, 2.2, xz(p).distance(xz(hero))) * nervous;
        let gap = (hash01((air.time * 17.0) as i32, (p.x * 10.0) as i32, 5) > 0.45) as u32 as f32;
        k * air.power * (1.0 - near * gap)
    };
    // A row goes out within a fifth of a second.
    let row = |i: usize| saturate((i as f32 + 1.0 - out) * 5.0);
    let mut burning = 0.0;
    let mut lamp = |p: Vec3, k: f32| {
        if k <= 0.01 {
            return;
        }
        burning += k;
        list.props.push((id("globe"), here(p, 0.0).glow(lerp(0.62, 1.0, gone) * k.min(1.0))));
        let k = k * lerp(1.5, 7.0, gone);
        list.lights.push(Light { size: 0.45, ..Light::new(AT + p - Vec3::Y * 0.22, lerp(4.5, 7.5, gone), LAMPLIGHT * k) });
    };
    for (i, r) in LAMPS.iter().enumerate() {
        r.iter().for_each(|(p, k)| lamp(*p, burn(*p, k * row(i))));
    }
    lamp(YOURS, burn(YOURS, w.knob("your lamp").unwrap_or(1.0)));
    // What they send back from walls and ceiling.
    let back = burning / 24.0 * gone;
    list.env.ambient += LAMPLIGHT * Vec3::new(0.110, 0.115, 0.125) * back;
    list.env.bounce += LAMPLIGHT * Vec3::new(0.105, 0.090, 0.075) * back;
    for (i, name) in LIT.iter().enumerate() {
        let k = row(i) * air.power;
        if k > 0.02 {
            list.props.push((id(name), here(Vec3::ZERO, 0.0).glow(k)));
        }
    }
    for (i, p, r) in SMALL {
        let k = row(i) * air.power;
        if k > 0.02 {
            list.lights.push(Light { size: 0.10, ..Light::new(AT + p, r, LAMPLIGHT * lerp(0.35, 2.2, gone) * k) });
        }
    }
    // Bartleby blinks: long, long, short. It has been looked up. It means nothing.
    let t = air.time.rem_euclid(3.2);
    let blink = (t < 0.8 || (1.2..2.0).contains(&t) || (2.4..2.7).contains(&t)) && air.power > 0.3;
    list.props.push((id("error light") + blink as u16, here(office_rooms::ERROR, 0.0)));
    if blink {
        list.lights.push(Light::new(AT + office_rooms::ERROR + Vec3::new(0.0, 0.05, 0.12), 2.2, Vec3::new(1.0, 0.24, 0.12) * lerp(0.35, 1.5, gone)));
    }
    // The way out has a battery of its own.
    let green = Vec3::new(0.16, 0.95, 0.52);
    for (p, r) in [(Vec3::new(STAIRS.0, 2.25, -Z + 0.45), 5.5), (Vec3::new(LOBBY + 0.35, 2.75, 0.55), 5.0), (Vec3::new(LOBBY - 0.35, 2.75, 0.55), 5.0)] {
        list.lights.push(Light { size: 0.22, ..Light::new(AT + p, r, green * (0.12 + 1.25 * gone * (1.0 - 0.80 * air.power))) });
    }

    // ---- What tells the time and the day.
    let turn = |t: f32| Quat::from_rotation_z(-t * TAU);
    for (i, t) in [air.hour / 12.0, air.hour, (air.time / 60.0 * 60.0).floor() / 60.0].into_iter().enumerate() {
        list.props.push((id("clock hand") + i as u16, Inst::posed(AT + office_rooms::CLOCK, turn(t), 1.0)));
    }
    let day = (w.knob("day").unwrap_or(0.0) as usize).min(office_rooms::DAYS.len() - 1);
    list.props.push((id("day") + day as u16, here(office_rooms::TODAY, 0.0)));

    // ---- The lifts. Only the one that you take ever comes.
    let open = saturate(w.knob("lift").unwrap_or(0.0));
    for (i, z) in LIFTS.into_iter().enumerate() {
        let k = if i == 1 { open } else { 0.0 } * office_lobby::LIFT * 0.94;
        for s in [-1.0f32, 1.0] {
            // The leaf on the left is the one on the right, seen from the other side.
            let p = Vec3::new(-X - 0.075, 0.0, z - s * k);
            list.props.push((id("lift leaf") + (s < 0.0) as u16, here(p, PI * 0.5)));
        }
        if k > 0.05 && air.power > 0.3 {
            list.lights.push(Light { size: 0.3, ..Light::new(AT + Vec3::new(-X - 0.7, 2.1, z), 3.4, Vec3::new(1.0, 0.92, 0.76) * 2.2 * open) });
        }
    }
    if w.knob("trolley") != Some(0.0) {
        list.props.push((id("trolley"), here(TROLLEY, 0.0)));
    }
    if w.knob("ladder") != Some(0.0) {
        list.props.push((id("ladder folded"), here(Vec3::new(-X + 0.12, 0.0, -5.95), -PI * 0.5)));
    }
    your_desk(w, air, list);
    outside(w, &l, air, list);
    if air.storm > 0.05 {
        rain(eye, air, list);
    }
}

// ---------------------------------------------------------------- Your desk

/// How your desk stands: the way from its own frame into the world.
fn stand(tilt: f32) -> Mat4 {
    let s = &SPOTS[YOU];
    // It turns about the line between the two feet beside the short one.
    let (a, b) = (Vec3::new(-office_desks::LEG.x, 0.0, office_desks::LEG.y), Vec3::new(office_desks::LEG.x, 0.0, office_desks::FAR + 0.05));
    let hinge = Mat4::from_translation(a) * Mat4::from_quat(Quat::from_axis_angle((b - a).normalize(), tilt)) * Mat4::from_translation(-a);
    Mat4::from_rotation_translation(Quat::from_rotation_y(s.3), AT + Vec3::new(s.1, 0.0, s.2)) * hinge
}
fn your_desk(w: &World, air: &Air, list: &mut DrawList) {
    let id = |name: &str| w.moving[name];
    let k = w.knob("desk").unwrap_or(0.0);
    let mended = k > 2.5;
    // On its short leg it leans by four degrees. Lying on its corner it leans by forty-six.
    let lean = 0.0726;
    let fall = if mended { 0.0 } else { saturate(k - 1.0) };
    let rock = w.knob("wobble").unwrap_or(0.0) * 0.016 * (air.time * 14.0).sin();
    let tilt = if mended { 0.0 } else { lean * saturate(k) + rock.max(-0.012) + (0.80 - lean) * fall * fall };
    let desk = stand(tilt);
    let put = |list: &mut DrawList, name: u16, m: Mat4, glow: f32| {
        let (_, r, p) = m.to_scale_rotation_translation();
        list.props.push((name, Inst::posed(p, r, 1.0).glow(glow)));
    };
    put(list, id("your desk"), desk, 1.0);
    let flat = stand(0.0);
    for (i, (at, end, [y, x, z])) in office_desks::LOADS.into_iter().enumerate() {
        // Each lets go a little later than the one before, flies a little, and lies where it lies.
        let t = saturate((fall - 0.22 - 0.045 * i as f32) / (0.42 + 0.02 * i as f32));
        let on = desk * Mat4::from_translation(at);
        let (_, r0, p0) = on.to_scale_rotation_translation();
        let (_, r1, p1) = (flat * Mat4::from_rotation_translation(Quat::from_rotation_y(y) * Quat::from_rotation_x(x) * Quat::from_rotation_z(z), end)).to_scale_rotation_translation();
        let p = p0.lerp(p1, t) + Vec3::Y * 0.55 * t * (1.0 - t);
        list.props.push((id("your things") + i as u16, Inst::posed(p, r0.slerp(r1, t), 1.0)));
        let awake = w.knob("rows").unwrap_or(if air.hour > 20.0 { 9.0 } else { 0.0 }) < ROWS as f32;
        if i == 0 && air.power > 0.3 && fall < 0.3 && awake {
            put(list, id("your screen"), desk, air.power);
        }
    }
    // The folder, or what somebody has made instead of it.
    let foot = Vec3::new(SPOTS[YOU].1 - office_desks::LEG.y, 0.0, SPOTS[YOU].2 + office_desks::LEG.x);
    let folder = foot + Vec3::new(0.143, 0.0, -0.030);
    let under = k < 0.5;
    if under {
        list.props.push((id("folder"), Inst::new(AT + folder, 0.0, 1.0)));
    }
    let strip = folder + Vec3::new(0.114, if under { office_desks::SHORT } else { 0.0 }, 0.0);
    list.props.push((id("power strip"), Inst::new(AT + strip, 0.0, 1.0)));
    if mended {
        list.props.push((id("new foot"), Inst::new(AT + foot, 0.0, 1.0)));
    }
}
/// Which of the spots is yours.
const YOU: usize = 9;

// ---------------------------------------------------------------- Outside

fn outside(w: &World, l: &Look, air: &Air, list: &mut DrawList) {
    let id = |name: &str| w.moving[name];
    let gone = dark(l, air);
    let c = AT - Vec3::Y * UP;
    // Windows light up one house after the other, but from up here that is one curve.
    let shine = smoothstep(0.10, 0.85, gone);
    let lights = |list: &mut DrawList, name: u16, at: Inst| {
        if shine > 0.02 {
            list.props.push((name, at.glow(shine)));
        }
    };
    for i in 0..office_city::SLICES {
        lights(list, id("city lights") + i as u16, Inst::new(c, 0.0, 1.0));
    }
    let turn = air.time * TAU / 360.0;
    let wheel = Inst::posed(c + office_city::WHEEL, Quat::from_rotation_z(turn), 1.0);
    list.props.push((id("wheel"), wheel));
    lights(list, id("wheel lights"), wheel);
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
        lights(list, id("little tram lights"), at);
    }
    let s = (air.time * 2.6 + 200.0).rem_euclid(660.0);
    let (x, yaw) = if s < 330.0 { (-70.0 + s, 0.0) } else { (260.0 - (s - 330.0), PI) };
    let at = Inst::new(c + Vec3::new(x, -2.0, 590.0 + 0.12 * x), yaw, 1.0);
    list.props.push((id("ferry"), at));
    lights(list, id("ferry lights"), at);
}

/// Rain beyond the glass, and what runs down it.
fn rain(eye: Vec3, air: &Air, list: &mut DrawList) {
    let grey = Vec3::new(0.55, 0.66, 0.78) * (0.35 + 2.0 * lightning(air));
    let fall = Vec3::new(-1.6, -11.0, -0.8);
    for i in 0..(230.0 * air.storm) as i32 {
        let h = |n: i32| hash01(i, n, 31);
        // Two fronts have windows; the long one gets most of it.
        let t = (air.time * (1.15 + 0.4 * h(0)) + h(1) * 9.0).fract();
        let far = 0.4 + 5.0 * h(2) * h(2);
        let p = if i % 5 == 0 { Vec3::new(X + far, 0.0, lerp(-7.5, 7.5, h(3))) } else { Vec3::new(lerp(-X, X, h(3)), 0.0, Z + far) };
        let p = p + Vec3::Y * lerp(5.0, -1.8, t) + Vec3::new(-0.9, 0.0, -0.45) * t;
        list.particles.push(Particle { pos: (AT + p).into(), size: 0.007 + 0.004 * h(4), vel: fall.into(), stretch: 0.018 + 0.014 * h(5), color: grey.into(), opacity: 0.0, kind: part::GLOW, seed: h(6), ..Default::default() });
    }
    // Drops run down the panes near whoever looks: they wait, make up their mind, and go.
    for i in 0..(150.0 * air.storm) as i32 {
        let h = |n: i32| hash01(i, n, 37);
        let x = lerp(-X + 0.4, X - 0.4, h(0));
        if (x - eye.x).abs() > 7.0 {
            continue;
        }
        let long = 3.0 + 5.0 * h(1);
        let n = ((air.time + h(2) * 40.0) / long).floor();
        let t = ((air.time + h(2) * 40.0) / long).fract();
        let go = smoothstep(0.35, 0.95, t + 0.06 * (t * 23.0).sin());
        let x = x + 0.7 * (hash01(i, n as i32, 41) - 0.5);
        let y = lerp(lerp(1.6, GLASS_Y.1 - 0.1, h(3)), GLASS_Y.0 + 0.05, go);
        let p = Vec3::new(x + 0.018 * (y * 9.0 + h(4) * 9.0).sin(), y, Z + 0.055);
        let shine = Vec3::new(0.72, 0.84, 0.94);
        list.particles.push(Particle { pos: (AT + p).into(), size: 0.0065 + 0.005 * h(5), color: (shine * 0.9).into(), opacity: 1.0, kind: part::DROP, seed: h(6), ..Default::default() });
        // And leave a line behind.
        let tail = (0.55 * go).min(GLASS_Y.1 - 0.05 - y).max(0.0);
        if tail > 0.04 {
            list.particles.push(Particle { pos: (AT + p + Vec3::Y * tail * 0.5).into(), size: 0.0045, vel: [0.0, 1.0, 0.0], stretch: tail * 0.5, color: (shine * 0.16).into(), opacity: 0.0, kind: part::GLOW, seed: h(7), ..Default::default() });
        }
    }
}

// ---------------------------------------------------------------- Building

const N: f32 = 0.0;
const E: f32 = -PI * 0.5;
const S: f32 = PI;
const W: f32 = PI * 0.5;
/// The middle of the trolley; whoever pushes it stands to the west of it.
const TROLLEY: Vec3 = c(1.72, 0.0, -1.25);

/// Everywhere something happens, measured from [`AT`]: where one stands or sits, and which way one
/// looks.
pub(super) const SPOTS: [(&str, f32, f32, f32); 41] = [
    ("office", -9.4, 0.9, E),
    ("lift", -11.95, LIFTS[1], E),
    ("lift 2", -11.95, LIFTS[0], E),
    ("reception", -10.85, -3.6, E),
    ("reception seat", -8.65, -3.6, W),
    ("badge mark", -11.7, 5.4, E),
    ("badge camera", -8.70, 5.4, W),
    ("stairs", STAIRS.0, STAIRS.1, N),
    ("switch", -8.45, -5.45, E),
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
    ("folder", -4.95, 7.55, N),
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
    ("calendar", 0.35, -7.80, N),
    ("trolley", TROLLEY.x - 0.85, TROLLEY.z, E),
    ("cupboard", -6.03, -7.75, N),
];

/// Keeps people out of a box: from, to along x, from, to along z, how high.
fn keep_out(p: &mut Placer, b: [f32; 4], high: f32) {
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
    let mut lit: Vec<Builder> = (0..ROWS).map(|_| Builder::new()).collect();
    put(p, "office", office_shell::shell(), 420.0);
    put(p, "pigeons", office_shell::guests(), 60.0);
    put(p, "lobby", office_lobby::lobby(&mut lit[5]), 420.0);
    put(p, "north wall", office_rooms::north(&mut lit[3]), 420.0);
    put(p, "middle", office_rooms::middle(), 420.0);
    put(p, "kitchen", office_rooms::kitchen(&mut lit[2]), 420.0);
    put(p, "meeting room", office_rooms::meeting(&mut lit[0]), 420.0);
    put(p, "cupboard", office_rooms::cupboard(&mut lit[6]), 420.0);
    put(p, "ledge", office_rooms::ledge(), 420.0);
    put(p, "odds", office_rooms::odds(), 420.0);
    desks(p, &mut lit);
    for (name, b) in LIT.into_iter().zip(lit) {
        p.mover(name, b.finish(), 420.0);
    }
    for (b, high) in office_shell::solid().into_iter().chain(office_lobby::solid()).chain(office_rooms::solid()) {
        keep_out(p, b, high);
    }
    movers(p);
    lamps(p);
    town(p, AT - Vec3::Y * UP);
}

/// Two islands of four, and Dom.
fn desks(p: &mut Placer, lit: &mut [Builder]) {
    let mut b = Builder::new();
    let at = |name: &str| {
        let s = SPOTS.iter().find(|s| s.0 == name).expect("a spot");
        Mat4::from_rotation_translation(Quat::from_rotation_y(s.3), Vec3::new(s.1, 0.0, s.2))
    };
    type Owner = fn(&mut Builder, &mut Builder);
    let all: [(&str, usize, Owner, u32); 7] = [
        ("desk nell", 8, office_desks::nell, 0xe0b04f),
        ("desk tam", 8, office_desks::tam, 0x7fa9a4),
        ("desk 5", 8, office_desks::osman, 0x7fa9a4),
        ("desk 6", 4, office_desks::gwen, 0xc98f77),
        ("desk 7", 4, office_desks::bea, 0x7fa9a4),
        ("desk 8", 4, office_desks::free, 0x9fb0ae),
        ("desk dom", 1, office_desks::dom, 0x8f7a66),
    ];
    for (name, row, f, chair) in all {
        let m = at(name);
        b.push(m);
        f(&mut b, &mut lit[row]);
        swivel(&mut b, chair);
        if name == "desk dom" {
            office_desks::jacket(&mut b, 0x9aa3a6);
        }
        b.pop();
    }
    b.push(at("desk 9"));
    office_desks::ward(&mut b);
    b.pop();
    b.push(at("desk you"));
    swivel(&mut b, 0x6f9c98);
    // Mended with what was at hand.
    b.with(paint(0xb9b3a4)).cube(Vec3::new(0.10, 0.4655, 0.03), Vec3::new(0.050, 0.0016, 0.016), 0.0);
    b.pop();
    b.push(at("dom guest"));
    plain_chair(&mut b, 0xd9a560);
    b.pop();
    b.push(at("reception seat"));
    swivel(&mut b, 0xc98f77);
    b.pop();
    // Felt down the middle of both islands, a basket between you and Nell, a bucket where it drips.
    for x in [-4.30f32, 2.0] {
        b.at(Vec3::new(x, 0.0, 5.15), Quat::from_rotation_y(PI * 0.5));
        office_desks::felt(&mut b, -1.58, if x > 0.0 { 0.02 } else { 1.58 }, 0x8fb0ac);
        b.pop();
        keep_out(p, [x - 0.80, x + 0.80, 3.56, 6.74], HIGH_DESK);
    }
    keep_out(p, [10.21, 11.03, 5.00, 6.80], HIGH_DESK);
    b.at(Vec3::new(-4.98, 0.0, 5.15), Quat::IDENTITY);
    office_desks::bin(&mut b, &[(-0.25, 0.10), (-0.21, -0.13), (-0.43, -0.03), (0.02, 0.26)]);
    b.pop();
    b.at(Vec3::new(-4.14, 0.0, 3.33), Quat::from_rotation_y(0.4));
    office_desks::bucket(&mut b);
    b.pop();
    p.post(AT + Vec3::new(-4.14, 0.0, 3.33), 0.15, 0.3);
    office_desks::bunting(&mut b, Vec3::new(0.02, 3.30, 8.60), Vec3::new(-3.27, 3.30, 8.60), "HAPPY 40TH DOM");
    let id = p.model("desks", b.finish(), 420.0);
    p.lib.place(id, Inst::new(AT, 0.0, 1.0));

    let mut b = Builder::new();
    office_desks::desk(&mut b, BIRCH, Some((-1.0, 0xa9b4b2)), true);
    p.mover("your desk", b.finish(), 420.0);
    let mut screen = Builder::new();
    let things = office_desks::yours(&mut screen);
    let first = things.into_iter().map(|m| p.model("your things", m, 420.0)).min().expect("a mug at least");
    p.w.moving.insert("your things", first);
    p.mover("your screen", screen.finish(), 420.0);
}
const HIGH_DESK: f32 = 0.76;

fn movers(p: &mut Placer) {
    p.mover("folder", office_desks::folder(), 60.0);
    p.mover("ladder", office_lobby::ladder(true), 200.0);
    p.mover("ladder folded", office_lobby::ladder(false), 200.0);
    p.mover("trolley", office_rooms::trolley(), 200.0);
    let one = |f: &dyn Fn(&mut Builder)| {
        let mut b = Builder::new();
        f(&mut b);
        b.finish()
    };
    p.mover("swivel chair", one(&|b| swivel(b, 0x7fa9a4)), 200.0);
    p.mover("plain chair", one(&|b| plain_chair(b, 0xd9a560)), 200.0);
    p.mover("power strip", one(&power_strip), 60.0);
    p.mover("lantern", one(&|b| office_lobby::lantern(b, 3.0)), 200.0);
    // Turned by somebody who had a lathe and an evening.
    p.mover("new foot", one(&|b| {
        b.with(wood(0xd9b683));
        b.lathe(&rounded(&[(0.0, 0.0), (0.040, 0.0), (0.044, 0.012), (0.030, 0.026), (0.036, office_desks::SHORT), (0.0, office_desks::SHORT)], 14), 16, false);
    }), 60.0);
    let first = (0..3).map(|i| p.model("clock hand", office_rooms::hand(i), 200.0)).min().expect("hands");
    p.w.moving.insert("clock hand", first);
    let first = (0..office_rooms::DAYS.len()).map(|i| p.model("day", office_rooms::today(i), 200.0)).min().expect("days");
    p.w.moving.insert("day", first);
    let first = [false, true].map(|on| p.model("error light", office_rooms::error_light(on), 200.0))[0];
    p.w.moving.insert("error light", first);
    // One leaf, and the same seen in a mirror.
    let leaf = office_lobby::leaf_of_lift();
    let mut other = Mesh::default();
    other.append(&leaf, Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)));
    other.idx.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
    let first = p.model("lift leaf", leaf, 200.0);
    p.model("lift leaf", other, 200.0);
    p.w.moving.insert("lift leaf", first);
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
    b.with(Mat::glow(0xffecd0, 1.25));
    b.lathe(&glass(1.012), 20, false);
    p.mover("globe", b.finish(), 420.0);
    // Cables, each as long as it takes, and the rose where it meets the ceiling.
    let mut b = Builder::new();
    for q in LAMPS.iter().flat_map(|r| r.iter().map(|l| l.0)).chain([YOURS]) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Library;
    use crate::sets::Zone;

    fn alone() -> (World, Library) {
        let mut lib = Library::default();
        (World::only(Zone::Office, &mut lib), lib)
    }

    #[test]
    fn one_can_walk_everywhere() {
        let (w, _) = alone();
        // Wherever somebody 1.2 m wide fits, from the lift on, in steps of a hand.
        let (step, wide) = (0.1f32, 0.6f32);
        let free = |i: i32, k: i32| {
            let p = AT + Vec3::new(i as f32 * step, 0.0, k as f32 * step);
            w.push_out(p, wide).distance(p) < 0.02
        };
        let from = ((-11.8 / step) as i32, (-1.0 / step) as i32);
        let mut seen = std::collections::HashSet::from([from]);
        let mut todo = vec![from];
        while let Some((i, k)) = todo.pop() {
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let q = (i + a, k + b);
                if q.0.abs() < 130 && q.1.abs() < 90 && !seen.contains(&q) && free(q.0, q.1) {
                    seen.insert(q);
                    todo.push(q);
                }
            }
        }
        for (name, x, z, _) in SPOTS {
            let near = seen.iter().map(|(i, k)| Vec2::new(*i as f32 * step, *k as f32 * step).distance(Vec2::new(x, z))).fold(f32::MAX, f32::min);
            assert!(near < 1.05, "{name} is {near:.2} m from the nearest place with room");
            // And there one can stand, or sit without being pushed off the chair.
            let p = AT + Vec3::new(x, 0.0, z);
            assert!(w.push_out(p, 0.3).distance(p) < 0.06, "{name} pushes by {}", w.push_out(p, 0.3) - p);
        }
    }

    #[test]
    fn it_stays_within_its_means() {
        let (w, lib) = alone();
        let tris: usize = lib.statics.iter().map(|(m, _)| lib.models[*m as usize].lods[0].0.solid.tris()).sum();
        assert!(tris < 900_000, "{tris} triangles");
        for hour in [9.0, 19.0, 21.0] {
            let mut list = DrawList::default();
            draw(&w, Vec3::ZERO, &Air { hour, ..Default::default() }, &mut list);
            assert!(list.lights.len() <= 40, "{} lamps at {hour}", list.lights.len());
        }
        for name in MOVERS {
            assert!(w.moving.contains_key(name), "{name}");
        }
    }
}
