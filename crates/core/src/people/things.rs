//! Things people carry: weapons, tools, a door, and a crane out of paper.
//!
//! Everything is modelled point up around the grip, which is the origin; a mask or a visor around the
//! middle of a head of size one.

use crate::cast::Gear;
use crate::mesh::Builder;
use crate::standins::{arm, Arm};
use glam::Vec3;

/// Builds one of them. All of these are stand-ins still.
pub(crate) fn build(g: Gear, b: &mut Builder) {
    let a = match g {
        Gear::Long0 => Arm::Dented,
        Gear::Long1 => Arm::Good,
        Gear::Long2 => Arm::Fine,
        Gear::Twin0 => Arm::Dented,
        Gear::Twin1 => Arm::Good,
        Gear::Twin2 => Arm::Fine,
        Gear::Gavel0 => Arm::Hammer,
        Gear::Gavel1 => Arm::Hammer,
        Gear::Gavel2 => Arm::Maul,
        Gear::Pike0 => Arm::Spear,
        Gear::Pike1 => Arm::Spear,
        Gear::Pike2 => Arm::Spear,
        Gear::Vantage => Arm::Fine,
        Gear::Pen => Arm::Good,
        Gear::Door => Arm::Slab(Vec3::new(0.45, 0.95, 0.04), 0x7a3b2e),
        Gear::Knocker => Arm::Club,
        Gear::Candlestaff => Arm::Staff,
        Gear::Lamppole => Arm::Spear,
        Gear::Snuff => Arm::Spear,
        Gear::Halberd => Arm::Spear,
        Gear::Lantern => Arm::Slab(Vec3::new(0.07, 0.10, 0.07), 0xffb648),
        Gear::Torch => Arm::Slab(Vec3::new(0.025, 0.10, 0.025), 0x3c4152),
        Gear::Mug => Arm::Slab(Vec3::new(0.045, 0.055, 0.045), 0xf4ede0),
        Gear::Tray => Arm::Slab(Vec3::new(0.24, 0.015, 0.16), 0xb8ae98),
        Gear::Broom => Arm::Staff,
        Gear::OfficeStamp => Arm::Slab(Vec3::new(0.035, 0.05, 0.03), 0xff4b2e),
        Gear::Note => Arm::Slab(Vec3::new(0.038, 0.038, 0.002), 0xffd86a),
        Gear::Chopsticks => Arm::Slab(Vec3::new(0.006, 0.12, 0.004), 0x8a5a34),
        Gear::Visor => Arm::Slab(Vec3::new(0.09, 0.045, 0.05), 0x14151f),
        Gear::Card => Arm::Slab(Vec3::new(0.045, 0.028, 0.001), 0xf4ede0),
        Gear::CraneBody => Arm::Slab(Vec3::new(0.03, 0.03, 0.07), 0xf4ede0),
        Gear::CraneWing => Arm::Slab(Vec3::new(0.10, 0.002, 0.045), 0xf4ede0),
        Gear::CraneNeck => Arm::Slab(Vec3::new(0.008, 0.045, 0.012), 0xf4ede0),
        Gear::CraneTail => Arm::Slab(Vec3::new(0.006, 0.04, 0.010), 0xf4ede0),
        Gear::Sheet => Arm::Slab(Vec3::new(0.105, 0.148, 0.001), 0xf4ede0),
    };
    arm(a, b);
}
