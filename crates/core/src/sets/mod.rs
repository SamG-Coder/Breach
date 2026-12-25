//! Places that are not on the map of the Marches. Each has a corner of space to itself, its own
//! floor, its own air, and a file of its own.
//!
//! A file here offers `AT` (its origin in the world), `build`, `floor` and `env`. Inside of it
//! everything is measured from `AT`: x to the right, y up, z towards whoever looks at the plan from
//! the south. Named spots (see `docs/ARCHITECTURE.md`) are how the story finds its way about.

use crate::scene::{DrawList, Env};
use crate::world::{Placer, World};
use glam::{Vec2, Vec3};

pub mod ante;
pub mod archive;
pub mod flat;
pub mod office;
mod office_bits;
mod office_city;
mod office_desks;
mod office_lobby;
mod office_rooms;
mod office_shell;
mod office_town;
pub mod roof;
mod roof_things;
pub mod street;
pub mod tram;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Zone {
    /// The world of the night, under an open sky.
    Marches,
    Tram,
    Street,
    Office,
    Roof,
    Flat,
    Ante,
    Archive,
}

impl Zone {
    /// One of the places by day, where nobody fights.
    pub fn real(self) -> bool {
        matches!(self, Zone::Tram | Zone::Street | Zone::Office | Zone::Roof | Zone::Flat)
    }
}

/// What the light and the air of a place depend on, besides the place.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    pub hour: f32,
    /// 0 a clear day, 1 the storm of Wednesday.
    pub storm: f32,
    /// 1 the lamps burn, 0 the power is out.
    pub power: f32,
    pub time: f32,
}

impl Default for Air {
    fn default() -> Self {
        Air { hour: 10.0, storm: 0.0, power: 1.0, time: 0.0 }
    }
}

/// Every place, its name for scripts and tools, and where it lies.
pub const ZONES: [(Zone, &str, Vec3); 7] = [
    (Zone::Tram, "tram", tram::AT),
    (Zone::Office, "office", office::AT),
    (Zone::Roof, "roof", roof::AT),
    (Zone::Flat, "flat", flat::AT),
    (Zone::Street, "street", street::AT),
    (Zone::Ante, "ante", ante::AT),
    (Zone::Archive, "archive", archive::AT),
];

pub fn zone(p: Vec3) -> Zone {
    ZONES.iter().find(|z| Vec2::new(p.x - z.2.x, p.z - z.2.z).length() < 1200.0).map_or(Zone::Marches, |z| z.0)
}

/// Height of the floor there. Nothing on the Marches, which have their own.
pub fn floor(p: Vec3) -> Option<f32> {
    Some(match zone(p) {
        Zone::Marches => return None,
        Zone::Tram => tram::floor(p - tram::AT),
        Zone::Office => office::floor(p - office::AT),
        Zone::Roof => roof::floor(p - roof::AT),
        Zone::Flat => flat::floor(p - flat::AT),
        Zone::Street => street::floor(p - street::AT),
        Zone::Ante => ante::floor(p - ante::AT),
        Zone::Archive => archive::floor(p - archive::AT),
    })
}

/// The air around `eye`. Nothing on the Marches, which have a sky.
pub fn env(eye: Vec3, air: &Air) -> Option<Env> {
    Some(match zone(eye) {
        Zone::Marches => return None,
        Zone::Tram => tram::env(eye - tram::AT, air),
        Zone::Office => office::env(eye - office::AT, air),
        Zone::Roof => roof::env(eye - roof::AT, air),
        Zone::Flat => flat::env(eye - flat::AT, air),
        Zone::Street => street::env(eye - street::AT, air),
        Zone::Ante => ante::env(eye - ante::AT, air),
        Zone::Archive => archive::env(eye - archive::AT, air),
    })
}

/// Whatever in the place around `eye` depends on the hour, the weather or a knob: hands of clocks,
/// lamps, rain, the lights of the city. It goes on top of what always stands there.
pub fn draw(w: &World, eye: Vec3, air: &Air, list: &mut DrawList) {
    match zone(eye) {
        Zone::Office => office::draw(w, eye - office::AT, air, list),
        Zone::Roof => roof::draw(w, eye - roof::AT, air, list),
        _ => {}
    }
}

pub(crate) fn build(p: &mut Placer) {
    build_one(p, None);
}

/// All of them, or only one.
pub(crate) fn build_one(p: &mut Placer, only: Option<Zone>) {
    let all: [(Zone, fn(&mut Placer)); 7] = [
        (Zone::Tram, tram::build),
        (Zone::Office, office::build),
        (Zone::Roof, roof::build),
        (Zone::Flat, flat::build),
        (Zone::Street, street::build),
        (Zone::Ante, ante::build),
        (Zone::Archive, archive::build),
    ];
    for (z, f) in all {
        if only.is_none_or(|o| o == z) {
            f(p);
        }
    }
}
