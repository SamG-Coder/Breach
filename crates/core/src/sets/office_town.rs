//! The city of `office_city`, put where it belongs and set going: the wheel, two trams, the ferry, and
//! the windows that light up when it gets dark. The office looks at it, and so does the roof.

use super::office_city as city;
use super::Air;
use crate::math::*;
use crate::scene::{DrawList, Inst};
use crate::world::{Placer, World};
use glam::{Quat, Vec3};

/// Puts the city down with the pavement under the office at `at`. Light from outside passes through it.
/// Whoever asks second gets the same houses once more, not new ones.
pub(super) fn town(p: &mut Placer, at: Vec3) {
    if !p.w.moving.contains_key("city") {
        let c = city::city();
        let mut all = |name: &'static str, parts: Vec<crate::mesh::Mesh>| {
            let first = parts.into_iter().map(|m| p.shell(name, m, 9000.0)).min().expect("something");
            p.w.moving.insert(name, first);
        };
        all("city", c.day.into_iter().chain([c.sea, c.hills]).collect());
        all("city lights", c.night);
        all("wheel", vec![city::wheel(false)]);
        all("wheel lights", vec![city::wheel(true)]);
        all("little tram", vec![city::little_tram(false)]);
        all("little tram lights", vec![city::little_tram(true)]);
        all("ferry", vec![city::ferry(false)]);
        all("ferry lights", vec![city::ferry(true)]);
        all("cabin", city::CABINS.map(city::cabin).into());
    }
    let first = p.w.moving["city"];
    for i in 0..city::SLICES as u16 + 2 {
        p.lib.place(first + i, Inst::new(at, 0.0, 1.0));
    }
}

/// What moves in it, and what shines: `gone` says how much of the light of the day has left, 0 to 1.
pub(super) fn live(w: &World, at: Vec3, gone: f32, air: &Air, list: &mut DrawList) {
    let id = |name: &str| w.moving[name];
    // Windows light up one house after the other, but from up here that is one curve.
    let shine = smoothstep(0.10, 0.85, gone);
    let lights = |list: &mut DrawList, name: u16, inst: Inst| {
        if shine > 0.02 {
            list.props.push((name, inst.glow(shine)));
        }
    };
    for i in 0..city::SLICES {
        lights(list, id("city lights") + i as u16, Inst::new(at, 0.0, 1.0));
    }
    let turn = air.time * TAU / 360.0;
    let wheel = Inst::posed(at + city::WHEEL, Quat::from_rotation_z(turn), 1.0);
    list.props.push((id("wheel"), wheel));
    lights(list, id("wheel lights"), wheel);
    for i in 0..18 {
        let a = turn + i as f32 / 18.0 * TAU;
        let p = city::WHEEL + Vec3::new(a.cos(), a.sin(), 0.0) * 27.0;
        list.props.push((id("cabin") + (i % 3) as u16, Inst::new(at + p, 0.0, 1.0)));
    }
    // Two trams that never meet where one expects it, and the ferry, which leaves on the hour.
    let (z0, z1) = city::TRACK_ENDS;
    for (i, x) in city::TRACKS.into_iter().enumerate() {
        let t = (air.time * 7.5 + 130.0 * i as f32).rem_euclid(z1 - z0 + 60.0) - 30.0;
        let z = (if i == 0 { z0 + t } else { z1 - t }).clamp(z0, z1);
        let tram = Inst::new(at + Vec3::new(x, 0.0, z), 0.0, 1.0);
        list.props.push((id("little tram"), tram));
        lights(list, id("little tram lights"), tram);
    }
    let s = (air.time * 2.6 + 200.0).rem_euclid(660.0);
    let (x, yaw) = if s < 330.0 { (-70.0 + s, 0.0) } else { (260.0 - (s - 330.0), PI) };
    let ferry = Inst::new(at + Vec3::new(x, -2.0, 590.0 + 0.12 * x), yaw, 1.0);
    list.props.push((id("ferry"), ferry));
    lights(list, id("ferry lights"), ferry);
}

/// Checks that somebody `wide` metres wide gets everywhere from `from` on foot, in steps of a hand, and
/// that nothing pushes them about once they stand on a spot. Everything is measured from `at`.
#[cfg(test)]
pub(super) fn walkable(w: &World, at: Vec3, from: glam::Vec2, spots: &[(&str, f32, f32, f32)], wide: f32) {
    use glam::Vec2;
    let step = 0.1f32;
    let here = |i: i32, k: i32| Vec2::new(i as f32 * step, k as f32 * step);
    let free = |i: i32, k: i32| {
        let p = at + Vec3::new(i as f32 * step, 0.0, k as f32 * step);
        w.push_out(p, wide * 0.5).distance(p) < 0.02
    };
    let from = ((from.x / step) as i32, (from.y / step) as i32);
    let mut seen = std::collections::HashSet::from([from]);
    let mut todo = vec![from];
    while let Some((i, k)) = todo.pop() {
        for q in [(i + 1, k), (i - 1, k), (i, k + 1), (i, k - 1)] {
            if q.0.abs() < 132 && q.1.abs() < 92 && !seen.contains(&q) && free(q.0, q.1) {
                seen.insert(q);
                todo.push(q);
            }
        }
    }
    let mut wrong = vec![];
    for (name, x, z, _) in spots {
        let near = seen.iter().map(|q| here(q.0, q.1).distance(Vec2::new(*x, *z))).fold(f32::MAX, f32::min);
        if near > 1.05 {
            wrong.push(format!("{name} is {near:.2} m from the nearest place with room"));
        }
        // And there one can stand, or sit without being pushed off the chair.
        let p = at + Vec3::new(*x, 0.0, *z);
        let push = w.push_out(p, 0.3) - p;
        if push.length() > 0.06 {
            wrong.push(format!("{name} pushes by {push}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
