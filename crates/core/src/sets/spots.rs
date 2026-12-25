//! The named spots every place has promised to the stories told in it (see `docs/ARCHITECTURE.md`),
//! and where they are as long as nobody has built them: whatever a place does not bring along itself
//! is filled in from this list, so that the whole week can be walked in bare rooms.

use super::{Zone, ZONES};
use crate::math::*;
use crate::world::{Placer, Spot};
use glam::{Vec2, Vec3};
use std::sync::OnceLock;

/// A place off the map, measured from its origin: x, height of the floor, z, and yaw.
type Inside = (Zone, &'static str, [f32; 4]);

const N: f32 = 0.0;
const S: f32 = PI;
const E: f32 = -PI * 0.5;
const W: f32 = PI * 0.5;

const INSIDE: &[Inside] = &[
    (Zone::Tram, "tram you", [-0.9, 0.0, 0.6, E]),
    (Zone::Tram, "tram stand 1", [0.4, 0.0, -1.2, W]),
    (Zone::Tram, "tram stand 2", [0.3, 0.0, -2.6, S]),
    (Zone::Tram, "tram stand 3", [0.4, 0.0, 2.4, N]),
    (Zone::Tram, "tram stand 4", [0.2, 0.0, 3.8, N]),
    (Zone::Tram, "tram seat 1", [-0.9, 0.0, -1.0, E]),
    (Zone::Tram, "tram seat 2", [-0.9, 0.0, 2.2, E]),
    (Zone::Tram, "tram seat 3", [1.0, 0.0, 0.0, W]),
    (Zone::Tram, "tram seat 4", [1.0, 0.0, 3.2, W]),
    (Zone::Tram, "tram door", [1.1, 0.0, -4.2, E]),
    (Zone::Tram, "tram poster", [-1.1, 0.0, -4.4, W]),
    (Zone::Tram, "tram window", [-1.2, 0.0, 1.4, W]),
    (Zone::Office, "lift", [-6.4, 0.0, 6.2, N]),
    (Zone::Office, "reception", [-4.6, 0.0, 4.4, S]),
    (Zone::Office, "badge mark", [-6.2, 0.0, 3.0, E]),
    (Zone::Office, "badge camera", [-4.2, 0.0, 3.0, W]),
    (Zone::Office, "desk you", [0.0, 0.0, 0.0, N]),
    (Zone::Office, "desk nell", [1.9, 0.0, 0.0, N]),
    (Zone::Office, "desk dom", [0.0, 0.0, -3.2, S]),
    (Zone::Office, "desk tam", [-1.9, 0.0, 0.0, N]),
    (Zone::Office, "desk 5", [3.8, 0.0, 0.0, N]),
    (Zone::Office, "desk 6", [3.8, 0.0, -3.2, S]),
    (Zone::Office, "desk 7", [1.9, 0.0, -3.2, S]),
    (Zone::Office, "desk 8", [-1.9, 0.0, -3.2, S]),
    (Zone::Office, "folder", [0.45, 0.0, -0.55, S]),
    (Zone::Office, "meeting you", [5.6, 0.0, 6.0, N]),
    (Zone::Office, "meeting 1", [4.4, 0.0, 5.4, N]),
    (Zone::Office, "meeting 2", [6.8, 0.0, 5.4, N]),
    (Zone::Office, "meeting 3", [4.2, 0.0, 4.4, E]),
    (Zone::Office, "meeting 4", [7.0, 0.0, 4.4, W]),
    (Zone::Office, "meeting 5", [4.4, 0.0, 6.4, N]),
    (Zone::Office, "meeting 6", [6.8, 0.0, 6.4, N]),
    (Zone::Office, "meeting screen", [5.6, 0.0, 2.6, S]),
    (Zone::Office, "kitchen", [-5.6, 0.0, -5.6, N]),
    (Zone::Office, "kettle", [-6.6, 0.0, -6.2, N]),
    (Zone::Office, "sill", [6.6, 0.0, -1.4, E]),
    (Zone::Office, "printer", [6.2, 0.0, -5.8, N]),
    (Zone::Office, "cabinet", [3.0, 0.0, -6.4, N]),
    (Zone::Office, "trolley", [-3.6, 0.0, 1.8, S]),
    (Zone::Office, "cupboard", [-6.4, 0.0, -1.6, W]),
    (Zone::Office, "calendar", [1.0, 0.0, -6.6, N]),
    (Zone::Office, "stairs", [-2.4, 0.0, 6.6, S]),
    (Zone::Roof, "roof door", [-5.6, 0.0, 5.0, N]),
    (Zone::Roof, "roof you", [0.0, 0.0, 1.6, N]),
    (Zone::Roof, "roof 1", [-1.3, 0.0, 0.2, E]),
    (Zone::Roof, "roof 2", [1.3, 0.0, 0.2, W]),
    (Zone::Roof, "roof 3", [-0.7, 0.0, -1.2, S]),
    (Zone::Roof, "roof 4", [0.7, 0.0, -1.2, S]),
    (Zone::Roof, "roof edge", [0.0, 0.0, -6.0, N]),
    (Zone::Roof, "roof chair", [3.4, 0.0, -4.4, N]),
    (Zone::Roof, "roof lamp", [4.2, 0.0, -4.6, N]),
    (Zone::Flat, "flat door", [-4.4, 0.0, 3.6, E]),
    (Zone::Flat, "flat you", [-1.6, 0.0, 2.2, N]),
    (Zone::Flat, "flat bed", [3.6, 0.0, 2.4, N]),
    (Zone::Flat, "flat dive", [2.4, 0.0, -1.8, N]),
    (Zone::Flat, "flat kitchen", [-4.0, 0.0, -2.6, W]),
    (Zone::Flat, "flat window", [0.0, 0.0, -4.0, N]),
    (Zone::Flat, "flat parcel", [0.4, 0.0, 0.4, N]),
    (Zone::Flat, "flat cat", [1.4, 0.0, 1.0, W]),
    (Zone::Flat, "flat mirror", [-4.4, 0.0, 0.6, W]),
    (Zone::Flat, "up chair", [2.4, 0.0, -1.8, N]),
    (Zone::Flat, "up curtains", [0.0, 0.0, -4.4, N]),
    (Zone::Flat, "up kettle", [-4.4, 0.0, -2.6, W]),
    (Zone::Flat, "up tree", [3.8, 0.0, -3.6, N]),
    (Zone::Flat, "up lamp", [4.2, 0.0, 0.8, N]),
    (Zone::Street, "street you", [0.0, 0.0, 6.0, N]),
    (Zone::Street, "street stop", [-5.4, 0.0, 4.0, E]),
    (Zone::Street, "noodle door", [2.0, 0.0, -1.4, N]),
    (Zone::Street, "noodle you", [2.0, 0.0, -4.0, N]),
    (Zone::Street, "noodle 1", [0.8, 0.0, -4.0, N]),
    (Zone::Street, "noodle 2", [3.2, 0.0, -4.0, N]),
    (Zone::Street, "noodle 3", [4.4, 0.0, -4.0, N]),
    (Zone::Street, "noodle sol", [2.0, 0.0, -5.8, S]),
    (Zone::Ante, "ante you", [0.0, 0.0, 0.0, S]),
    (Zone::Ante, "ante eye", [0.0, 0.0, 4.2, N]),
    (Zone::Ante, "ante terms", [2.6, 0.0, 0.4, W]),
    (Zone::Ante, "ante gate", [0.0, 0.0, -6.0, N]),
    (Zone::Ante, "ante shadow", [0.0, 0.0, -1.0, S]),
    (Zone::Archive, "archive in", [0.0, 0.0, 6.5, N]),
    (Zone::Archive, "archive hall", [0.0, 0.0, 2.0, N]),
    (Zone::Archive, "archive aisle 1", [-4.0, 0.0, -6.0, N]),
    (Zone::Archive, "archive aisle 2", [0.0, 0.0, -16.0, N]),
    (Zone::Archive, "archive aisle 3", [4.0, 0.0, -26.0, N]),
    (Zone::Archive, "drawer 1", [-6.0, 0.0, -30.0, W]),
    (Zone::Archive, "drawer 2", [-3.0, 0.0, -32.0, N]),
    (Zone::Archive, "drawer 3", [0.0, 0.0, -33.0, N]),
    (Zone::Archive, "drawer 4", [3.0, 0.0, -32.0, N]),
    (Zone::Archive, "drawer 5", [6.0, 0.0, -30.0, E]),
    (Zone::Archive, "archive court", [0.0, 0.0, -44.0, N]),
    (Zone::Archive, "registrar", [0.0, 0.0, -58.0, S]),
    (Zone::Archive, "oath", [0.0, 0.0, -64.0, N]),
    (Zone::Archive, "archive out", [8.0, 0.0, -64.0, E]),
];

/// On the Marches: name, x and z, and the point one looks at from there.
type Outside = (&'static str, [f32; 2], [f32; 2]);

const OUTSIDE: &[Outside] = &[
    ("landfall", [-318.0, 344.0], [-262.0, 300.0]),
    ("landfall view", [-292.0, 322.0], [0.0, 20.0]),
    ("blots 1", [-262.0, 298.0], [-318.0, 344.0]),
    ("blots 2", [-233.0, 254.0], [-262.0, 298.0]),
    ("blots 3", [-196.0, 232.0], [-233.0, 254.0]),
    ("toll board", [-152.0, 216.0], [-140.0, 208.0]),
    ("toll keeper", [-124.0, 188.0], [-160.0, 222.0]),
    ("toll bell", [-128.0, 192.0], [-160.0, 222.0]),
    ("toll far", [-98.0, 146.0], [0.0, 20.0]),
    ("avenue head", [112.0, 42.6], [585.0, 112.0]),
    ("avenue mid", [330.0, 75.4], [585.0, 112.0]),
    ("worlds end", [574.0, 110.6], [593.0, 112.0]),
    ("last lamp", [591.0, 111.0], [560.0, 110.0]),
    ("hal", [588.0, 112.4], [540.0, 107.0]),
    ("west gate", [-46.0, 74.0], [0.0, 22.0]),
    ("east gate", [84.0, 36.0], [112.0, 42.0]),
    ("north gate", [-7.0, -78.0], [-9.0, -140.0]),
    ("square", [-8.0, 29.0], [0.0, 22.0]),
    ("inn bed", [-13.0, 34.0], [0.0, 22.0]),
    ("inn door", [-17.5, 30.5], [0.0, 22.0]),
    ("oona", [16.0, 27.0], [0.0, 22.0]),
    ("joss", [14.0, 6.0], [0.0, 22.0]),
    ("quince", [-19.5, 28.0], [0.0, 22.0]),
    ("pym", [-15.0, 14.5], [0.0, 22.0]),
    ("board", [-16.8, 13.2], [-22.0, 10.0]),
    ("paperwood edge", [-246.0, -228.0], [-340.0, -250.0]),
    ("paperwood deep", [-340.0, -254.0], [-400.0, -300.0]),
    ("cut south", [4.0, -262.0], [34.0, -330.0]),
    ("cut duel", [24.0, -312.0], [60.0, -360.0]),
    ("cut north", [76.0, -376.0], [118.0, -446.0]),
    ("archive mouth", [120.0, -462.0], [120.0, -500.0]),
];
/// How many people can stand along the end of the Avenue.
pub const CROWD: usize = 60;

/// "crowd 1" to "crowd 60".
pub fn crowd() -> &'static [&'static str] {
    static NAMES: OnceLock<Vec<&'static str>> = OnceLock::new();
    NAMES.get_or_init(|| (1..=CROWD).map(|i| &*format!("crowd {i}").leak()).collect())
}

/// Every name that has been promised, and where.
pub fn promised() -> impl Iterator<Item = (Zone, &'static str)> {
    let inside = INSIDE.iter().map(|s| (s.0, s.1));
    inside.chain(OUTSIDE.iter().map(|s| (Zone::Marches, s.0))).chain(crowd().iter().map(|n| (Zone::Marches, *n)))
}

/// Puts whatever has been promised and is not there yet where it may be for now.
pub(crate) fn fill_in(p: &mut Placer, only: Option<Zone>) {
    let want = |z: Zone| only.is_none_or(|o| o == z);
    for (zone, name, [x, y, z, yaw]) in INSIDE.iter().filter(|s| want(s.0)) {
        let at = ZONES.iter().find(|q| q.0 == *zone).expect("a place off the map").2;
        p.w.spots.entry(name).or_insert(Spot { pos: at + Vec3::new(*x, *y, *z), yaw: *yaw });
    }
    if !want(Zone::Marches) {
        return;
    }
    let mut put = |name: &'static str, at: Vec2, to: Vec2| {
        if !p.w.spots.contains_key(name) {
            let ground = p.w.terrain.height(at.x, at.y);
            // From above: some of them are on a bridge.
            let pos = Vec3::new(at.x, p.w.floor(Vec3::new(at.x, ground.max(0.0) + 6.0, at.y)), at.y);
            let d = to - at;
            p.w.spots.insert(name, Spot { pos, yaw: dir_yaw(Vec3::new(d.x, 0.0, d.y)) });
        }
    };
    for (name, at, to) in OUTSIDE {
        put(name, Vec2::from(*at), Vec2::from(*to));
    }
    let (a, b) = (Vec2::new(424.0, 89.6), Vec2::new(556.0, 109.5));
    let side = (b - a).normalize().perp();
    for (i, name) in crowd().iter().enumerate() {
        let (k, s) = ((i / 2) as f32 / (CROWD / 2 - 1) as f32, if i % 2 == 0 { -1.0 } else { 1.0 });
        let at = a.lerp(b, k) + side * s * 3.0;
        put(name, at, at - side * s);
    }
}
