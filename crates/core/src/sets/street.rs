//! Long Hill: a street that goes down to the river, with the rails of the fourteen in the middle of it and
//! the tower with the offices at the top. Half way down, between two tall houses, stands SOL'S. On
//! Wednesday it is the only warm place in the city; on Friday everybody runs past it.
//!
//! x runs to the right and z down the hill, both from the middle of the road before the bar.

use super::rain::{self, Glass};
use super::tram;
use super::Air;
use crate::math::*;
use crate::scene::{part, DrawList, Env, Inst, Light, Particle};
use crate::world::{Placer, Spot, World};
use glam::{Mat3, Quat, Vec2, Vec3, Vec4};

mod bar;
mod hill;

pub const AT: Vec3 = Vec3::new(-8000.0, 0.0, 6000.0);

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

// ---------------------------------------------------------------- The lie of the street

/// Where it begins below the square, and where it ends at the quay.
const TOP: f32 = -44.0;
const BOTTOM: f32 = 58.0;
/// From where to where the houses on the left stand back, so that a tram can wait there.
const POCKET: (f32, f32) = (3.6, 18.4);
/// How high a pavement lies over the road.
const PAVE: f32 = 0.12;
/// Where the middle of a waiting tram is. It looks down the hill, with its doors to the left.
const STOP: f32 = 11.7;
/// The front of the bar, and how high its floor lies: level with the pavement before its door.
const FRONT: f32 = 4.8;
const BAR: f32 = 0.03;

/// How high the middle of the road lies: steep at both ends, tame where the tram waits.
fn lie(z: f32) -> f32 {
    let z = z.clamp(TOP, BOTTOM);
    -0.06 * z + 0.0008 * (-12.0 - z).max(0.0).powi(2) - 0.0010 * (z - 20.0).max(0.0).powi(2)
}

/// How far it has swerved to the right, going up, and how fast. Whoever laid it out went round something
/// that is not there any more.
fn bend(z: f32) -> f32 {
    0.0055 * (-16.0 - z).max(0.0).powi(2)
}
fn swerve(z: f32) -> f32 {
    -0.011 * (-16.0 - z).max(0.0)
}

/// A place on the road: `x` across from the middle, `z` along it. Beyond both ends it goes on straight.
fn at(x: f32, z: f32) -> Vec3 {
    let q = z.clamp(TOP, BOTTOM);
    let s = swerve(q);
    let n = Vec2::new(1.0, -s).normalize();
    let over = z - q;
    v(bend(q) + x * n.x + over * s, lie(q), q + x * n.y + over)
}

/// How something lies there that lies flat: its z down the street, its x across.
fn slant(z: f32) -> Quat {
    let drop = -0.06 - 0.0016 * (-12.0 - z).max(0.0) - 0.0020 * (z - 20.0).max(0.0);
    let down = v(swerve(z), drop, 1.0).normalize();
    let side = v(1.0, 0.0, -swerve(z)).normalize();
    Quat::from_mat3(&Mat3::from_cols(side, down.cross(side), down))
}

/// The other way round: how far across and how far along a place is.
fn along(l: Vec3) -> Vec2 {
    let mut z = l.z;
    for _ in 0..5 {
        let q = z.clamp(TOP, BOTTOM);
        let t = Vec2::new(swerve(q), 1.0);
        z = q + (xz(l) - Vec2::new(bend(q), q)).dot(t) / t.length_squared();
    }
    let n = Vec2::new(1.0, -swerve(z.clamp(TOP, BOTTOM))).normalize();
    Vec2::new((xz(l) - xz(at(0.0, z))).dot(n), z)
}

/// Across the street from the left: front, kerb, kerb, front.
fn edges(z: f32) -> [f32; 4] {
    let waits = smoothstep(2.0, 4.4, z) * smoothstep(20.4, 18.0, z);
    let front = if (POCKET.0..POCKET.1).contains(&z) { -8.6 } else { -FRONT };
    [front, lerp(-2.9, -1.55, waits), 2.9, FRONT]
}

/// The square at the top has a floor of its own: where its origin is, and which way it looks.
fn crown() -> (Vec3, f32) {
    (at(0.0, TOP), swerve(TOP).atan())
}
fn on_square(x: f32, y: f32, z: f32) -> Vec3 {
    let (o, yaw) = crown();
    o + Quat::from_rotation_y(yaw) * v(x, y, z)
}

/// The bar, measured from the middle of its front with the street at +Z.
fn in_bar(p: Vec3) -> Vec3 {
    v(FRONT, BAR, 0.0) + Quat::from_rotation_y(-PI * 0.5) * p
}

/// The stone the shelter stands on: its middle, half of its length, and between which x it lies.
const SHELTER: f32 = 8.7;
const PLINTH: (f32, f32, f32) = (2.55, -6.25, -4.45);
fn plinth() -> f32 {
    lie(SHELTER) + PAVE + 0.02
}

/// Height of the floor at a place measured from [`AT`].
pub fn floor(l: Vec3) -> f32 {
    if (FRONT..FRONT + bar::DEEP).contains(&l.x) && l.z.abs() < bar::HALF {
        return BAR;
    }
    let q = along(l);
    if q.y < TOP {
        let (o, yaw) = crown();
        let p = Quat::from_rotation_y(-yaw) * (l - o);
        let kerb = smoothstep(-2.00, -1.88, p.z) * smoothstep(2.84, 2.96, p.x.abs()) + smoothstep(-13.34, -13.46, p.z);
        let steps = if p.x.abs() < hill::FLIGHT { smoothstep(hill::STEPS.0, hill::STEPS.1, p.z) } else { 0.0 };
        return o.y + lerp(PAVE * kerb.min(1.0), hill::LANDING, steps);
    }
    if q.y > BOTTOM {
        let z = l.z - BOTTOM;
        let kerb = smoothstep(1.80, 1.68, z) * smoothstep(2.84, 2.96, q.x.abs()) + smoothstep(hill::QUAY - 2.74, hill::QUAY - 2.62, z);
        return lie(BOTTOM) + PAVE * kerb.min(1.0);
    }
    let e = edges(q.y);
    let up = smoothstep(e[1] + 0.05, e[1] - 0.05, q.x).max(smoothstep(e[2] - 0.05, e[2] + 0.05, q.x));
    let ground = lie(q.y) + lerp(hill::camber(q.x), PAVE, up);
    if (q.y - SHELTER).abs() < PLINTH.0 && (PLINTH.1..PLINTH.2).contains(&q.x) {
        return ground.max(plinth());
    }
    ground
}

// ---------------------------------------------------------------- Light

/// The air at a place measured from [`AT`]. The street has the sky of the tram, but another sun: in the
/// evening it goes down where the street does, and shines all the way up to the door of the office.
pub fn env(eye: Vec3, air: &Air) -> Env {
    let (h, wet) = tram::sky(air);
    let day = smoothstep(-0.06, 0.12, h.sun.y);
    let evening = smoothstep(14.0, 17.0, air.hour);
    let sun = h.sun.lerp(v(0.085, h.sun.y, 0.97), evening).normalize();
    // Rain: the sky is one grey lid, or a blue one after dark, and what little light there is comes from it.
    let mix = |night: Vec3, noon: Vec3| night.lerp(noon, day);
    let rain = Env {
        ambient: mix(v(0.046, 0.066, 0.146), h.above * 1.35),
        bounce: mix(v(0.026, 0.031, 0.056), h.below * 0.95),
        key: v(-0.06, 1.0, -0.34).normalize(),
        key_color: mix(v(0.18, 0.28, 0.56), h.glass * 0.55),
        // At night there is nothing up there.
        sky: day,
        clouds: 1.0,
        dust: 0.85,
        wetness: wet,
        rain: smoothstep(0.05, 0.75, air.storm),
        fog_density: lerp(0.0045, 0.0100, air.storm),
        fog_color: mix(v(0.022, 0.036, 0.082), h.haze * 0.72),
        ..Env::default()
    };
    let dry = Env {
        ambient: h.above * 1.30,
        bounce: h.below * 1.10,
        key: if sun.y > 0.03 { sun } else { sun.with_y(0.03).normalize() },
        key_color: h.key * 1.05,
        sky: 1.0,
        clouds: h.clouds,
        dust: 0.25,
        fog_density: 0.0030,
        fog_color: h.haze,
        ..Env::default()
    };
    // The lid stays open or shut: half a sky looks like neither.
    let e = if wet > 0.0 { rain } else { dry };
    // From the roofs one sees over the lamps.
    let high = smoothstep(5.0, 14.0, eye.y - lie(eye.z));
    Env {
        indoor: true,
        sun,
        window: Vec4::ZERO,
        shafts: 0.0,
        fog_falloff: 0.0,
        fog_density: e.fog_density * lerp(1.0, 0.75, high),
        wind: Vec2::new(1.4, 2.6) * lerp(0.5, 1.6, air.storm),
        ..e
    }
}

/// Which share of the street has power. A storm takes the upper half, and the power station the rest of it.
fn share(air: &Air) -> f32 {
    1.0 - 0.5 * (1.0 - air.power).max(smoothstep(0.45, 0.80, air.storm))
}

/// How brightly lamps burn at this hour, in this weather.
fn dusk(air: &Air) -> f32 {
    let (h, wet) = tram::sky(air);
    smoothstep(0.10, -0.03, h.sun.y).max(wet * 0.45)
}

// ---------------------------------------------------------------- What stands in it

pub(crate) fn build(p: &mut Placer) {
    let put = |p: &mut Placer, m: u16, pos: Vec3, yaw: f32| p.lib.place(m, Inst::new(AT + pos, yaw, 1.0));
    let far = 420.0;
    let m = p.model("long hill ground", hill::ground(), far);
    put(p, m, Vec3::ZERO, 0.0);
    let m = p.model("long hill wires", hill::wires(), 160.0);
    put(p, m, Vec3::ZERO, 0.0);
    let m = p.model("long hill walls", hill::bare_walls(), far);
    put(p, m, Vec3::ZERO, 0.0);
    let m = p.model("long hill roofs", hill::behind(), far);
    put(p, m, Vec3::ZERO, 0.0);
    // The houses, and apart from them whatever goes out with the power.
    for (plot, name) in hill::plots().iter().zip(hill::LIT) {
        let built = plot.build();
        let (pos, yaw) = plot.base();
        let m = p.model("long hill house", built.body, far);
        put(p, m, pos, yaw);
        p.moving(name, built.lights, far);
        let w = plot.house.deep * 0.5;
        let c = pos + Quat::from_rotation_y(yaw) * v(0.0, 0.0, -w);
        p.wall(xz(AT + c), Vec2::new((plot.z.1 - plot.z.0) * 0.5, w), yaw, -20.0, 40.0);
    }
    // Both ends.
    let (o, yaw) = crown();
    let m = p.model("long hill square", hill::square(), far);
    put(p, m, o, yaw);
    let tower = hill::tower();
    let m = p.model("long hill tower", tower.body, far);
    put(p, m, o, yaw);
    p.moving("long hill offices", tower.lights, far);
    let m = p.model("long hill clock", hill::clock(), 160.0);
    put(p, m, o, yaw);
    let end = at(0.0, BOTTOM);
    let m = p.model("long hill quay", hill::quay(), far);
    put(p, m, end, 0.0);
    let far_bank = p.lib.add(crate::scene::Model { shell: true, ..crate::scene::Model::simple("long hill river", hill::beyond(), far) });
    put(p, far_bank, end, 0.0);
    let limes: [(&'static str, Vec3); 2] = [("long hill lime 0", v(1.0, 0.66, 0.16)), ("long hill lime 1", v(1.0, 0.50, 0.13))];
    let limes = limes.map(|(name, tone)| p.lib.add(super::block::tree(name, tone, name.len() as u64 + (tone.y * 100.0) as u64)));
    for (i, (x, z)) in [(9.6f32, -8.0f32), (17.0, -8.4), (-16.0, -5.4), (-24.0, -5.6)].into_iter().enumerate() {
        put(p, limes[i % 2], on_square(x, 0.0, z), i as f32 * 1.9);
        p.post(AT + on_square(x, 0.0, z), 0.22, 3.0);
    }
    for (i, x) in [-7.6f32, 7.9, 21.0, -20.0].into_iter().enumerate() {
        let c = end + v(x, PAVE, hill::QUAY - 1.5);
        put(p, limes[(i + 1) % 2], c, i as f32 * 2.3);
        p.post(AT + c, 0.22, 3.0);
    }
    stop(p);
    noodles(p);
    // Odds and ends.
    let m = p.model("long hill bicycle", super::block::bicycle(0xc8543c), 90.0);
    for (x, z) in [(-4.52f32, 0.4f32), (4.50, 28.9), (-4.52, 41.5)] {
        put(p, m, at(x, z) + Vec3::Y * PAVE, if x < 0.0 { PI * 0.5 } else { -PI * 0.5 });
    }
    let m = p.model("long hill letter box", super::block::letter_box(), 90.0);
    put(p, m, at(4.52, 20.5) + Vec3::Y * PAVE, -PI * 0.5);
    let bills: &dyn Fn(&mut crate::mesh::Builder) = &|b| super::bills::breach(b, 0.58, 0.86, 0.0);
    let m = p.model("long hill pillar", super::block::pillar(&[bills; 8]), 160.0);
    for c in [end + v(-5.6, PAVE, hill::QUAY - 1.5), on_square(-7.4, PAVE, -14.4)] {
        put(p, m, c, 0.4);
        p.post(AT + c, 0.80, 3.0);
    }
    movers(p);

    // What one cannot walk through, besides the houses.
    let end_wall = |p: &mut Placer, c: Vec3, half: Vec2, yaw: f32| p.wall(xz(AT + c), half, yaw, -20.0, 40.0);
    end_wall(p, end + v(0.0, 0.0, hill::QUAY), Vec2::new(60.0, 0.25), 0.0);
    for s in [-1.0f32, 1.0] {
        end_wall(p, end + v(s * 36.8, 0.0, -4.0), Vec2::new(23.0, 4.0), 0.0);
        end_wall(p, end + v(s * 31.0, 0.0, 7.0), Vec2::new(0.2, 9.0), 0.0);
        end_wall(p, on_square(s * 26.0, 0.0, -9.0), Vec2::new(0.2, 9.5), yaw);
        end_wall(p, on_square(s * 24.0, 0.0, 4.0), Vec2::new(10.5, 4.0), yaw);
        end_wall(p, on_square(s * (hill::FLIGHT + 8.5), 0.0, hill::SQUARE - 1.0), Vec2::new(8.6, 1.0), yaw);
        p.post(AT + on_square(s * 6.6, 0.0, -14.4), 0.30, 3.0);
    }
    end_wall(p, on_square(0.0, 0.0, hill::SQUARE - 0.9), Vec2::new(4.0, 0.6), yaw);
    p.post(AT + on_square(hill::CLOCK.x, 0.0, hill::CLOCK.z), 0.20, 4.0);

    let mut spot = |name: &'static str, pos: Vec3, yaw: f32| p.w.spots.insert(name, Spot { pos: AT + pos.with_y(floor(pos)), yaw });
    let (up_right, up_left) = (-PI * 0.5, PI * 0.5);
    let facing = |p: Vec3, q: Vec3| (p.x - q.x).atan2(p.z - q.z);
    let door = in_bar(v(1.63, 0.0, 0.62));
    let you = at(-3.75, -7.4);
    spot("street", at(0.0, 5.0), facing(at(0.0, 5.0), in_bar(Vec3::ZERO)));
    spot("street you", you, facing(you, door));
    spot("street stop", at(-5.05, SHELTER + 0.5), up_right);
    spot("street tram", at(-1.95, STOP - 4.10), up_right);
    spot("street tram front", at(-1.95, STOP + 4.75), up_right);
    spot("office door", on_square(0.55, 0.0, -17.2), crown().1 + PI);
    // The run on Friday: down the steps, over the square, round the bend, and there it stands.
    for (name, x, z) in [("street run 1", 1.0f32, -57.0f32), ("street run 2", 0.4, -44.0), ("street run 3", -0.6, -30.0), ("street run 4", -1.2, -17.0), ("street run 5", -2.2, -5.0), ("street run 6", -2.9, 5.2)] {
        let (p, q) = (at(x, z), at(x, z + 1.0));
        spot(name, p, facing(p, q));
    }
    spot("noodle door", door, up_right);
    spot("noodle window", in_bar(v(-0.45, 0.0, 2.35)), up_right);
    for (name, i) in [("noodle 1", 0), ("noodle you", 1), ("noodle 2", 2), ("noodle 3", 3)] {
        spot(name, in_bar(v(bar::STOOLS[i], 0.0, bar::STOOL)), up_right);
    }
    spot("noodle sol", in_bar(v(bar::SOL.0, 0.0, bar::SOL.1)), up_left);
    // Things one may want to look at.
    p.w.spots.insert("noodle duck", Spot { pos: AT + in_bar(bar::DUCK), yaw: up_left });
    p.w.spots.insert("last window", Spot { pos: AT + his_window(), yaw: 0.0 });
}

/// The one on the fourteenth floor.
fn his_window() -> Vec3 {
    let c = hill::his();
    on_square(c.x, c.y, c.z)
}

/// The stop: a stone to stand on, a roof of glass, a sign, and the poster with a lamp in it.
fn stop(p: &mut Placer) {
    use super::block::{paint, soaked_stone};
    use super::tram::outside;
    let c = at(0.0, SHELTER).with_y(plinth());
    let mut b = crate::mesh::Builder::new();
    b.with(soaked_stone()).cube(v((PLINTH.1 + PLINTH.2) * 0.5, -0.30, 0.0), v((PLINTH.2 - PLINTH.1) * 0.5, 0.30, PLINTH.0), 0.012);
    b.mesh.append(&outside::shelter(), glam::Mat4::from_rotation_translation(Quat::from_rotation_y(PI * 0.5), v(-5.35, 0.0, 0.0)));
    b.mesh.append(&outside::showcase(0.85), glam::Mat4::from_translation(v(-5.33, 0.0, -2.34)));
    // A strip of light that belongs to the tram company and does not care about storms.
    b.with(crate::mesh::Mat { emissive: 3.2, ..super::block::lamp(0xe6f6ff, 3.2) }).cube(v(-5.23, 2.425, 0.0), v(0.050, 0.012, 1.42), 0.0);
    b.with(paint(0xd8402f)).cube(v(-5.02, 0.462, 1.1), v(0.12, 0.006, 0.19), 0.0);
    let m = p.model("long hill stop", b.finish(), 160.0);
    p.lib.place(m, Inst::new(AT + c, 0.0, 1.0));
    let sign = at(-2.05, STOP + 6.4) + Vec3::Y * PAVE;
    let m = p.model("long hill sign", outside::stop_sign(), 120.0);
    p.lib.place(m, Inst::new(AT + sign, 0.0, 1.0));
    p.post(AT + sign, 0.06, 3.0);
    let w = |x: f32, z: f32| xz(AT + c) + Vec2::new(x, z);
    let (lo, hi) = (c.y - 0.5, c.y + 3.0);
    p.wall(w(-6.05, 0.0), Vec2::new(0.06, 2.1), 0.0, lo, hi);
    p.wall(w(-5.33, -2.34), Vec2::new(0.70, 0.09), 0.0, lo, hi);
    p.wall(w(-5.70, 0.55), Vec2::new(0.22, 1.32), 0.0, lo, c.y + 0.5);
}

/// The hut between the two tall houses, and everything one sits on or eats from.
fn noodles(p: &mut Placer) {
    let m = p.model("noodle bar", bar::hut(), 160.0);
    p.lib.place(m, Inst::new(AT + in_bar(Vec3::ZERO), -PI * 0.5, 1.0));
    p.moving("noodle lights", bar::lights(), 160.0);
    p.moving("noodle duck", bar::duck(false), 40.0);
    p.moving("noodle duck head", bar::duck(true), 40.0);
    let (lo, hi) = (-1.0, 4.0);
    let mut wall = |x: (f32, f32), z: (f32, f32), hi: f32| {
        let c = in_bar(v((x.0 + x.1) * 0.5, 0.0, (z.0 + z.1) * 0.5));
        p.wall(xz(AT + c), Vec2::new((x.1 - x.0).abs() * 0.5, (z.1 - z.0).abs() * 0.5), -PI * 0.5, lo, hi);
    };
    let (w, d) = (bar::HALF, bar::DEEP);
    wall((-w, bar::GLASS.1 + 0.05), (-0.05, 0.05), hi);
    wall((bar::WAY.1, w), (-0.08, 0.08), hi);
    wall((-w - 0.2, -w + 0.02), (-d, 0.0), hi);
    wall((w - 0.02, w + 0.2), (-d, 0.0), hi);
    wall((-w, w), (-d, -d + 0.58), hi);
    wall((bar::GLASS.0, 1.42), (bar::COUNTER.1 - 0.25, bar::COUNTER.0), 1.25);
    wall((-2.12, -1.10), (0.10, 0.56), 0.75);
    for x in bar::STOOLS {
        p.post(AT + in_bar(v(x, 0.0, bar::STOOL)), 0.17, 0.74);
    }
    p.post(AT + in_bar(v(2.02, 0.0, 1.18)), 0.26, 0.90);
    p.post(AT + in_bar(v(1.02, 0.0, 0.30)), 0.14, 0.75);
}

fn movers(p: &mut Placer) {
    p.moving("long hill lantern", hill::lantern(), 160.0);
    p.moving("long hill stem", hill::stem(), 200.0);
    p.moving("long hill stream", hill::stream(), 200.0);
    for (i, name) in hill::WASH.into_iter().enumerate() {
        p.moving(name, hill::wash(i), 120.0);
    }
    tram::keep(p);
}

// ---------------------------------------------------------------- What moves

fn push(w: &World, list: &mut DrawList, name: &str, i: Inst) {
    if let Some(m) = w.moving.get(name) {
        list.props.push((*m, i));
    }
}

/// Everything that moves in the street or changes with the hour: lamps and lit windows, rain on glass and
/// off the awning, steam, washing, a clock, and in the evening a tram with its doors open.
pub fn live(w: &World, air: &Air, list: &mut DrawList) {
    let (_, wet) = tram::sky(air);
    let (share, dusk, t) = (share(air), dusk(air), air.time);
    let eye = list.view.pos - AT;
    houses(w, share, dusk, list);
    lamps(w, air, share, dusk, list);
    soup(w, air, wet, dusk, eye, list);
    // Washing swings on its line, and in a storm it does not hang but fly.
    let gust = lerp(0.05, 0.62, smoothstep(0.1, 0.9, air.storm));
    for (i, (what, pos, yaw)) in hill::hung().into_iter().enumerate() {
        let own = hash01(i as i32, 3, 40);
        let blow = gust * (0.55 + 0.45 * (t * lerp(1.5, 2.1, own) + own * 8.0).sin()) + gust * 0.22 * (t * 5.3 + own * 20.0).sin();
        let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-blow) * Quat::from_rotation_y(gust * 0.3 * (t * 2.3 + own * 11.0).sin());
        push(w, list, hill::WASH[what], Inst::posed(AT + pos, turn, 1.0));
    }
    if wet > 0.0 {
        push(w, list, "long hill stream", Inst::new(AT, 0.0, 1.0));
        gutters(air, eye, list);
    }
    // The clock on the square, and nobody can say afterwards that they did not know.
    let (_, yaw) = crown();
    for i in 0..4 {
        let face = Quat::from_rotation_y(yaw + i as f32 * PI * 0.5);
        for (name, turns, out) in [("tram hours", air.hour / 12.0, 0.082f32), ("tram minutes", air.hour, 0.090)] {
            let c = on_square(hill::CLOCK.x, hill::CLOCK.y, hill::CLOCK.z) + face * v(0.0, 0.0, hill::FACE + out);
            push(w, list, name, Inst::posed(AT + c, face * Quat::from_rotation_z(-turns * TAU), hill::FACE / 0.092));
        }
    }
    // After work, on a dry day, there is one waiting.
    if wet <= 0.0 && (17.0..19.5).contains(&air.hour) {
        waiting(w, STOP, 1.0, list);
    }
}

/// A tram on this street with its middle at `z`, looking down the hill, its doors `door` open. The one that
/// waits on Friday stands at 11.7.
pub fn waiting(w: &World, z: f32, door: f32, list: &mut DrawList) {
    let rot = slant(z) * Quat::from_rotation_y(PI);
    tram::passing(w, AT + at(0.0, z) - rot * Vec3::Y * tram::whole::STREET, rot, door, list);
}

/// The water along both kerbs has somewhere to be: light rides on it, and now and then a leaf.
fn gutters(air: &Air, eye: Vec3, list: &mut DrawList) {
    let here = along(eye).y;
    let light = (list.env.ambient * 1.6 + list.env.key_color * 0.40) * smoothstep(0.05, 0.5, air.storm);
    for side in 0..2 {
        for i in 0..90 {
            let h = |k: u32| hash01(i, side, 200 + k);
            let leaf = i % 11 == 0;
            // Everybody goes round a stretch of 36 m that moves along with whoever looks.
            let pace = lerp(1.2, 2.1, h(0)) * if leaf { 0.7 } else { 1.0 };
            let z = here - 18.0 + (h(1) * 36.0 + air.time * pace - here).rem_euclid(36.0);
            if !(TOP + 1.0..BOTTOM - 1.0).contains(&z) {
                continue;
            }
            let e = edges(z);
            let out = 0.04 + 0.24 * h(2) * lerp(0.5, 1.0, (z - TOP) / (BOTTOM - TOP)) + 0.02 * (z * 2.1 + h(3) * 9.0).sin();
            let x = if side == 0 { e[1] + out } else { e[2] - out };
            let fade = smoothstep(18.0, 12.0, (z - here).abs());
            let pos = AT + at(x, z) + Vec3::Y * (hill::camber(2.7) + 0.022);
            let down = slant(z) * Vec3::Z;
            if leaf {
                let tone = [v(0.90, 0.46, 0.10), v(0.80, 0.32, 0.08)][(i / 11) as usize % 2];
                list.particles.push(Particle { pos: (pos + Vec3::Y * 0.02).into(), size: 0.045, color: (tone * 1.5).into(), opacity: fade, kind: part::LEAF, rot: air.time * 0.8 + h(4) * 6.0, seed: h(5), ..Default::default() });
            } else {
                list.particles.push(Particle {
                    pos: pos.into(),
                    size: lerp(0.006, 0.016, h(4)),
                    vel: (down * pace).into(),
                    stretch: lerp(0.05, 0.16, h(5)),
                    color: (light * fade * lerp(0.4, 1.3, h(6))).into(),
                    opacity: 0.0,
                    kind: part::GLOW,
                    ..Default::default()
                });
            }
        }
    }
}

/// Whoever is at home and has power.
fn houses(w: &World, share: f32, dusk: f32, list: &mut DrawList) {
    use super::block::Ground;
    if dusk <= 0.0 {
        return;
    }
    for (plot, name) in hill::plots().iter().zip(hill::LIT) {
        if plot.own >= share {
            continue;
        }
        let (pos, yaw) = plot.base();
        push(w, list, name, Inst::new(AT + pos, yaw, 1.0).glow(dusk));
        if let Ground::Shop(s) = plot.house.ground {
            if s.lit > 0.0 {
                let c = pos + Quat::from_rotation_y(yaw) * v(0.0, 1.7, 0.7);
                list.lights.push(Light { size: 0.8, ..Light::new(AT + c, 5.5, v(1.0, 0.76, 0.46) * 9.0 * s.lit * dusk) });
            }
        }
    }
    if share > 0.98 {
        let (o, yaw) = crown();
        push(w, list, "long hill offices", Inst::new(AT + o, yaw, 1.0).glow(dusk));
    }
}

/// Lamps over the street, those on the square and the quay, the one at the stop, and one very far up.
fn lamps(w: &World, air: &Air, share: f32, dusk: f32, list: &mut DrawList) {
    let t = air.time;
    let cold = v(0.70, 0.90, 1.0);
    for (i, (z, own)) in hill::LAMPS.into_iter().enumerate() {
        let h = hash01(i as i32, 0, 44);
        let gust = lerp(0.03, 0.20, air.storm);
        let swing = slant(z) * Quat::from_rotation_x(gust * (0.4 + (t * lerp(1.2, 1.6, h) + h * 7.0).sin())) * Quat::from_rotation_z(gust * 0.4 * (t * 1.9 + h * 5.0).sin());
        // The one at the stop has a loose wire. Everybody has written in about it.
        let loose = if i == 3 { 1.0 - 0.75 * smoothstep(0.80, 0.90, noise2(t * 2.6, 0.7, 9)) * wave(t * 21.0) } else { 1.0 };
        let k = if own < share { dusk * loose } else { 0.0 };
        let hook = hill::hook(z);
        push(w, list, "long hill lantern", Inst::posed(AT + hook, swing, 1.0).glow(k.max(0.002)));
        if k > 0.02 {
            let bulb = hook + swing * v(0.0, -0.72, 0.0);
            list.lights.push(Light { size: 0.3, ..Light::new(AT + bulb, 13.5, cold * 15.0 * k) });
        }
    }
    // The square is in the dark half; the quay is not.
    for (pos, own) in [(on_square(-6.6, 0.0, -14.4), 0.94), (on_square(6.6, 0.0, -14.4), 0.94), (at(0.0, BOTTOM) + v(-13.0, PAVE, 12.6), 0.1), (at(0.0, BOTTOM) + v(13.5, PAVE, 12.6), 0.1)] {
        let k = if own < share { dusk } else { 0.0 };
        push(w, list, "long hill stem", Inst::new(AT + pos, if own > 0.5 { PI * 0.5 + crown().1 } else { PI * 0.5 }, 1.0).glow(k.max(0.002)));
        if k > 0.0 {
            list.lights.push(Light { size: 0.4, ..Light::new(AT + pos + Vec3::Y * 3.4, 10.0, v(1.0, 0.80, 0.52) * 12.0 * k) });
        }
    }
    if dusk > 0.0 {
        let stop = at(0.0, SHELTER).with_y(plinth());
        list.lights.push(Light { size: 0.9, ..Light::new(AT + stop + v(-5.1, 2.25, 0.2), 6.0, cold * 4.6 * dusk) });
        // Somebody always leaves one on. In the rain it has a halo.
        let c = AT + his_window();
        for (size, k) in [(5.2f32, 0.10f32), (1.9, 0.34)] {
            list.particles.push(Particle { pos: c.into(), size, color: (v(1.0, 0.66, 0.28) * k * dusk).into(), kind: part::GLOW, ..Default::default() });
        }
    }
}

/// A triangle that goes up and down between 0 and 1.
fn wave(t: f32) -> f32 {
    (t.fract() * 2.0 - 1.0).abs()
}

/// The bar: its lamps, its steam, its windows in the rain, and the duck.
fn soup(w: &World, air: &Air, wet: f32, dusk: f32, eye: Vec3, list: &mut DrawList) {
    let t = air.time;
    let here = |p: Vec3| AT + in_bar(p);
    let yaw = -PI * 0.5;
    let burn = lerp(0.42, 1.0, dusk);
    push(w, list, "noodle lights", Inst::new(here(Vec3::ZERO), yaw, 1.0).glow(burn));
    let warm = v(1.0, 0.60, 0.27);
    let flame = 1.0 + 0.035 * (t * 7.3).sin() * (t * 3.1).cos();
    // Over the counter it is light one can read a face by; the wood round it makes it warm.
    for at in bar::LAMPS {
        list.lights.push(Light { size: 0.30, ..Light::new(here(at - Vec3::Y * 0.10), 3.9, v(1.0, 0.74, 0.46) * 5.6 * burn * flame) });
    }
    for x in [-1.45f32, 0.0, 1.45] {
        list.lights.push(Light { size: 0.40, ..Light::new(here(v(x, bar::LANTERNS.0, bar::LANTERNS.1 + 0.12)), 4.2, warm * 3.0 * burn) });
    }
    // What it does to the street before it: a pool of gold as far as the other kerb.
    list.lights.push(Light { size: 1.8, ..Light::new(here(v(0.0, 2.2, 3.6)), 10.5, warm * 7.0 * burn) });

    let duck = here(bar::DUCK);
    push(w, list, "noodle duck", Inst::new(duck, yaw + 0.5, 1.0));
    let nod = Quat::from_rotation_y(yaw + 0.5) * Quat::from_rotation_x(0.16 * (t * 2.1).sin() + 0.05);
    push(w, list, "noodle duck head", Inst::posed(duck + Quat::from_rotation_y(yaw + 0.5) * v(0.0, 0.108, 0.036), nod, 1.0));

    if eye.distance(in_bar(Vec3::ZERO)) > 40.0 {
        return;
    }
    // Steam, lit by the lamps it rises past.
    let lit = v(1.0, 0.84, 0.64) * 0.78;
    for (i, p) in bar::POTS.into_iter().enumerate() {
        rain::steam(list, here(p), (1.05, 0.26), 0.40, lit, t, i as i32);
    }
    for (i, x) in bar::STOOLS.into_iter().enumerate() {
        rain::steam(list, here(v(x + 0.02, bar::COUNTER.2 + 0.09, -1.20)), (0.40, 0.062), 0.30, lit, t, 7 + i as i32);
    }
    // Out of the pipe it goes up into the dark, and the sign lights it from below.
    rain::steam(list, here(v(-1.34, 5.32, -2.62)), (2.3, 0.46), 0.45, v(0.34, 0.29, 0.32).lerp(v(0.92, 0.90, 0.88), 1.0 - dusk), t, 21);
    if wet <= 0.0 {
        return;
    }
    // Four panes with rain on them. The awning keeps off half of it.
    let (x0, x1) = bar::GLASS;
    let wide = (x1 - x0) / 4.0;
    for i in 0..4 {
        let mid = v(x0 + wide * (i as f32 + 0.5), (bar::PANE.0 + bar::PANE.1) * 0.5, 0.038);
        let g = Glass { mid: here(mid), along: Quat::from_rotation_y(yaw) * Vec3::X, wide: wide - 0.07, high: bar::PANE.1 - bar::PANE.0 - 0.04, light: v(1.0, 0.70, 0.42) * 0.52 * burn };
        rain::mist(list, &g, v(1.0, 0.66, 0.38) * 0.46 * burn, 60 + i);
        rain::drops(list, &g, t, wet, 0.0, 50 + i);
    }
    // It comes off the awning in strings of drops, and off the gutter in one that never stops.
    let edge = bar::AWNING.1 - 0.06;
    let bead = |list: &mut DrawList, p: Vec3, size: f32, fast: f32| {
        // The lanterns shine through every one of them.
        list.particles.push(Particle { pos: here(p).into(), size, vel: [0.0, -fast.max(0.1), 0.0], stretch: 0.022, color: [0.95, 0.72, 0.50], opacity: 0.35, kind: part::GLOW, ..Default::default() });
    };
    for i in 0..34 {
        let h = hash01(i, 0, 71);
        let x = lerp(-bar::HALF - 0.12, bar::HALF + 0.12, (i as f32 + 0.35 + 0.3 * h) / 34.0);
        let every = lerp(0.55, 1.5, hash01(i, 0, 72));
        for k in 0..2 {
            let s = ((t + h * 9.0 + k as f32 * every * 0.5) / every).fract() * every;
            // First it gathers, then it lets go.
            let y = edge - 4.9 * (s - 0.12).max(0.0).powi(2);
            if y > -0.1 {
                bead(list, v(x, y, bar::AWNING.0 + 0.055), 0.0052, 9.8 * (s - 0.12).max(0.0));
            } else if s < every {
                splash(list, here(v(x, 0.06 - 0.06 * x, bar::AWNING.0 + 0.055)), s - 0.12 - ((edge + 0.1) / 4.9f32).sqrt(), h);
            }
        }
    }
    for k in 0..14 {
        let s = (t * 1.9 + k as f32 / 14.0).fract() * 0.72;
        bead(list, v(bar::HALF + 0.09, 2.62 - 4.9 * s * s, 0.47 + 0.02 * (k as f32 * 2.4).sin()), 0.0080, 9.8 * s);
    }
}

/// What a drop does when it is all over: a crown, for a tenth of a second.
fn splash(list: &mut DrawList, at: Vec3, age: f32, own: f32) {
    if !(0.0..0.16).contains(&age) {
        return;
    }
    for k in 0..5 {
        let a = own * 20.0 + k as f32 * TAU / 5.0;
        let out = v(a.cos() * 0.35, 1.3, a.sin() * 0.35);
        let p = at + out * age - Vec3::Y * 4.9 * age * age;
        list.particles.push(Particle { pos: p.into(), size: 0.0060, color: [0.80, 0.62, 0.46], opacity: 0.3, kind: part::GLOW, ..Default::default() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_and_back_again() {
        for z in [-60.0f32, -43.9, -30.0, -12.0, 0.0, 20.0, 57.0, 66.0] {
            for x in [-8.0f32, -2.9, 0.0, 4.8] {
                let q = along(at(x, z));
                assert!((q.x - x).abs() < 0.02 && (q.y - z).abs() < 0.02, "{x} {z}: {q}");
            }
        }
    }

    #[test]
    fn nobody_stumbles() {
        // From the door of the office to the tram, and from the stop to the stools: no step over a kerb's height.
        let way = |p: Vec3, q: Vec3| {
            let n = (p.distance(q) / 0.05) as i32;
            let mut last = floor(p);
            for i in 0..=n {
                let h = floor(p.lerp(q, i as f32 / n as f32));
                assert!((h - last).abs() < 0.13, "a step of {} at {}", h - last, p.lerp(q, i as f32 / n as f32));
                last = h;
            }
        };
        way(on_square(0.5, 0.0, -17.0), at(0.4, -44.0));
        way(at(0.4, -44.0), at(-1.2, -17.0));
        way(at(-1.2, -17.0), at(-1.95, 7.6));
        way(at(-5.0, 9.0), in_bar(v(1.63, 0.0, 0.6)));
        way(in_bar(v(1.63, 0.0, 0.6)), in_bar(v(1.63, 0.0, -0.5)));
        way(at(0.0, 30.0), at(0.0, 68.0));
    }

    #[test]
    fn four_stools_and_a_keeper() {
        let mut lib = crate::scene::Library::default();
        let w = World::only(super::super::Zone::Street, &mut lib);
        let sol = w.spot("noodle sol");
        for name in ["noodle 1", "noodle you", "noodle 2", "noodle 3"] {
            let s = w.spot(name);
            assert!((s.pos.y - AT.y - BAR).abs() < 1e-3, "{name} does not stand on the floor of the bar");
            // Everybody looks at Sol, and he at them.
            assert!(yaw_dir(s.yaw).dot((sol.pos - s.pos).normalize()) > 0.4, "{name}");
            assert!(yaw_dir(sol.yaw).dot((s.pos - sol.pos).normalize()) > 0.4, "{name}");
        }
        for name in hill::LIT {
            assert!(w.moving.contains_key(name), "{name}");
        }
    }
}
