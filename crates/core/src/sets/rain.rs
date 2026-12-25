//! Rain, seen from the dry side or from the wet one: beads that sit on the glass, some that run, breath
//! where it is warm behind it, and steam. For any window at all; the renderer draws the rain in the street
//! by itself.

use crate::math::*;
use crate::scene::{part, DrawList, Particle};
use glam::Vec3;

/// A pane that gets wet: its middle, the way along it, how wide and high it is, and the light behind it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Glass {
    pub mid: Vec3,
    pub along: Vec3,
    pub wide: f32,
    pub high: f32,
    pub light: Vec3,
}

impl Glass {
    /// A place on it, both numbers from -1 to 1.
    fn at(&self, x: f32, y: f32) -> Vec3 {
        self.mid + self.along * x * self.wide * 0.5 + Vec3::Y * y * self.high * 0.5
    }
    fn bead(&self, list: &mut DrawList, pos: Vec3, size: f32, tall: f32) {
        list.particles.push(Particle {
            pos: pos.into(),
            size,
            // A long one is drawn as if it fell.
            vel: [0.0, size * tall, 0.0],
            stretch: (tall > 0.0) as u32 as f32,
            color: self.light.into(),
            opacity: 1.0,
            kind: part::BEAD,
            ..Default::default()
        });
    }
}

/// Rain on a pane. `hard` is how hard it rains, `pull` how far the wind drags along whatever runs down
/// (as a share of the height), `seed` keeps two panes from being the same.
pub(super) fn drops(list: &mut DrawList, g: &Glass, time: f32, hard: f32, pull: f32, seed: i32) {
    let rnd = |i: i32, k: u32| hash01(i, seed, 100 + k);
    let area = g.wide * g.high;
    for i in 0..(area * (44.0 + 70.0 * hard)) as i32 {
        let c = rnd(i, 3);
        g.bead(list, g.at((rnd(i, 1) * 2.0 - 1.0) * 0.98, (rnd(i, 2) * 2.0 - 1.0) * 0.97), 0.0019 + 0.0054 * c.powi(4), 0.15 + 0.5 * rnd(i, 7));
    }
    // Now and then one has grown heavy. It waits, it slides, it waits.
    for i in 0..(g.wide * (4.0 + 6.0 * hard)) as i32 {
        let c = rnd(i, 4);
        let life = time * lerp(0.10, 0.24, c) * (0.6 + 0.8 * hard) + rnd(i, 5) * 9.0;
        let start = hash01(i + life.floor() as i32 * 31, seed, 108) * 2.0 - 1.0;
        let q = life.fract() * 5.0;
        let down = (q.floor() + smoothstep(0.35, 1.0, q.fract())) / 5.0;
        let way = |f: f32| {
            let f = f.max(0.0);
            (start * 0.96 + (pull * f * g.high + 0.014 * (f * 23.0 + c * 9.0).sin()) * 2.0 / g.wide, 1.0 - 2.0 * f)
        };
        let (x, y) = way(down);
        if x.abs() > 0.98 {
            continue;
        }
        g.bead(list, g.at(x, y), 0.0052 + 0.0026 * c, 0.75);
        // The way it came is wet for a while, and breaks up into beads further up.
        for k in 0..5 {
            let (f0, f1) = (down - 0.055 * k as f32, down - 0.055 * (k + 1) as f32);
            if f0 <= 0.0 {
                break;
            }
            let (p, q) = (way(f0), way(f1));
            let (p, q) = (g.at(p.0, p.1), g.at(q.0, q.1));
            list.particles.push(Particle {
                pos: ((p + q) * 0.5).into(),
                size: 0.0030 + 0.0010 * c,
                vel: (q - p).into(),
                stretch: 0.62,
                color: (g.light * 1.5).into(),
                opacity: 0.50 * (1.0 - 0.18 * k as f32),
                kind: part::GLOW,
                ..Default::default()
            });
        }
        for k in 1..8 {
            let back = down - 0.24 - 0.035 * k as f32;
            if back > 0.0 {
                let (x, y) = way(back);
                g.bead(list, g.at(x, y), 0.0030 * (1.0 - 0.07 * k as f32), 0.35);
            }
        }
    }
}

/// Breath on a cold pane: it gathers along the lower edge and in the corners.
pub(super) fn mist(list: &mut DrawList, g: &Glass, color: Vec3, seed: i32) {
    for i in 0..(g.wide * 15.0) as i32 {
        let (a, b) = (hash01(i, seed, 120), hash01(i, seed, 121));
        let corner = i % 3 == 0;
        let x = if corner { if a > 0.5 { 0.94 } else { -0.94 } } else { a * 2.0 - 1.0 };
        list.particles.push(Particle {
            pos: g.at(x, -1.0 + 0.50 * b * if corner { 2.4 } else { 1.0 }).into(),
            size: g.high * lerp(0.12, 0.24, hash01(i, seed, 122)),
            color: (color * lerp(0.75, 1.0, b)).into(),
            opacity: 0.42,
            kind: part::GLOW,
            ..Default::default()
        });
    }
}

/// Steam from something hot, `high` metres of it. It curls, opens and is gone. `color` is how it looks in
/// the light it rises through.
pub(super) fn steam(list: &mut DrawList, from: Vec3, high: f32, wide: f32, color: Vec3, time: f32, seed: i32) {
    // Haze takes its light from the sky, and there is none under a roof.
    let sky = (list.env.ambient + list.env.key_color * 0.032).max(Vec3::splat(0.02));
    let n = 11;
    for i in 0..n {
        let h = hash01(i, seed, 130);
        let t = (time * lerp(0.17, 0.23, h) + i as f32 / n as f32 + h * 0.2).fract();
        let sway = ((t * 5.0 + h * 9.0 - time * 0.5).sin() * 0.34 + (t * 9.0 + h * 4.0).sin() * 0.14) * wide * t.sqrt();
        list.particles.push(Particle {
            pos: (from + Vec3::new(sway, high * t, sway * 0.7)).into(),
            size: wide * lerp(0.45, 1.25, t.sqrt()),
            color: (color / sky).into(),
            opacity: 0.55 * smoothstep(0.0, 0.14, t) * smoothstep(1.0, 0.30, t),
            kind: part::SMOKE,
            rot: h * 6.0 + t * 0.9,
            age: t,
            seed: h,
            ..Default::default()
        });
    }
}
