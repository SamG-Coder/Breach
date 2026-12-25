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
    // From across the room one only sees the big ones.
    let near = smoothstep(8.5, 2.5, g.mid.distance(list.view.pos));
    let n = (g.wide * g.high * (60.0 + 90.0 * hard)) as i32;
    for i in 0..n {
        let c = 1.0 - i as f32 / n as f32;
        if c < 1.0 - lerp(0.25, 1.0, near) {
            break;
        }
        g.bead(list, g.at((rnd(i, 1) * 2.0 - 1.0) * 0.98, (rnd(i, 2) * 2.0 - 1.0) * 0.97), 0.0021 + 0.0056 * c.powi(5), 0.10 + 0.55 * rnd(i, 7));
    }
    // Now and then one has grown heavy. It waits, it slides, it waits.
    for i in 0..(g.wide * lerp(0.5, 1.0, near) * (3.0 + 5.0 * hard)) as i32 {
        let c = rnd(i, 4);
        let life = time * lerp(0.08, 0.20, c) * (0.6 + 0.8 * hard) + rnd(i, 5) * 9.0;
        let start = hash01(i + life.floor() as i32 * 31, seed, 108) * 2.0 - 1.0;
        let q = life.fract() * 5.0;
        let down = (q.floor() + smoothstep(0.35, 1.0, q.fract())) / 5.0;
        let way = |f: f32| {
            let f = f.max(0.0);
            (start * 0.96 + (pull * f * g.high + 0.008 * (f * 17.0 + c * 9.0).sin()) * 2.0 / g.wide, 1.0 - 2.0 * f)
        };
        let (x, y) = way(down);
        if x.abs() > 0.98 {
            continue;
        }
        g.bead(list, g.at(x, y), 0.0056 + 0.0030 * c, 0.75);
        // The way it came is wet for a while, a hand's breadth of it, and closes further up.
        let long = lerp(0.07, 0.15, rnd(i, 8));
        for k in 0..3 {
            let (f0, f1) = (down - long * 0.33 * k as f32, down - long * 0.33 * (k + 1) as f32);
            if f0 <= 0.0 {
                break;
            }
            let (p, q) = (way(f0), way(f1));
            let (p, q) = (g.at(p.0, p.1), g.at(q.0, q.1));
            list.particles.push(Particle {
                pos: ((p + q) * 0.5).into(),
                size: (0.0052 + 0.0016 * c) * (1.0 - 0.22 * k as f32),
                vel: (q - p).into(),
                stretch: 0.72,
                color: (g.light * 1.35).into(),
                opacity: [0.42, 0.30, 0.15][k],
                kind: part::GLOW,
                ..Default::default()
            });
        }
        for k in 0..3 {
            let back = down - long - 0.03 - (0.05 + 0.06 * rnd(i, 9 + k as u32)) * (k + 1) as f32;
            if back > 0.0 {
                let (x, y) = way(back);
                g.bead(list, g.at(x, y), 0.0024 + 0.0018 * rnd(i, 12 + k as u32), 0.30);
            }
        }
    }
}

/// Breath on a cold pane: it gathers along the lower edge and in the corners.
pub(super) fn mist(list: &mut DrawList, g: &Glass, color: Vec3, seed: i32) {
    let n = (g.wide * 34.0) as i32;
    for i in 0..n {
        let (a, b) = (hash01(i, seed, 120), hash01(i, seed, 121));
        // Even along the edge, and higher towards both ends.
        let x = ((i as f32 + a) / n as f32) * 2.0 - 1.0;
        let up = b * lerp(0.42, 0.95, x.abs().powi(3));
        list.particles.push(Particle {
            pos: g.at(x * 0.99, -1.04 + up).into(),
            size: g.high * lerp(0.17, 0.30, hash01(i, seed, 122)),
            color: (color * lerp(0.80, 1.0, b)).into(),
            opacity: 0.17,
            kind: part::GLOW,
            ..Default::default()
        });
    }
}

/// Steam from something hot, `high` metres of it and so `thick`. It curls, opens and is gone. `color` is how
/// it looks in the light it rises through.
pub(super) fn steam(list: &mut DrawList, from: Vec3, (high, wide): (f32, f32), thick: f32, color: Vec3, time: f32, seed: i32) {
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
            opacity: thick * smoothstep(0.0, 0.14, t) * smoothstep(1.0, 0.30, t),
            kind: part::SMOKE,
            rot: h * 6.0 + t * 0.9,
            age: t,
            seed: h,
            ..Default::default()
        });
    }
}
