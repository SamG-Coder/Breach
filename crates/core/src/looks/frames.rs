//! Bodies. A build is more than a size: whoever is heavy stands wide and holds the arms away from
//! the sides, whoever has always been too tall for doors has learned to stoop.

use crate::math::*;
use crate::rig::{Build, Stance};

/// Somebody measured for clothes.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub build: Build,
    /// 0 straight up and down, 1 with a waist and what is above and below it.
    pub curve: f32,
    /// How far the belly stands out, 1 being Sunday lunch.
    pub belly: f32,
    pub stance: Stance,
}

pub struct Shape {
    pub name: &'static str,
    /// Legs, torso, arms, shoulders, hips, bulk, head, how low it sits, scale.
    m: [f32; 9],
    belly: f32,
    /// Feet apart, arms away from the body, stoop, chin forward: in degrees and shares.
    stance: [f32; 4],
}

const fn shape(name: &'static str, m: [f32; 9], belly: f32, stance: [f32; 4]) -> Shape {
    Shape { name, m, belly, stance }
}

pub static SHAPES: [Shape; 12] = [
    shape("Even", [1.09, 0.93, 0.97, 0.82, 0.89, 0.79, 1.26, 0.002, 0.945], 0.0, [0.0, 0.0, 0.0, 0.0]),
    shape("Slight", [1.10, 0.90, 0.95, 0.70, 0.84, 0.68, 1.29, 0.006, 0.915], 0.0, [-0.020, -0.02, 0.02, 0.0]),
    shape("Wiry", [1.13, 0.92, 0.99, 0.80, 0.80, 0.70, 1.24, 0.000, 0.965], 0.0, [0.005, 0.01, 0.05, 0.03]),
    shape("Athletic", [1.11, 0.94, 0.98, 0.95, 0.88, 0.88, 1.21, 0.000, 0.980], 0.0, [0.020, 0.05, -0.05, -0.01]),
    shape("Broad", [1.05, 0.98, 1.00, 1.10, 0.96, 1.04, 1.17, 0.000, 0.990], 0.10, [0.045, 0.10, -0.03, 0.0]),
    shape("Heavy", [0.97, 0.98, 0.98, 0.98, 1.15, 1.14, 1.27, 0.004, 0.955], 0.85, [0.060, 0.13, -0.07, 0.02]),
    shape("Stout", [0.80, 0.90, 0.92, 0.96, 1.06, 1.04, 1.40, 0.014, 0.860], 0.45, [0.055, 0.12, -0.04, 0.0]),
    shape("Small", [0.98, 0.86, 0.92, 0.70, 0.86, 0.70, 1.42, 0.014, 0.835], 0.0, [-0.010, 0.0, -0.02, -0.03]),
    shape("Tall", [1.19, 0.97, 1.02, 0.90, 0.88, 0.82, 1.14, 0.000, 1.030], 0.0, [0.0, 0.0, 0.01, 0.0]),
    shape("Lanky", [1.27, 0.95, 1.10, 0.80, 0.80, 0.68, 1.10, 0.000, 1.060], 0.0, [-0.010, 0.0, 0.13, 0.07]),
    shape("Giant", [1.10, 1.06, 1.06, 1.20, 1.04, 1.20, 1.02, 0.000, 1.150], 0.25, [0.060, 0.14, 0.05, 0.02]),
    shape("Round", [1.00, 0.90, 0.94, 0.80, 1.10, 0.92, 1.33, 0.010, 0.890], 0.40, [0.020, 0.07, -0.05, 0.0]),
];

/// What the badge camera offers, by the numbers of the shapes above: slight, lean, average, sturdy,
/// broad, heavy, short, tall.
pub const PLAIN: [(&str, u8); 8] = [("Slight", 1), ("Lean", 2), ("Average", 0), ("Sturdy", 3), ("Broad", 4), ("Heavy", 5), ("Short", 7), ("Tall", 8)];

impl Frame {
    /// A shape and what the sliders make of it, each from -1 to 1: height, legs, shoulders, hips,
    /// bulk. `curve` is from 0 to 1.
    pub fn new(shape: u8, s: [f32; 5], curve: f32) -> Frame {
        let k = &SHAPES[shape as usize];
        let [leg, torso, arm, shoulders, hips, bulk, head, low, scale] = k.m;
        let [height, legs, wide, seat, solid] = s;
        let bulk = bulk * (1.0 + 0.15 * solid);
        let belly = (k.belly + 0.40 * solid.max(0.0) * k.belly.max(0.25) - 0.30 * (-solid).max(0.0)).clamp(0.0, 1.2);
        let [feet, arms, stoop, chin] = k.stance;
        Frame {
            build: Build {
                leg: leg * (1.0 + 0.09 * legs + 0.02 * height),
                torso,
                arm: arm * (1.0 + 0.03 * legs),
                shoulders: shoulders * (1.0 + 0.15 * wide),
                hips: hips * (1.0 + 0.14 * seat + 0.05 * curve),
                // Whoever is made taller does not get a bigger head for it.
                head: head * (1.0 - 0.05 * height),
                low,
                bulk,
                scale: scale * (1.0 + 0.085 * height),
            },
            curve,
            belly,
            stance: Stance { feet: feet + 0.012 * solid, arms: arms + 0.03 * solid + 0.02 * wide.max(0.0), stoop: stoop + 0.03 * height.max(0.0), chin },
        }
    }
}

impl Default for Frame {
    fn default() -> Self {
        Frame::new(0, [0.0; 5], 0.0)
    }
}

/// How tall somebody is from the soles to the crown, in metres.
#[cfg(test)]
pub fn tall(f: &Frame) -> f32 {
    let r = crate::rig::Rig::new(&f.build);
    (r.rest[crate::rig::bone::HEAD as usize].y + (0.117 + 0.106) * f.build.head) * f.build.scale
}

/// Turns the nine places of a slider into -1 to 1.
pub fn nine(v: u8) -> f32 {
    remap(v as f32, 0.0, 8.0, -1.0, 1.0)
}
