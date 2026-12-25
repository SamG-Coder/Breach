//! What moves in the Archive, for `shot place ... at=archive`:
//! `drawers=0,1,0,0.5,0 gate=1 shutter=1 bell=0.3 ladders=1,1 dark=4.5`.

use crate::{arg, nums};
use breach_core::scene::DrawList;
use breach_core::sets::{archive, archive::State};
use breach_core::world::World;

pub fn stage(args: &[String], world: &World, list: &mut DrawList) {
    let many = |k: &str| arg(args, k).map_or(vec![], nums);
    let one = |k: &str| many(k).first().copied().unwrap_or(0.0);
    let mut s = State { gate: one("gate"), shutter: one("shutter"), bell: one("bell"), dark: one("dark"), ..Default::default() };
    s.drawers.iter_mut().zip(many("drawers")).for_each(|(a, b)| *a = b);
    s.ladders.iter_mut().zip(many("ladders")).for_each(|(a, b)| *a = b);
    archive::draw(world, &s, list);
    archive::gloom(list.view.pos - archive::AT, &s, &mut list.env);
    // The drawers he shoots out are the business of the fight; here they can be looked at.
    for (at, k) in archive::steps_up().zip(many("steps")) {
        list.props.push((world.moving["court drawer"], breach_core::scene::Inst::new(at + glam::Vec3::Z * 2.6 * k, 0.0, 1.0)));
    }
}
