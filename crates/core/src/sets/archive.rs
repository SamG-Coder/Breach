//! Under the Marches: every oath ever sworn, on shelves like streets.
//!
//! One line runs through all of it, from south to north, and a red carpet lies on it: the gate and its
//! stair, the hall where one takes a number, three streets of shelves, the wall of the five drawers, the
//! Registrar's round court, and behind his counter a small lamp over the oath of the Avenue. Whoever
//! leaves goes the same way back, and sees from the head of the stair how much has gone dark.
//!
//! What moves down here is in [`State`]; [`draw`] puts it into the picture, [`gloom`] into the air.

mod court;
mod cross;
mod hall;
mod parts;
mod shelves;

use super::Air;
use crate::math::*;
use crate::mesh::*;
use crate::scene::{part, DrawList, Env, Inst, Particle};
use crate::world::{LampKind, Placer, Spot, World};
use glam::{Quat, Vec2, Vec3, Vec4};
use parts::*;
use shelves::Kind;

pub const AT: Vec3 = Vec3::new(8000.0, 0.0, -6000.0);

/// Everything that is written on something down here, large enough to be read.
#[cfg(test)]
const SIGNS: [&str; 14] = [
    "OATHS", "PROMISES", "BY TOMORROW", "NEVER AGAIN", "KEPT", "TAKE A NUMBER", "NOW SERVING 3", "BACK SOON", "QUIET PLEASE", "WAY OUT", "CLOSED", "THE LONG AVENUE", "MIND YOUR", "WORDS",
];

// ---------------------------------------------------------------- The plan

/// Half the width of the middle street, the far side of the rows beside it, and the face of the shelves
/// along the outer walls. The side streets lie between the last two.
const MIDDLE: f32 = 3.2;
const ROW: f32 = 5.8;
const FACE: f32 = 11.05;
/// Stone behind it all, and how high it goes.
const WALL: f32 = 12.1;
const HIGH: f32 = 25.0;
/// The middle of a row and of a side street.
const ROW_AT: f32 = (MIDDLE + ROW) * 0.5;
const SIDE: f32 = (ROW + FACE - shelves::SILL) * 0.5;
/// Where the rows begin and end, from the hall northwards. The crossings lie between them.
const ROWS: [(f32, f32); 4] = [(-1.0, -13.0), (-17.6, -29.6), (-34.2, -46.2), (-50.8, -62.8)];
/// The bridge one can walk on goes over the second crossing, from ladder to ladder.
const BRIDGE: f32 = -31.9;
const BRIDGE_HALF: (f32, f32) = (10.9, 0.9);
/// Where its railing is open, once on either side.
const GAP: f32 = 10.35;
/// The wall of the five drawers, and the middle of the court behind it.
const NORTH: f32 = -78.8;
const COURT: Vec3 = Vec3::new(0.0, 0.0, NORTH - court::PASS_LONG + 0.2);

/// Where the light comes from that falls through the slits.
const LIGHT: Vec3 = Vec3::new(0.21, 1.0, 0.26);
/// Where it reaches the floor: middle and halves of every patch. The slits are cut to fit.
const BEAMS: [[f32; 4]; 23] = [
    [3.4, 6.6, 0.8, 1.6], [-4.9, 9.2, 0.8, 1.1], [8.6, 15.5, 0.8, 1.6], [-8.8, 20.5, 0.9, 1.6], [0.6, 27.5, 0.9, 1.1],
    [-0.9, -7.6, 0.75, 1.1], [-1.3, -21.4, 0.75, 1.6], [-0.4, -26.8, 0.5, 1.1], [-1.1, -38.4, 0.75, 1.1], [-0.6, -43.4, 0.75, 1.6], [-1.2, -56.4, 0.8, 1.6],
    [-9.3, -5.4, 0.75, 1.1], [-8.9, -11.0, 0.5, 1.1], [-9.4, -24.6, 0.75, 1.6], [-9.0, -39.8, 0.75, 1.1], [-9.5, -53.6, 0.75, 1.6],
    [7.4, -4.4, 0.6, 1.1], [7.0, -20.6, 0.75, 1.1], [7.4, -27.0, 0.6, 1.6], [7.1, -42.6, 0.75, 1.6], [7.3, -58.6, 0.75, 1.1],
    [0.0, -70.6, 1.9, 1.9], [-8.2, -67.0, 0.8, 1.1],
];

/// Height of the floor at a place measured from [`AT`]. Where two lie one above the other, the one nearer
/// to the feet counts.
pub fn floor(l: Vec3) -> f32 {
    let x = l.x.abs();
    if l.z < NORTH {
        return court::floor(l - COURT);
    }
    let (foot, head) = hall::STAIR;
    if l.z > head {
        if x < hall::LANDING { hall::TOP } else { 0.0 }
    } else if l.z > foot {
        if x < hall::WIDE { hall::TOP * (l.z - foot) / (head - foot) } else { 0.0 }
    } else if l.y > shelves::BRIDGE - 0.75 && x < BRIDGE_HALF.0 && (l.z - BRIDGE).abs() < BRIDGE_HALF.1 {
        shelves::BRIDGE
    } else {
        0.0
    }
}

/// The air at a place measured from [`AT`]: cold, and so much of it that the far end of a street is pale.
pub fn env(eye: Vec3, _air: &Air) -> Env {
    let e = AT + eye;
    // In the court one sees from wall to wall, so there is less in the way.
    let court = smoothstep(NORTH + 1.0, NORTH - 7.0, eye.z);
    Env {
        indoor: true,
        ambient: Vec3::new(0.108, 0.148, 0.208) * lerp(1.0, 1.12, court),
        fog_density: lerp(0.0110, 0.0055, court),
        fog_falloff: 0.0,
        fog_color: Vec3::new(0.118, 0.170, 0.212),
        key: LIGHT.normalize(),
        key_color: Vec3::new(0.80, 0.95, 1.12) * 3.4,
        // The ceiling is real, and so are the slits in it: the light may come from anywhere above.
        window: Vec4::new(e.x, 4000.0, e.z, 1.0e5),
        shafts: lerp(1.7, 2.8, court),
        ..Env::default()
    }
}

// ---------------------------------------------------------------- What can change

/// Everything down here that can move or go out. A stretch keeps one of these, changes it as it likes, and
/// hands it to [`draw`].
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct State {
    /// How far out each of the five great drawers is, 0 to 1.
    pub drawers: [f32; 5],
    /// The lattice in the doorway to the court: 0 open, 1 shut. See [`bar`].
    pub gate: f32,
    /// The shutter over the counter: 0 up, 1 down.
    pub shutter: f32,
    /// How far the closing bell swings, in radians.
    pub bell: f32,
    /// Where the two ladders stand on their rails: 0 where somebody left them, 1 at the bridge.
    pub ladders: [f32; 2],
    /// Closing time: how many banks of lamps are out, from 0 to [`BANKS`].
    pub dark: f32,
}

/// The lamps go out in this order, bank by bank from the court to the gate. Each number is the southern end
/// of one. The lamp over the oath belongs to none of them: always leave one on.
const BANK_ENDS: [f32; 12] = [-85.0, -64.0, -57.0, -48.5, -40.0, -31.9, -23.0, -15.3, -7.0, 5.5, 17.0, 99.0];
pub const BANKS: usize = BANK_ENDS.len();

/// Which bank a lamp belongs to that hangs at a place measured from [`AT`].
pub fn bank(l: Vec3) -> Option<usize> {
    (l.z > COURT.z + court::BACK).then(|| BANK_ENDS.iter().position(|end| l.z < *end).unwrap_or(BANKS - 1))
}

/// How brightly a lamp there burns when so many banks are out. Each flares up once before it goes.
pub fn burns(l: Vec3, dark: f32) -> f32 {
    let Some(n) = bank(l) else { return 1.0 };
    // Not all of a bank in the same instant.
    let t = (dark - n as f32 - 0.16 * hash01((l.x * 3.0) as i32, (l.z * 3.0) as i32, 5)) / 0.55;
    if t <= 0.0 {
        1.0
    } else if t >= 1.0 {
        0.0
    } else {
        (1.0 - t) * (0.62 + 0.38 * (t * 21.0).cos()) + 0.35 * (-((t - 0.72) * 14.0).powi(2)).exp()
    }
}

/// The piece called `name` when it has gone `k` of its way, and which model that is.
fn piece(w: &World, name: &str, k: f32) -> (u16, Inst) {
    let k = saturate(k);
    let i = match name {
        "court gate" => Inst::new(AT + v(0.0, lerp(cross::DOOR_HIGH + 0.35, 0.0, k), NORTH - 0.55), 0.0, 1.0),
        "shutter" => Inst::new(AT + COURT + v(0.0, court::COUNTER.3 + court::LIFT * (1.0 - k), (court::COUNTER.1 + court::COUNTER.2) * 0.5), 0.0, 1.0),
        "ladder 1" => Inst::new(AT + v(-FACE + 0.20, 0.0, lerp(-21.4, BRIDGE + 1.32, k)), PI * 0.5, 1.0),
        "ladder 2" => Inst::new(AT + v(FACE - 0.20, 0.0, lerp(-42.6, BRIDGE - 1.32, k)), -PI * 0.5, 1.0),
        _ => {
            let n = (name.as_bytes()[name.len() - 1] - b'1') as usize;
            let (at, yaw) = cross::rest(n);
            Inst::new(AT + v(0.0, 0.0, NORTH) + at + turn(yaw) * Vec3::Z * cross::PULL * k, yaw, 1.0)
        }
    };
    (w.moving[name], i)
}

/// Puts everything that moves into the picture, and takes the light out of whatever has gone dark. The
/// lamps must already be in the list.
pub fn draw(w: &World, s: &State, list: &mut DrawList) {
    for (n, k) in ["drawer 1", "drawer 2", "drawer 3", "drawer 4", "drawer 5"].into_iter().zip(s.drawers) {
        list.props.push(piece(w, n, k));
    }
    if s.gate > 0.0 {
        list.props.push(piece(w, "court gate", s.gate));
    }
    list.props.push(piece(w, "shutter", s.shutter));
    for (n, k) in ["ladder 1", "ladder 2"].into_iter().zip(s.ladders) {
        list.props.push(piece(w, n, k));
    }
    list.props.push((w.moving["bell"], Inst::posed(AT + COURT + court::BELL, Quat::from_rotation_x(s.bell), 1.0)));
    if s.dark > 0.0 {
        let dial = v(0.0, 0.0, NORTH) + cross::DIAL;
        if burns(dial, s.dark) < 0.5 {
            list.props.push((w.moving["dial out"], Inst::new(AT + dial, 0.0, 1.0)));
        }
        for l in &mut list.lights {
            let k = burns(Vec3::from(l.pos) - AT, s.dark);
            l.color = l.color.map(|c| c * k);
        }
        for l in w.lamps.iter().filter(|l| super::zone(l.pos) == super::Zone::Archive) {
            let k = burns(l.pos - AT, s.dark);
            if k < 0.999 {
                // How soft a lamp's light is says how big its glass is.
                let size = l.size / SOFT;
                let name = match (size > 2.0, k > 0.04) {
                    (false, true) => "lamp low",
                    (false, false) => "lamp out",
                    (true, true) => "great lamp low",
                    (true, false) => "great lamp out",
                };
                list.props.push((w.moving[name], Inst::new(l.pos, 0.0, if size > 2.0 { 1.0 } else { size }).glow(k)));
            }
        }
    }
    motes(list);
}

/// The last word on the air at `eye`, measured from [`AT`]: how much of what lies north of there is out.
pub fn gloom(eye: Vec3, s: &State, e: &mut Env) {
    let here = bank(eye).map_or(0, |n| n) as f32;
    let k = 1.0 - 0.78 * smoothstep(0.0, 1.0, s.dark / (here + 1.0));
    e.ambient *= k;
    e.fog_color *= k * k;
    e.key_color *= lerp(0.62, 1.0, k);
}

/// Dust, wherever the light shows it.
fn motes(list: &mut DrawList) {
    let (eye, t) = (list.view.pos - AT, list.time);
    for [x, z, hx, hz] in BEAMS {
        let near = eye.distance(v(x + LIGHT.x * eye.y, eye.y, z + LIGHT.z * eye.y));
        if near > 26.0 {
            continue;
        }
        for i in 0..26 {
            let h = |k: i32| hash01((x * 10.0) as i32 + i, (z * 10.0) as i32 + k, 6);
            let y = ((h(0) - t * (0.004 + 0.006 * h(1))).rem_euclid(1.0)) * 7.5;
            let sway = 0.25 * (t * (0.15 + 0.2 * h(2)) + h(3) * 9.0).sin();
            let p = v(x + LIGHT.x * y + (h(4) * 2.0 - 1.0) * hx * 0.9 + sway * 0.4, y, z + LIGHT.z * y + (h(5) * 2.0 - 1.0) * hz * 0.9 + sway * 0.3);
            let k = smoothstep(26.0, 14.0, near) * smoothstep(0.0, 0.6, y) * (0.5 + 0.5 * (t * 0.7 + h(6) * 6.0).sin());
            list.particles.push(Particle { pos: (AT + p).into(), size: 0.010 + 0.012 * h(7), color: (v(0.80, 0.92, 1.05) * 0.55 * k).into(), kind: part::MOTE, seed: h(8), age: 0.5, ..Default::default() });
        }
    }
}

/// Shuts the way into the court for whoever walks, or opens it again. Nothing else in the walls of the world
/// ever changes, so remember to open it: it is open until somebody says otherwise.
pub fn bar(w: &mut World, shut: bool) {
    let c = xz(AT) + Vec2::new(0.0, NORTH - 0.55);
    if let Some(g) = w.walls.iter_mut().find(|q| q.c.distance(c) < 0.01) {
        (g.y0, g.y1) = if shut { (-1.0, cross::DOOR_HIGH) } else { NOWHERE };
    }
}
/// Heights at which nobody ever is.
const NOWHERE: (f32, f32) = (-900.0, -899.0);

/// The drawers in the wall behind the counter that lead up to the lamp he reads by, lowest first: the middle
/// of each front while it is shut. The model is `World::moving["court drawer"]`; it comes out along +Z, 2.6 m
/// at most, and its top is 0.43 m above that point.
pub fn steps_up() -> impl Iterator<Item = Vec3> {
    court::STEPS.into_iter().map(|(col, row)| AT + COURT + court::cell(col, row))
}

// ---------------------------------------------------------------- Building it

/// How the lamps burn: amber, and not far. How soft the light of a small one is.
const LAMP: (f32, Vec3) = (10.5, Vec3::new(1.0, 0.60, 0.22));
const SOFT: f32 = 0.70;

fn light(p: &mut Placer, at: Vec3, reach: f32, power: f32, size: f32) {
    p.lamp(AT + at, LAMP.0 * reach, LAMP.1 * power, LampKind::Always);
    p.w.lamps.last_mut().expect("just lit").size = SOFT * size;
}
/// A lamp on a bracket at `at`, which looks along `yaw`.
fn bracket(p: &mut Placer, m: u16, at: Vec3, yaw: f32, power: f32) {
    put(p, m, at, yaw);
    light(p, at + turn(yaw) * shelves::BULB, 1.0, power, 1.0);
}
fn put(p: &mut Placer, m: u16, at: Vec3, yaw: f32) {
    p.lib.place(m, Inst::new(AT + at, yaw, 1.0));
}
/// Something solid between these x, z and heights.
fn block(p: &mut Placer, x: (f32, f32), z: (f32, f32), y: (f32, f32)) {
    let (c, h) = (Vec2::new(x.0 + x.1, z.0 + z.1) * 0.5, Vec2::new((x.1 - x.0).abs(), (z.1 - z.0).abs()) * 0.5);
    p.wall(xz(AT) + c, h, 0.0, y.0, y.1);
}
/// Something solid with a front of its own: half its width and half its depth.
fn solid(p: &mut Placer, at: Vec3, half: Vec2, yaw: f32, high: f32) {
    p.wall(xz(AT + at), half, yaw, at.y - 1.0, at.y + high);
}

pub(crate) fn build(p: &mut Placer) {
    let lamp = p.model("archive lamp", shelves::lamp(), 420.0);
    arrive(p, lamp);
    streets(p, lamp);
    drawers(p, lamp);
    round_court(p, lamp);
    shell(p);
    movers(p);
    spots(p);
}

/// The gate, the stair, and the hall with its counter.
fn arrive(p: &mut Placer, lamp: u16) {
    let tile = p.model("archive floor", shelves::slabs(WALL, 7.0, false, 9), 420.0);
    for i in 0..5 {
        for s in [-1.0f32, 1.0] {
            put(p, tile, v(s * WALL * 0.5, 0.0, 30.5 - 7.0 * i as f32), if i % 2 == 0 { 0.0 } else { PI });
        }
    }
    let m = p.model("archive stair", hall::stair(), 420.0);
    put(p, m, Vec3::ZERO, 0.0);
    let m = p.model("archive gate", dusk(hall::gate(WALL, HIGH), 13.0, 22.0, 0.60), 420.0);
    put(p, m, Vec3::ZERO, 0.0);
    let arches = [1u64, 2, 3].map(|k| p.model("archive arch", hall::arch(k, HIGH), 420.0));
    for i in 0..5 {
        for s in [-1.0f32, 1.0] {
            put(p, arches[(i + (s > 0.0) as usize) % 3], v(s * WALL, 0.0, hall::ARCH * (i as f32 + 0.5)), -s * PI * 0.5);
        }
    }
    for s in [-1.0f32, 1.0] {
        for i in 1..5 {
            bracket(p, lamp, v(s * (WALL - 0.24), 4.6, hall::ARCH * i as f32), -s * PI * 0.5, 14.0);
        }
        block(p, (s * WALL, s * (WALL + 1.0)), (hall::SOUTH, -1.0), (-1.0, 20.0));
    }
    block(p, (-WALL, WALL), (hall::SOUTH, hall::SOUTH + 1.0), (-1.0, 20.0));
    // The railings of the landing.
    let (l, w, (foot, head), top) = (hall::LANDING, hall::WIDE, hall::STAIR, hall::TOP);
    let long = hall::SOUTH - head - 0.3;
    let side = p.model("archive balustrade", hall::balustrade(long), 420.0);
    let front = p.model("archive balustrade", hall::balustrade(l - w - 0.45), 420.0);
    let post = p.model("archive newel", hall::standing(), 420.0);
    for s in [-1.0f32, 1.0] {
        put(p, side, v(s * (l - 0.15), top, head + 0.3 + long * 0.5), PI * 0.5);
        block(p, (s * (l - 0.32), s * l), (head, hall::SOUTH), (top, top + 1.0));
        put(p, front, v(s * (l + w + 0.45) * 0.5, top, head + 0.10), 0.0);
        block(p, (s * w, s * l), (head - 0.1, head + 0.3), (top, top + 1.0));
        block(p, (s * w, s * (w + 0.42)), (head - 0.4, head + 0.6), (top, top + 1.6));
        // Under the landing there is nothing but stone.
        block(p, (0.0, s * l), (head, hall::SOUTH), (-1.0, top - 0.1));
        // The cheeks of the stair rise with it.
        for i in 0..7 {
            let (a, e) = (lerp(foot, head, i as f32 / 7.0), lerp(foot, head, (i + 1) as f32 / 7.0));
            block(p, (s * w, s * (w + 0.42)), (a, e), (-1.0, floor(v(0.0, 0.0, e)) + 0.9));
        }
        block(p, (s * (w - 0.28), s * (w + 0.68)), (foot - 0.93, foot + 0.03), (-1.0, 1.7));
        for (z, y) in [(foot - 0.45, 0.0), (head + 0.1, top)] {
            let at = v(s * (w + 0.20), y + 1.65 + 0.75, z);
            put(p, post, at, PI * 0.5);
            light(p, at, 1.0, 13.0, 1.0);
        }
    }
    // The counter, the board over it, and a queue of nobody.
    let (at, half) = hall::BOOTH;
    let m = p.model("archive counter", hall::booth(), 420.0);
    put(p, m, at, 0.8);
    p.post(AT + at, half, 3.2);
    light(p, at + v(0.0, 2.84, 0.0), 1.2, 21.0, 1.5);
    let m = p.model("archive board", hall::board(16.0), 420.0);
    put(p, m, v(at.x, 6.1, at.z - 1.2), 0.0);
    let line = [v(-3.2, 0.0, 8.4), v(-5.4, 0.0, 8.6), v(-7.6, 0.0, 8.6), v(-9.8, 0.0, 8.4)];
    let m = p.model("archive ropes", hall::ropes(&line), 160.0);
    put(p, m, Vec3::ZERO, 0.0);
    for w in line.windows(2) {
        let (c, d) = ((w[0] + w[1]) * 0.5, w[1] - w[0]);
        solid(p, c, Vec2::new(d.length() * 0.5 + 0.12, 0.12), (-d.z).atan2(d.x), 0.95);
    }
    // Where people wait. Somebody left a hat.
    for (hat, x, z, yaw) in [(false, 5.4f32, 4.6f32, -PI * 0.5), (true, 7.3, 4.9, -PI * 0.5), (false, 9.2, 4.5, -PI * 0.5)] {
        let m = p.model("archive bench", hall::bench(hat), 200.0);
        put(p, m, v(x, 0.0, z), yaw);
        solid(p, v(x, 0.0, z), Vec2::new(1.7, 0.42), yaw, 1.0);
    }
    let m = p.model("archive kept", hall::kept(), 200.0);
    let at = v(WALL - 0.95, 0.0, hall::ARCH);
    put(p, m, at, -PI * 0.5);
    solid(p, at, Vec2::new(0.85, 0.55), -PI * 0.5, 2.0);
    let m = p.model("archive plant", hall::plant(11.0), 300.0);
    let at = v(-WALL + 0.25, 0.0, hall::ARCH * 3.0 + 1.6);
    put(p, m, at, PI * 0.5);
    p.post(AT + at + v(0.45, 0.0, 0.0), 0.40, 1.0);
}

/// Three streets between four rows of shelves, with their crossings, lamps, bridges and whatever stands about.
fn streets(p: &mut Placer, lamp: u16) {
    let kinds = [Kind::Holes, Kind::Cards, Kind::Holes, Kind::Ledgers, Kind::Doors, Kind::Holes];
    let bays: Vec<u16> = (0..9).map(|i| p.lib.add(shelves::bay(kinds[i % kinds.len()], 11 + i as u64))).collect();
    let ends = ["PROMISES", "BY TOMORROW"].map(|s| p.lib.add(shelves::row_end(s, 7)));
    let gaps = ["OATHS", "NEVER AGAIN"].map(|s| p.model("archive recess", dusk(shelves::recess(s), 5.2, 14.0, shelves::GLOOM), 420.0));
    let mut r = Rng::new(1873);
    let mut last = 0;
    let mut next = |r: &mut Rng| {
        // Never the same twice running.
        last = (last + 1 + r.below(bays.len() - 1)) % bays.len();
        bays[last]
    };
    let core = p.model("archive row", core(), 420.0);
    for (south, north) in ROWS {
        let n = ((south - north) / shelves::BAY).round() as i32;
        for s in [-1.0f32, 1.0] {
            for i in 0..n {
                let z = south - shelves::BAY * (i as f32 + 0.5);
                for (x, yaw) in [(s * (ROW_AT - 1.05), -s * PI * 0.5), (s * (ROW_AT + 1.05), s * PI * 0.5), (s * FACE, -s * PI * 0.5)] {
                    let m = next(&mut r);
                    p.lib.place(m, Inst::new(AT + v(x, 0.0, z), yaw, 1.0).tint(r.range(0.95, 1.05)));
                }
                put(p, core, v(s * ROW_AT, 0.0, z), 0.0);
            }
            for (z, yaw) in [(south + shelves::CAP, 0.0), (north - shelves::CAP, PI)] {
                put(p, ends[(s > 0.0) as usize], v(s * ROW_AT, 0.0, z), yaw);
                bracket(p, lamp, v(s * ROW_AT, 3.62, z), yaw, 19.0);
            }
            block(p, (s * MIDDLE, s * ROW), (south + 0.2, north - 0.2), (-1.0, shelves::HIGH));
        }
    }
    for s in [-1.0f32, 1.0] {
        block(p, (s * (FACE - shelves::SILL), s * (WALL + 1.0)), (-0.8, ROWS[3].1 - 0.1), (-1.0, 20.0));
        for w in ROWS.windows(2) {
            let z = (w[0].1 + w[1].0) * 0.5;
            put(p, gaps[(s > 0.0) as usize], v(s * FACE, 0.0, z), -s * PI * 0.5);
            bracket(p, lamp, v(s * (FACE + 0.22), 3.62, z), -s * PI * 0.5, 17.0);
        }
        // Where the outer rows begin and end one looks at the side of a shelf.
        for (z, yaw) in [(ROWS[0].0, 0.0), (ROWS[3].1, PI)] {
            let m = p.model("archive jamb", dusk(shelves::jamb(), 5.2, 14.0, shelves::GLOOM), 420.0);
            put(p, m, v(s * (WALL - 0.65), 0.0, z), yaw);
        }
    }
    // The floor, street by street.
    let long = ROWS[0].0 - ROWS[3].1;
    let n = (long / 6.18).round() as i32;
    let d = long / n as f32;
    let wide = p.model("archive floor", shelves::slabs(MIDDLE * 2.0, d, false, 3), 420.0);
    let side = p.model("archive floor", shelves::slabs(FACE - ROW, d, true, 4), 420.0);
    for i in 0..n {
        let z = ROWS[0].0 - d * (i as f32 + 0.5);
        put(p, wide, v(0.0, 0.0, z), 0.0);
        for s in [-1.0f32, 1.0] {
            put(p, side, v(s * (FACE + ROW) * 0.5, 0.0, z), if i % 2 == 0 { 0.0 } else { PI });
        }
    }
    let gap = p.model("archive floor", shelves::slabs(ROW - MIDDLE, 4.6, false, 5), 420.0);
    for w in ROWS.windows(2) {
        for s in [-1.0f32, 1.0] {
            put(p, gap, v(s * ROW_AT, 0.0, (w[0].1 + w[1].0) * 0.5), 0.0);
        }
    }
    // The bridge from ladder to ladder, on four beams that rest on the rows. The others only join.
    let (half, w) = BRIDGE_HALF;
    let m = p.model("archive bridge", shelves::bridge(half * 2.0, w * 2.0, &[(-half, -5.6), (-3.4, 3.4), (5.6, half)], &[(-GAP, true), (GAP, false)], ["QUIET PLEASE", "WAY OUT"]), 420.0);
    put(p, m, v(0.0, shelves::BRIDGE, BRIDGE), 0.0);
    let m = p.model("archive trestle", shelves::trestle(4.6), 420.0);
    for x in [-5.5f32, -3.5, 3.5, 5.5] {
        put(p, m, v(x, shelves::BRIDGE - 0.08, BRIDGE), 0.0);
    }
    for s in [-1.0f32, 1.0] {
        let z = BRIDGE + s * (w - 0.02);
        // The railing, with a gap where the ladder arrives.
        block(p, (s * (0.62 - GAP), s * half), (z - 0.06, z + 0.06), (shelves::BRIDGE, shelves::BRIDGE + 1.1));
        let rail = p.model("archive rail", shelves::rail(17.0), 420.0);
        put(p, rail, v(-s * (FACE - 0.18), 0.0, BRIDGE + s * 6.2), s * PI * 0.5);
    }
    let small = p.model("archive small bridge", shelves::bridge(MIDDLE * 2.0 + 0.3, 1.2, &[(-3.35, 3.35)], &[], ["", ""]), 420.0);
    let narrow = p.model("archive small bridge", shelves::bridge(FACE - ROW + 0.5, 1.1, &[(-2.8, 2.8)], &[], ["", ""]), 420.0);
    for (x, y, z) in [(0.0f32, 10.2f32, -8.4f32), (0.0, 12.4, -23.4), (0.0, 9.8, -41.6), (0.0, 11.8, -57.0)] {
        put(p, small, v(x, y, z), 0.0);
    }
    for (s, y, z) in [(-1.0f32, 9.6f32, -6.0f32), (-1.0, 11.4, -25.2), (-1.0, 9.0, -44.0), (-1.0, 12.2, -56.5), (1.0, 11.0, -9.4), (1.0, 9.4, -21.0), (1.0, 12.0, -39.0), (1.0, 9.8, -54.2)] {
        put(p, narrow, v(s * (FACE + ROW) * 0.5, y, z), 0.0);
    }
    // What stands about: enough to hide behind, and never so much that one cannot get past.
    let ladder = p.model("archive ladder", shelves::ladder(4.15, 1.05), 300.0);
    for (x, z, s) in [(MIDDLE + 0.25, -4.0f32, 1.0f32), (-MIDDLE - 0.25, -25.0, -1.0), (ROW - 0.25, -7.0, -1.0), (-ROW + 0.25, -42.0, 1.0), (MIDDLE + 0.25, -44.5, 1.0), (-FACE, -58.0, -1.0), (FACE, -24.0, 1.0)] {
        put(p, ladder, v(x - s * 0.20, 0.0, z), -s * PI * 0.5);
        p.post(AT + v(x - s * 1.05, 0.0, z), 0.34, 2.4);
    }
    let carts = [3u64, 8].map(|k| p.model("archive trolley", shelves::trolley(k), 260.0));
    for (i, (x, z, yaw)) in [(-6.75f32, -9.6f32, 1.5f32), (-9.6, -37.4, 1.7), (6.9, -23.2, 1.62), (9.7, -43.6, 1.48), (2.35, -36.0, 1.60), (-2.3, -60.6, 1.52)].into_iter().enumerate() {
        put(p, carts[i % 2], v(x, 0.0, z), yaw);
        solid(p, v(x, 0.0, z), Vec2::new(0.78, 0.44), yaw, 1.45);
    }
    let towers = [(5u64, 2.3f32), (6, 1.7), (9, 2.9)].map(|(k, h)| (p.model("archive tower", shelves::tower(k, h), 260.0), h));
    for (i, (x, z)) in [(2.55f32, -10.6f32), (-10.0, -20.4), (-6.5, -28.0), (-10.1, -54.6), (10.1, -26.6), (6.45, -57.0), (-2.6, -45.4), (10.0, -61.4)].into_iter().enumerate() {
        let (m, h) = towers[i % 3];
        put(p, m, v(x, 0.0, z), z);
        p.post(AT + v(x, 0.0, z), 0.46, h);
        if i % 2 == 0 {
            put(p, towers[1].0, v(x - x.signum() * 0.16, 0.0, z - 0.84), z * 1.7);
            p.post(AT + v(x - x.signum() * 0.16, 0.0, z - 0.84), 0.46, 1.7);
        }
    }
    let crates = [4u64, 7].map(|k| p.model("archive boxes", shelves::boxes(k), 260.0));
    for (i, (x, z, yaw)) in [(9.9f32, -5.6f32, -1.6f32), (-9.9, -26.0, 1.55), (6.7, -37.0, 1.6), (-6.7, -42.8, 1.5), (2.45, -52.6, -1.55)].into_iter().enumerate() {
        put(p, crates[i % 2], v(x, 0.0, z), yaw);
        solid(p, v(x, 0.0, z), Vec2::new(0.88, 0.42), yaw, 1.85);
    }
}

/// The cross with the wall of the five drawers.
fn drawers(p: &mut Placer, lamp: u16) {
    let deep = ROWS[3].1 - NORTH;
    let tile = p.model("archive floor", shelves::slabs(WALL, deep * 0.5, false, 6), 420.0);
    for (i, (x, z)) in [(-1.0f32, 0.25f32), (1.0, 0.25), (-1.0, 0.75), (1.0, 0.75)].into_iter().enumerate() {
        put(p, tile, v(x * WALL * 0.5, 0.0, ROWS[3].1 - deep * z), if i % 3 == 0 { 0.0 } else { PI });
    }
    let foot = v(0.0, 0.0, NORTH);
    let m = p.model("archive drawers", dusk(cross::wall(HIGH), 8.0, 20.0, 0.60), 420.0);
    put(p, m, foot, 0.0);
    let mid = v(0.0, 0.0, -70.6);
    let ends: Vec<Vec3> = [0usize, 1, 3, 4].map(|i| { let (at, yaw) = cross::places()[i]; foot + at + turn(yaw) * Vec3::Z * 1.95 - mid }).to_vec();
    let m = p.model("archive rays", cross::rays(&ends), 420.0);
    put(p, m, mid, 0.0);
    for (i, (at, yaw)) in cross::places().into_iter().enumerate() {
        if i != 2 {
            bracket(p, lamp, foot + at + Vec3::Y * 3.44 + turn(yaw) * Vec3::Z * 0.57, yaw, 16.0);
            // The house of a drawer, and the tongue it comes out on, on which nobody can climb.
            let (half, out) = cross::HOUSE;
            solid(p, foot + at + turn(yaw) * Vec3::Z * (out + 0.14) * 0.5, Vec2::new(half + 0.14, (out + 0.14) * 0.5), yaw, 4.4);
            solid(p, foot + at + turn(yaw) * Vec3::Z * 1.20, Vec2::new(1.32, 0.76), yaw, 2.8);
        }
    }
    let (door, bend, wing) = (cross::DOOR, cross::BEND, cross::WING);
    for s in [-1.0f32, 1.0] {
        bracket(p, lamp, foot + v(s * (door + 0.42), 4.75, 0.30), 0.0, 16.0);
        block(p, (s * door, s * (bend + 0.4)), (NORTH, NORTH - 1.0), (-1.0, 20.0));
        block(p, (s * (door - 0.02), s * (door + 0.92)), (NORTH, NORTH + 0.42), (-1.0, 8.0));
        let (a, e) = (Vec2::new(bend, 0.0), wing);
        let (c, d) = ((a + e) * 0.5, e - a);
        let yaw = s * (-d.y).atan2(d.x);
        solid(p, foot + v(s * c.x, 0.0, c.y) - turn(yaw) * Vec3::Z * 0.5, Vec2::new(d.length() * 0.5 + 0.3, 0.5), yaw, 20.0);
        block(p, (s * WALL, s * (WALL + 1.0)), (ROWS[3].1, NORTH), (-1.0, 20.0));
        let m = p.model("archive table", cross::table(if s > 0.0 { 5 } else { 6 }), 260.0);
        put(p, m, v(s * 6.6, 0.0, -67.4), s * 0.10);
        solid(p, v(s * 6.6, 0.0, -67.4), Vec2::new(1.5, 0.68), s * 0.10, 1.05);
        let m = p.model("archive arch", hall::arch(if s > 0.0 { 4 } else { 5 }, 19.0), 420.0);
        let z = -67.8;
        put(p, m, v(s * (WALL - 0.01), 0.0, z), -s * PI * 0.5);
        bracket(p, lamp, v(s * (WALL - 0.24), 4.6, z + hall::ARCH * 0.5 - 0.21), -s * PI * 0.5, 9.0);
    }
    // Only there when somebody shuts it, see `bar`.
    p.wall(xz(AT) + Vec2::new(0.0, NORTH - 0.55), Vec2::new(door + 0.1, 0.2), 0.0, NOWHERE.0, NOWHERE.1);
}

/// The court of the Registrar, and the room behind his counter.
fn round_court(p: &mut Placer, lamp: u16) {
    for (name, m) in [("archive court", court::ground()), ("archive court", court::tiers(-1.0)), ("archive court", court::tiers(1.0)), ("archive court", court::mouth()), ("archive court", court::back()), ("archive high counter", court::counter())] {
        let m = p.model(name, m, 420.0);
        put(p, m, COURT, 0.0);
    }
    let way = court::PASS_LONG - 13.6;
    let m = p.model("archive floor", shelves::slabs(court::PASS * 2.0, way, false, 8), 420.0);
    put(p, m, COURT + v(0.0, 0.0, 13.6 + way * 0.5), 0.0);
    // The hole in the dome lies where the light has to come in to fall on the middle of the floor.
    let hole = (0..40).map(|i| LIGHT * (12.0 + 0.3 * i as f32)).min_by(|a, b| (court::over(*a)).abs().total_cmp(&court::over(*b).abs())).expect("forty of them");
    let [m, sky] = court::cupola(hole, 2.5);
    let m = p.model("archive dome", m, 420.0);
    put(p, m, COURT, 0.0);
    let m = p.shell("archive daylight", sky, 420.0);
    put(p, m, COURT, 0.0);
    for at in court::lamps() {
        let m = p.model("archive great lamp", court::great_lamp(court::over(at)), 420.0);
        put(p, m, COURT + at, 0.0);
        light(p, COURT + at, 1.85, 30.0, court::GREAT);
    }
    // One over the desk with the oath. It is the one that stays on.
    bracket(p, lamp, COURT + v(0.0, 2.95, court::NICHE.2 + 0.10), 0.0, 7.0);
    bracket(p, lamp, COURT + court::reading_lamp(), 0.0, 12.0);
    let m = p.model("archive bell frame", court::bell_frame(), 420.0);
    put(p, m, COURT + court::BELL, 0.0);
    for a in [-0.15f32, 0.15] {
        bracket(p, lamp, COURT + court::ring(a, court::RINGS[2] - 0.10, 8.9), a + PI, 26.0);
    }
    for s in [-1.0f32, 1.0] {
        bracket(p, lamp, COURT + v(s * court::PASS, 3.15, 19.0), -s * PI * 0.5, 6.0);
    }
    let m = p.model("archive desk", court::desk(), 260.0);
    put(p, m, COURT + v(0.0, 0.0, court::DESK), 0.0);
    for (c, half, yaw, y0, y1) in court::solid() {
        p.wall(xz(AT + COURT) + c, half, yaw, y0, y1);
    }
}

/// The carpet, the outer walls over the shelves, and the ceiling with its slits.
fn shell(p: &mut Placer) {
    let (foot, head) = hall::STAIR;
    let y = 0.014;
    let mut line = vec![v(0.0, hall::TOP + y, hall::SOUTH - 0.6), v(0.0, hall::TOP + y, head)];
    for i in (0..35).rev() {
        let (z, h) = (foot + (head - foot) * i as f32 / 35.0 - 0.012, hall::TOP * (i + 1) as f32 / 35.0);
        line.extend([v(0.0, h + y, z), v(0.0, h + y - hall::TOP / 35.0, z)]);
    }
    line.push(v(0.0, y, COURT.z + 2.45));
    let m = p.model("archive carpet", shelves::carpet(&line), 420.0);
    put(p, m, Vec3::ZERO, 0.0);
    let m = p.model("archive carpet", shelves::carpet(&[v(0.0, y, -2.45), v(0.0, y, court::COUNTER.1 + 0.5)]), 420.0);
    put(p, m, COURT, 0.0);
    let m = p.model("archive words", shelves::woven(&["MIND YOUR", "WORDS"], 0.235), 120.0);
    put(p, m, v(0.0, hall::TOP + 0.024, 26.15), 0.0);
    let m = p.model("archive wall", dusk(shelves::outer_wall(-NORTH, 19.0), 6.0, 17.0, 0.6), 420.0);
    for s in [-1.0f32, 1.0] {
        put(p, m, v(s * WALL, 0.0, NORTH * 0.5), -s * PI * 0.5);
    }
    let n = 14;
    let zs: Vec<f32> = (0..=n).map(|i| lerp(hall::SOUTH, NORTH, i as f32 / n as f32)).collect();
    let [m, sky] = shelves::ceiling(WALL + 0.6, 18.0, 6.5, &zs, &|q| BEAMS.iter().any(|[x, z, hx, hz]| {
        let on = q - LIGHT * q.y;
        (on.x - x).abs() < *hx && (on.z - z).abs() < *hz
    }));
    let m = p.model("archive ceiling", dusk(m, 17.0, 25.0, 0.70), 420.0);
    put(p, m, Vec3::ZERO, 0.0);
    let m = p.shell("archive daylight", sky, 420.0);
    put(p, m, Vec3::ZERO, 0.0);
}

/// What a double row is filled with behind its bays, and its lid.
fn core() -> Mesh {
    let mut b = Builder::new();
    let h = shelves::BAY * 0.5;
    b.with(lacquer(3));
    case(&mut b, v(-0.45, 0.0, -h), v(0.45, 14.9, h), "lrt");
    case(&mut b, v(-1.1, 14.9, -h), v(1.1, 15.0, h), "tu");
    b.finish()
}

fn movers(p: &mut Placer) {
    for (i, name) in ["drawer 1", "drawer 2", "drawer 3", "drawer 4", "drawer 5"].into_iter().enumerate() {
        p.moving(name, cross::great_drawer(i), 420.0);
    }
    p.moving("court gate", cross::lattice(), 420.0);
    p.moving("court drawer", court::shot_drawer(), 420.0);
    p.moving("shutter", court::shutter(), 420.0);
    p.moving("bell", court::bell(), 420.0);
    for name in ["ladder 1", "ladder 2"] {
        p.moving(name, shelves::ladder(shelves::BRIDGE + 0.25, 1.55), 420.0);
    }
    p.moving("dial out", cross::dark_dial(), 420.0);
    p.moving("lamp low", shelves::lamp_cover(true), 420.0);
    p.moving("lamp out", shelves::lamp_cover(false), 420.0);
    p.moving("great lamp low", court::great_cover(true), 420.0);
    p.moving("great lamp out", court::great_cover(false), 420.0);
}

fn spots(p: &mut Placer) {
    const N: f32 = 0.0;
    const S: f32 = PI;
    const E: f32 = -PI * 0.5;
    const W: f32 = PI * 0.5;
    let top = hall::TOP;
    let b = shelves::BRIDGE;
    let gallery = |a: f32, r: f32, y: f32| (COURT + court::ring(a, r, y), dir_yaw(-court::ring(a, 1.0, 0.0)));
    let [g1, g2, g3, g4] = [gallery(-1.55, 15.0, 3.0), gallery(1.55, 15.0, 3.0), gallery(-2.0, 18.4, 6.0), gallery(2.0, 18.4, 6.0)];
    let mut all = vec![
        ("archive in", v(0.0, top, 28.0), N),
        ("archive out", v(0.0, top, 32.4), S),
        ("archive hall", v(0.0, 0.0, 6.0), N),
        ("archive counter", hall::BOOTH.0 + v(1.86, 0.0, 1.81), 0.8),
        ("archive kept", v(WALL - 2.2, 0.0, hall::ARCH), E),
        ("archive aisle 1", v(-SIDE, 0.0, -4.0), N),
        ("archive aisle 2", v(0.0, 0.0, -4.0), N),
        ("archive aisle 3", v(SIDE, 0.0, -4.0), N),
        ("archive cross", v(0.0, 0.0, -66.8), N),
        ("archive court", COURT + v(0.0, 0.0, 12.6), N),
        ("registrar", COURT + v(0.0, 0.0, -11.4), S),
        ("archive bell", COURT + v(0.62, 6.0, 19.1), N),
        ("oath", COURT + v(0.0, 0.0, court::DESK + 1.15), N),
        // The one who should not be there, and the place from which one ought to see it.
        ("archive pale", v(-1.7, 0.0, BRIDGE), S),
        ("archive back", v(0.0, 0.0, BRIDGE + 25.0), N),
        ("archive ladder 1", v(-FACE + 2.2, 0.0, BRIDGE + 1.32), W),
        ("archive ladder 1 top", v(-10.2, b, BRIDGE + 0.1), E),
        ("archive ladder 2", v(FACE - 2.2, 0.0, BRIDGE - 1.32), E),
        ("archive ladder 2 top", v(10.2, b, BRIDGE - 0.1), W),
        ("archive gallery 1", g1.0, g1.1),
        ("archive gallery 2", g2.0, g2.1),
        ("archive gallery 3", g3.0, g3.1),
        ("archive gallery 4", g4.0, g4.1),
    ];
    // Before a drawer one stands where it cannot hit one.
    for (i, name) in ["drawer 1", "drawer 2", "drawer 3", "drawer 4", "drawer 5"].into_iter().enumerate() {
        let (at, yaw) = cross::places()[i];
        let at = if i == 2 { v(1.32, 0.0, 1.05) } else { at + turn(yaw) * Vec3::Z * 2.60 };
        all.push((name, v(0.0, 0.0, NORTH) + at, yaw));
    }
    // The Ushers walk to and fro, one or two in every street and two across.
    let far = |a: Vec3, b: Vec3| dir_yaw(b - a);
    let walks: [(&str, &str, Vec3, Vec3); 8] = [
        ("usher 1", "usher 1 to", v(-8.0, 0.0, -14.6), v(-8.0, 0.0, -31.0)),
        ("usher 2", "usher 2 to", v(-8.4, 0.0, -60.0), v(-8.2, 0.0, -34.6)),
        ("usher 3", "usher 3 to", v(-1.6, 0.0, -13.6), v(-1.4, 0.0, -44.0)),
        ("usher 4", "usher 4 to", v(1.5, 0.0, -61.0), v(1.3, 0.0, -18.0)),
        ("usher 5", "usher 5 to", v(8.4, 0.0, -8.0), v(8.6, 0.0, -30.0)),
        ("usher 6", "usher 6 to", v(8.2, 0.0, -34.0), v(8.2, 0.0, -60.4)),
        ("usher 7", "usher 7 to", v(-8.8, 0.0, -15.3), v(8.8, 0.0, -15.3)),
        ("usher 8", "usher 8 to", v(8.8, 0.0, -48.5), v(-8.8, 0.0, -48.5)),
    ];
    for (name, to, a, e) in walks {
        all.push((name, a, far(a, e)));
        all.push((to, e, far(e, a)));
    }
    for (name, pos, yaw) in all {
        p.w.spots.insert(name, Spot { pos: AT + pos, yaw });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Library;
    use std::collections::{HashMap, HashSet, VecDeque};

    fn place() -> (World, Library) {
        let mut lib = Library::default();
        (World::only(super::super::Zone::Archive, &mut lib), lib)
    }

    /// Everywhere one can get to on foot from a place, in steps of 40 cm.
    fn reach(w: &World, from: Vec3) -> HashSet<(i32, i32, i32)> {
        let d = 0.4;
        let key = |p: Vec3| ((p.x / d).round() as i32, (p.y / 1.5).round() as i32, (p.z / d).round() as i32);
        let mut seen: HashMap<(i32, i32, i32), Vec3> = HashMap::new();
        let mut open = VecDeque::from([from]);
        seen.insert(key(from), from);
        while let Some(p) = open.pop_front() {
            for (x, z) in [(d, 0.0), (-d, 0.0), (0.0, d), (0.0, -d)] {
                let q = v(((p.x + x) / d).round() * d, p.y, ((p.z + z) / d).round() * d);
                let q = q.with_y(w.floor(q + Vec3::Y * 0.4));
                if (q.y - p.y).abs() > 0.65 || w.push_out(q, 0.38).distance(q) > 0.02 || seen.contains_key(&key(q)) {
                    continue;
                }
                seen.insert(key(q), q);
                open.push_back(q);
            }
        }
        seen.into_keys().collect()
    }

    #[test]
    fn every_spot_can_be_walked_to() {
        let (w, _) = place();
        for (name, s) in &w.spots {
            let moved = (w.push_out(s.pos, 0.38) - s.pos).length();
            assert!(moved < 0.02, "{name} is inside of something: {moved}");
            let f = w.floor(s.pos + Vec3::Y * 0.4);
            assert!((f - s.pos.y).abs() < 0.05, "{name} floats: the floor is at {f}, not at {}", s.pos.y);
        }
        let all = reach(&w, w.spot("archive in").pos);
        let bridge = reach(&w, w.spot("archive ladder 1 top").pos);
        let near = |all: &HashSet<(i32, i32, i32)>, p: Vec3| {
            let k = ((p.x / 0.4).round() as i32, (p.y / 1.5).round() as i32, (p.z / 0.4).round() as i32);
            (-2..=2).any(|x| (-2..=2).any(|z| all.contains(&(k.0 + x, k.1, k.2 + z))))
        };
        for (name, s) in &w.spots {
            // On the bridge one only gets by ladder.
            let to = if name.ends_with("top") { &bridge } else { &all };
            assert!(near(to, s.pos), "nobody can walk to {name}");
        }
        println!("{} places to stand, {} on the bridge", all.len(), bridge.len());
    }

    #[test]
    fn it_can_be_drawn() {
        let (w, lib) = place();
        let tris = |m: &crate::scene::Model| m.lods[0].0.solid.tris();
        let all: usize = lib.statics.iter().map(|(m, _)| tris(&lib.models[*m as usize])).sum();
        let mut by: HashMap<&str, (usize, usize)> = HashMap::new();
        for (m, _) in &lib.statics {
            let m = &lib.models[*m as usize];
            let e = by.entry(m.name).or_default();
            *e = (e.0 + 1, e.1 + tris(m));
        }
        let mut by: Vec<_> = by.into_iter().collect();
        by.sort_by_key(|e| std::cmp::Reverse(e.1 .1));
        by.iter().for_each(|(name, (n, t))| println!("{name:24} {n:4} placed {t:8} triangles"));
        println!("{all} triangles in {} pieces, {} lamps", lib.statics.len(), w.lamps.len());
        assert!(all < 900_000, "{all} triangles");
        let most = w.spots.values().map(|s| (w.lamps.iter().filter(|l| l.pos.distance(s.pos) < l.radius + 12.0).count(), s.pos - AT)).max_by_key(|m| m.0).expect("spots");
        println!("at most {} lamps near one place, at {}", most.0, most.1);
        assert!(most.0 <= 40, "{} lamps near {}", most.0, most.1);
        for m in &lib.models {
            let bad = m.lods.iter().flat_map(|l| &l.0.solid.verts).filter(|v| !v.pos.iter().all(|x| x.is_finite())).count();
            assert_eq!(bad, 0, "{} has corners that are nowhere", m.name);
        }
    }

    #[test]
    fn the_lamps_go_out_one_bank_after_the_other() {
        let (w, _) = place();
        let on = |dark: f32| w.lamps.iter().filter(|l| burns(l.pos - AT, dark) > 0.04).count();
        assert_eq!(on(0.0), w.lamps.len());
        let counts: Vec<usize> = (0..=BANKS).map(|i| on(i as f32)).collect();
        assert!(counts.windows(2).all(|c| c[0] > c[1]), "a bank without lamps: {counts:?}");
        assert_eq!(counts[BANKS], 1, "always leave one on");
    }

    #[test]
    fn the_way_into_the_court_can_be_barred() {
        let (mut w, _) = place();
        let (a, b) = (w.spot("archive cross").pos, w.spot("archive court").pos);
        let goes = |w: &World| {
            let all = reach(w, a);
            all.iter().any(|k| (k.0 as f32 * 0.4 - b.x).abs() < 0.5 && (k.2 as f32 * 0.4 - b.z).abs() < 0.5)
        };
        assert!(goes(&w), "it is open until somebody says otherwise");
        bar(&mut w, true);
        assert!(!goes(&w));
        bar(&mut w, false);
        assert!(goes(&w));
    }
}
