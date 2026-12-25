//! The antechamber of the game: a black floor, white sheets, and whoever one is about to be.

use super::Air;
use crate::kit::*;
use crate::math::*;
use crate::mesh::*;
use crate::scene::{DrawList, Env, Inst};
use crate::world::{LampKind, Placer, Spot, World};
use glam::{Vec2, Vec3, Vec4};

pub const AT: Vec3 = Vec3::new(-5000.0, 0.0, -6000.0);

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Height of the floor at a place measured from [`AT`].
pub fn floor(_l: Vec3) -> f32 {
    0.0
}

/// The air at a place measured from [`AT`].
pub fn env(eye: Vec3, _air: &Air) -> Env {
    let e = AT + eye;
    Env {
        indoor: true,
        ambient: Vec3::new(0.30, 0.32, 0.36),
        fog_density: 0.002,
        fog_color: Vec3::new(0.10, 0.11, 0.13),
        key: Vec3::new(-0.42, 1.0, 0.60).normalize(),
        key_color: Vec3::new(1.00, 0.94, 0.84) * 2.2,
        window: Vec4::new(e.x, 4000.0, e.z, 1.0e5),
        shafts: 0.0,
        ..Env::default()
    }
}

pub fn draw(_w: &World, _eye: Vec3, _air: &Air, _list: &mut DrawList) {}

pub(crate) fn build(p: &mut Placer) {
    // A bare room until somebody furnishes it.
    let mut b = Builder::new();
    b.with(plank_mat(0x8a8f94));
    b.cube(v(0.0, -0.05, 0.0), v(8.0, 0.05, 8.0), 0.0);
    let m = p.model("ante", b.finish(), 420.0);
    p.lib.place(m, Inst::new(AT, 0.0, 1.0));
    p.lamp(AT + v(0.0, 2.6, 0.0), 9.0, Vec3::new(1.0, 0.9, 0.75) * 6.0, LampKind::Always);
    p.wall(xz(AT) + Vec2::new(0.0, -8.0), Vec2::new(8.0, 0.1), 0.0, -1.0, 3.0);
    p.w.spots.insert("ante", Spot { pos: AT, yaw: 0.0 });
}
