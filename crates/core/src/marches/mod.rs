//! The Marches: the world of the night, one file for each region. The shape of the land itself is in
//! [`crate::terrain`], what its ground is like in [`ground`]; what stands on it is built here.

use crate::math::*;
use crate::terrain::{paths, place, AVENUE_HALF, END_R, VERGE_HALF};
use crate::scene::{DrawList, Env, Inst};
use crate::wild::Wild;
use crate::world::{Placer, World};
use glam::{Quat, Vec2, Vec3};

pub mod avenue;
pub mod ground;
pub mod kit;
pub mod landfall;
pub mod paperwood;
pub mod toll;

/// The pieces the land can be taken apart into: at midnight on Friday they fold away one after the other,
/// as far as the kerb of the Avenue. Every spot belongs to exactly one.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Part {
    Landfall,
    Paperwood,
    Toll,
    Threshold,
    Cut,
    Archive,
    Avenue,
    End,
}

/// A piece, its name, and where it is hinged: a point, and the way the hinge runs. It tips up towards the
/// side that lies to the left of that way. The two that stay have none.
pub const PARTS: [(Part, &str, Option<(Vec2, Vec2)>); 8] = [
    (Part::Landfall, "landfall", Some((Vec2::new(-172.0, 172.0), Vec2::new(0.72, 0.69)))),
    (Part::Paperwood, "paperwood", Some((Vec2::new(-176.0, -120.0), Vec2::new(0.05, 1.0)))),
    (Part::Toll, "toll", Some((Vec2::new(60.0, 150.0), Vec2::new(0.99, -0.12)))),
    (Part::Threshold, "threshold", Some((Vec2::new(95.0, 40.0), Vec2::new(-0.15, 0.99)))),
    (Part::Cut, "cut", Some((Vec2::new(0.0, -206.0), Vec2::new(-1.0, 0.0)))),
    (Part::Archive, "archive", Some((Vec2::new(0.0, -462.0), Vec2::new(-1.0, 0.0)))),
    (Part::Avenue, "avenue", None),
    (Part::End, "end", None),
];

impl Part {
    /// Which piece of the land a place belongs to.
    pub fn at(p: Vec2) -> Part {
        let (along, off) = ground::on_avenue(p);
        if p.distance(place::WORLDS_END) < END_R + 24.0 {
            return Part::End;
        }
        if along > -1.0 && along < 480.0 && off.abs() < VERGE_HALF {
            return Part::Avenue;
        }
        // Which bank of the gorge: it runs straight enough for a ruler here.
        let far_bank = (p - place::TOLLBRIDGE).dot(place::OVER) < 0.0 && p.x < 200.0;
        if p.distance(place::TOLLBRIDGE) < 62.0 {
            Part::Toll
        } else if far_bank && p.y > 60.0 {
            Part::Landfall
        } else if p.x < -176.0 {
            Part::Paperwood
        } else if p.y > 150.0 && p.x < 200.0 {
            Part::Toll
        } else if p.y < -462.0 {
            Part::Archive
        } else if p.y < -206.0 {
            Part::Cut
        } else {
            Part::Threshold
        }
    }
    pub fn name(self) -> &'static str {
        PARTS[self as usize].1
    }
}

pub(crate) fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// A place on a road, `metres` from where it begins, and which way the road goes there.
pub fn along_road(road: usize, metres: f32) -> (Vec2, Vec2) {
    let pts = &paths()[road].pts;
    let mut left = metres;
    for w in pts.windows(2) {
        let l = w[0].distance(w[1]);
        if left <= l {
            return (w[0].lerp(w[1], left / l), (w[1] - w[0]) / l);
        }
        left -= l;
    }
    let n = pts.len();
    (pts[n - 1], (pts[n - 1] - pts[n - 2]).normalize())
}

/// Everything that stands on the land. What is not furnished yet has at least its named spots.
pub(crate) fn build(p: &mut Placer, wild: &Wild) {
    landfall::build(p);
    toll::build(p);
    avenue::build(p);
    paperwood::build(p, wild);
    spots(p);
}

/// Something that never stops moving and needs nobody to think about it: a piece of sky that floats, the
/// sails of a mill.
#[derive(Clone, Copy, Debug)]
pub struct Drift {
    pub model: u16,
    pub at: Vec3,
    /// How it is turned to begin with, the axis it turns about and how fast.
    pub rot: Quat,
    pub axis: Vec3,
    pub speed: f32,
    pub scale: f32,
    /// How far it rises and sinks.
    pub bob: f32,
}

/// Draws whatever moves by itself on the Marches. Goes by the clock of `list` and by where it looks from.
pub fn stir(w: &World, list: &mut DrawList) {
    if list.view.pos.abs().max_element() > crate::terrain::WORLD * 0.5 {
        return;
    }
    let t = list.time;
    for (i, d) in w.drifts.iter().enumerate() {
        let up = d.bob * (t * 0.31 + i as f32 * 1.7).sin();
        list.props.push((d.model, Inst::posed(d.at + Vec3::Y * up, Quat::from_axis_angle(d.axis, t * d.speed) * d.rot, d.scale)));
    }
    paperwood::fall(w, list);
}

/// The air of the place `eye` looks from: how hazy it is, how much of the light one can see in it, how strong
/// the colours are. The hour and the weather have already had their say.
pub fn air(eye: Vec3, e: &mut Env) {
    let p = xz(eye);
    if p.abs().max_element() > crate::terrain::WORLD * 0.5 {
        return;
    }
    let mut mix = |k: f32, fog: f32, falloff: f32, base: f32, shafts: f32, colour: f32| {
        e.fog_density = lerp(e.fog_density, e.fog_density * fog, k);
        e.fog_falloff = lerp(e.fog_falloff, falloff, k);
        e.fog_base = lerp(e.fog_base, base, k);
        e.shafts = lerp(e.shafts, e.shafts * shafts, k);
        e.saturation = lerp(e.saturation, e.saturation * colour, k);
    };
    // Under the crowns hangs the dust of old paper, and the sun draws lines through it.
    mix(smoothstep(205.0, 130.0, p.distance(place::PAPERWOOD)), 3.2, 0.045, crate::terrain::PAPERWOOD_Y, 2.1, 1.02);
    // Dry and clear between the red walls.
    let g = ground::at(p);
    mix(g.red, 0.55, 0.010, 0.0, 1.5, 1.05);
    // On the moor the ground breathes.
    mix(g.ash, 3.4, 0.055, 27.0, 0.6, 0.82);
}

/// The named spots of the Marches (see `docs/ARCHITECTURE.md`), as long as no builder of a place has a
/// better one: whoever puts a spot down himself keeps it.
fn spots(p: &mut Placer) {
    let [a, b] = place::AVENUE;
    let u = (b - a).normalize();
    let on = |along: f32, off: f32| a + u * along + u.perp() * off;
    let end = place::WORLDS_END;
    let blot = |m: f32| along_road(0, m).0;
    let (gate, square, wide) = (v2(55.0, 34.0), v2(0.0, 20.0), v2(200.0, 110.0));
    let mut list: Vec<(&'static str, Vec2, Vec2)> = vec![
        ("landfall", place::LANDFALL, wide),
        // Behind whoever has just landed, for the wide view: gorge, town, Avenue, sea and the crack above it.
        ("landfall view", place::LANDFALL - (wide - place::LANDFALL).normalize() * 8.4, wide),
        ("blots 1", blot(156.0), blot(140.0)),
        ("blots 2", blot(262.0), blot(246.0)),
        ("blots 3", blot(364.0), blot(348.0)),
        ("avenue head", on(6.0, 0.0), end),
        ("avenue mid", on(235.0, 0.0), end),
        ("worlds end", end - u * 16.0, end + u * 20.0),
        ("last lamp", end + u * 22.0, end),
        ("hal", end + u * 18.5, end - u * 20.0),
        ("east gate", gate, a),
        ("west gate", v2(-54.0, 19.5), v2(-108.0, -10.0)),
        ("north gate", v2(5.0, -62.0), v2(-4.0, -118.0)),
        ("square", square + v2(0.0, 6.0), v2(0.0, -60.0)),
        ("inn door", v2(-26.0, 16.0), square),
        ("inn bed", v2(-34.0, 8.0), square),
        ("quince", v2(-28.0, 11.0), square),
        ("joss", v2(27.0, 10.0), square),
        ("oona", v2(-14.0, -24.0), square),
        ("pym", v2(-10.0, 13.0), square),
        ("board", v2(-12.5, 11.0), v2(-20.0, 4.0)),
        ("paperwood edge", along_road(2, 214.0).0, place::PAPERWOOD),
        ("paperwood deep", place::PAPERWOOD, v2(-420.0, -300.0)),
        ("cut south", v2(-20.0, -230.0), place::CUT),
        ("cut duel", place::CUT, v2(-14.0, -300.0)),
        ("cut north", v2(40.0, -450.0), place::ARCHIVE),
        ("archive mouth", place::ARCHIVE - v2(0.0, 6.0), place::ARCHIVE - v2(0.0, 60.0)),
        // Monday's carter crosses the lamp road right in front of the kerb.
        ("cart in", along_road(5, 74.0).0, a),
        ("cart out", along_road(5, 250.0).0, a),
        ("queue board", on(-5.5, 6.2), gate),
        ("soup", on(-15.0, 13.0), on(-15.0, 0.0)),
    ];
    // The queue stands in front of the kerb and folds back twice, with its first place at the gap in the rope.
    let queue = (0..20).map(|i| {
        let (row, k) = (i / 7, i % 7);
        let k = if row % 2 == 0 { k } else { 6 - k };
        on(-4.0 - 2.2 * row as f32, -5.0 + 1.55 * k as f32)
    });
    let queue: Vec<Vec2> = queue.collect();
    list.extend(queue.iter().enumerate().map(|(i, q)| (numbered("queue", i + 1), *q, if i == 0 { on(10.0, 0.0) } else { queue[i - 1] })));
    // On Friday they come with lanterns: beside the kerb all along the end of the Avenue, then round the ring.
    list.extend((0..60).map(|i| {
        let side = if i % 2 == 0 { -1.0f32 } else { 1.0 };
        let q = if i < 40 { on(300.0 + (i / 2) as f32 * 7.6, side * (AVENUE_HALF + 3.0 + (i % 3) as f32 * 1.3)) } else { end + Vec2::from_angle((i - 40) as f32 / 20.0 * TAU + 0.15) * (END_R - 3.5) };
        (numbered("crowd", i + 1), q, if i < 40 { q - u.perp() * side } else { end })
    }));
    for (name, at, to) in list {
        if p.w.spots.contains_key(name) {
            continue;
        }
        let ground = p.ground(at);
        p.spot(name, at, to);
        // On a deck, if there is one.
        let y = p.w.floor(ground + Vec3::Y * 0.6);
        p.w.spots.get_mut(name).expect("just put down").pos.y = y;
    }
}

/// "queue 1", "crowd 60": names that live as long as the game does.
pub fn numbered(what: &'static str, n: usize) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static NAMES: OnceLock<Mutex<HashMap<(&'static str, usize), &'static str>>> = OnceLock::new();
    let mut names = NAMES.get_or_init(Default::default).lock().expect("nobody panics while counting");
    names.entry((what, n)).or_insert_with(|| format!("{what} {n}").leak())
}
