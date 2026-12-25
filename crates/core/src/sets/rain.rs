//! Rain, seen from inside: drops that sit on the glass, some that run, a little mist where it is warm
//! behind it. For any window at all; the renderer draws the rain in the street by itself.

use crate::math::*;
use crate::scene::{part, DrawList, Particle};
use glam::Vec3;

/// A pane that gets wet: its middle, the way along it, and how wide and high it is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Glass {
    pub mid: Vec3,
    pub along: Vec3,
    pub wide: f32,
    pub high: f32,
}

impl Glass {
    /// A place on it, both numbers from -1 to 1.
    fn at(&self, x: f32, y: f32) -> Vec3 {
        self.mid + self.along * x * self.wide * 0.5 + Vec3::Y * y * self.high * 0.5
    }
}

fn drop(list: &mut DrawList, pos: Vec3, size: f32, tall: f32) {
    list.particles.push(Particle {
        pos: pos.into(),
        size,
        // A long one is drawn as if it fell.
        vel: [0.0, size * tall, 0.0],
        stretch: (tall > 0.0) as u32 as f32,
        color: [2.45, 2.65, 2.75],
        opacity: 1.0,
        kind: part::DROP,
        ..Default::default()
    });
}

/// Rain on a pane. `hard` is how hard it rains, `pull` how far the wind drags along whatever runs down
/// (as a share of the height), `seed` keeps two panes from being the same.
pub(super) fn drops(list: &mut DrawList, g: &Glass, time: f32, hard: f32, pull: f32, seed: i32) {
    let rnd = |i: i32, k: u32| hash01(i, seed, 100 + k);
    let area = g.wide * g.high;
    for i in 0..(area * (30.0 + 42.0 * hard)) as i32 {
        let c = rnd(i, 3);
        drop(list, g.at((rnd(i, 1) * 2.0 - 1.0) * 0.97, (rnd(i, 2) * 2.0 - 1.0) * 0.96), 0.0016 + 0.0036 * c * c * c, 0.25);
    }
    // Now and then one has grown heavy. It waits, it slides, it waits.
    for i in 0..(g.wide * (3.4 + 5.0 * hard)) as i32 {
        let c = rnd(i, 4);
        let life = time * lerp(0.10, 0.24, c) * (0.6 + 0.8 * hard) + rnd(i, 5) * 9.0;
        let start = hash01(i + life.floor() as i32 * 31, seed, 108) * 2.0 - 1.0;
        let q = life.fract() * 5.0;
        let down = (q.floor() + smoothstep(0.35, 1.0, q.fract())) / 5.0;
        let way = |f: f32| (start * 0.94 + (pull * f * g.high + 0.012 * (f * 23.0 + c * 9.0).sin()) * 2.0 / g.wide, 1.0 - 2.0 * f);
        let (x, y) = way(down);
        if x.abs() > 0.97 {
            continue;
        }
        drop(list, g.at(x, y), 0.0046 + 0.0018 * c, 0.6);
        // What it leaves behind breaks up into beads.
        for k in 1..9 {
            let back = down - 0.022 * k as f32;
            if back > 0.0 {
                let (x, y) = way(back);
                drop(list, g.at(x, y), 0.0024 * (1.0 - 0.085 * k as f32), if k < 4 { 1.6 } else { 0.2 });
            }
        }
    }
}

/// Breath on a cold pane: it gathers along the lower edge and in the corners.
pub(super) fn mist(list: &mut DrawList, g: &Glass, color: Vec3, seed: i32) {
    for i in 0..(g.wide * 7.0) as i32 {
        let (a, b) = (hash01(i, seed, 120), hash01(i, seed, 121));
        let corner = if i % 3 == 0 { a.signum() * if a > 0.5 { 0.92 } else { -0.92 } } else { a * 2.0 - 1.0 };
        list.particles.push(Particle {
            pos: g.at(corner, -0.98 + 0.42 * b * if i % 3 == 0 { 2.0 } else { 1.0 }).into(),
            size: g.high * lerp(0.13, 0.26, hash01(i, seed, 122)),
            color: (color * lerp(0.6, 1.0, b)).into(),
            opacity: 0.55,
            kind: part::GLOW,
            ..Default::default()
        });
    }
}

/// Steam from something hot, `high` metres of it. It curls, opens and is gone.
pub(super) fn steam(list: &mut DrawList, from: Vec3, high: f32, wide: f32, color: Vec3, time: f32, seed: i32) {
    for i in 0..7 {
        let h = hash01(i, seed, 130);
        let t = (time * lerp(0.16, 0.24, h) + i as f32 / 7.0 + h).fract();
        let sway = ((t * 5.0 + h * 9.0 - time * 0.5).sin() * 0.30 + (t * 9.0 + h * 4.0).sin() * 0.12) * wide * t;
        list.particles.push(Particle {
            pos: (from + Vec3::new(sway, high * t, sway * 0.6)).into(),
            size: wide * lerp(0.35, 1.0, t.sqrt()),
            color: color.into(),
            opacity: 0.30 * smoothstep(0.0, 0.18, t) * smoothstep(1.0, 0.40, t),
            kind: part::SMOKE,
            rot: h * 6.0 + t * 0.7,
            age: t,
            seed: h,
            ..Default::default()
        });
    }
}
