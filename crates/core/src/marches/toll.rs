//! Tollbridge: a gorge, one stone bridge over it, a round place before it, and a house beside that which
//! is somebody.

use super::along_road;
use crate::built::stone_bridge;
use crate::scene::Inst;
use crate::terrain::{place, TOLL_Y};
use crate::world::{Deck, Placer};
use glam::{Vec2, Vec3};

/// From one end of the deck to the other, and across it.
pub const LONG: f32 = 28.4;
pub const WIDE: f32 = 5.0;
/// How far the bridge rises towards its middle.
const RISE: f32 = 0.7;

/// Where the house squats when nobody is about: on the left of the bridge as one comes to it, looking at
/// whoever arrives.
pub fn house() -> (Vec2, Vec2) {
    let side = place::OVER.perp();
    (place::TOLL + place::OVER * 9.4 - side * 9.6, (-place::OVER * 0.8 + side * 0.6).normalize())
}

pub(crate) fn build(p: &mut Placer) {
    let (over, side) = (place::OVER, place::OVER.perp());
    let mid = place::TOLLBRIDGE;
    let (a, b) = (mid - over * LONG * 0.5, mid + over * LONG * 0.5);
    let v = |q: Vec2, y: f32| Vec3::new(q.x, y, q.y);
    let m = p.model("toll bridge", stone_bridge(LONG, WIDE, RISE), 1600.0);
    // Local X runs along the bridge.
    let yaw = (-over.y).atan2(over.x);
    p.lib.place(m, Inst::new(v(mid, TOLL_Y), yaw, 1.0));
    p.w.decks.push(Deck { a: v(a, TOLL_Y), b: v(b, TOLL_Y), half: WIDE * 0.5, rise: RISE });
    for s in [-1.0f32, 1.0] {
        p.wall(mid + side * s * (WIDE * 0.5 + 0.05), Vec2::new(LONG * 0.5 + 0.3, 0.24), yaw, TOLL_Y - 6.0, TOLL_Y + RISE + 1.0);
    }
    // The house leaves its place free until it is there.
    let (at, look) = house();
    let door = at + look * 4.0;
    p.spot("toll keeper", at, at + look);
    p.spot("toll bell", door, door + look);
    p.spot("toll board", place::TOLL - over * 12.5 - side * 5.0, place::TOLL - over * 20.0 - side * 4.0);
    p.spot("toll far", mid + over * 20.0, along_road(1, 80.0).0);
}
