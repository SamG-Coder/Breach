//! Plants the Marches: the birches of Paperwood, groves on the step and far away, undergrowth, boulders.

use crate::foliage::{self, tree};
use crate::marches::{ground, paperwood};
use crate::math::*;
use crate::scene::{Inst, Library};
use crate::terrain::{place, Terrain, SEA, WORLD};
use glam::{Quat, Vec2, Vec3};

/// Model numbers of everything that grows.
pub struct Wild {
    pub trees: u16,
    pub undergrowth: u16,
    pub rocks: u16,
    pub log: u16,
    pub stump: u16,
}

/// Something round that stops you: a trunk or a boulder.
#[derive(Clone, Copy, Debug)]
pub struct Post {
    pub pos: Vec3,
    pub radius: f32,
    pub height: f32,
}

/// The yaw that turns whatever leans towards +X the way the wind of the Marches goes.
pub const WIND: f32 = -0.41;

/// The outline of a big boulder, put down like the boulder itself.
pub fn boulder(shape: &[(Vec2, f32, f32)], pos: Vec3, rot: Quat, s: f32) -> impl Iterator<Item = Post> + '_ {
    shape.iter().map(move |(c, r, h)| Post { pos: pos + rot * Vec3::new(c.x, 0.0, c.y) * s, radius: r * s, height: h * s })
}

impl Wild {
    pub fn models(lib: &mut Library) -> Wild {
        let mut many = |v: Vec<crate::scene::Model>| {
            let first = lib.models.len() as u16;
            lib.models.extend(v);
            first
        };
        Wild {
            trees: many(foliage::trees()),
            undergrowth: many(foliage::undergrowth()),
            rocks: many(foliage::rocks()),
            log: many(vec![foliage::log_model()]),
            stump: many(vec![foliage::stump_model()]),
        }
    }

    /// What a grove is made of: olives in the low fields, parasols and poplars on the dry ground, pines higher
    /// up. Every grove keeps to its own.
    fn species(&self, p: Vec2, h: f32, r: &mut Rng) -> (u16, f32) {
        let grove = noise2(p.x / 86.0, p.y / 86.0, 901);
        let kind = if h < 12.0 {
            if grove > 0.0 { tree::OLIVE } else { tree::POPLAR }
        } else if h > 62.0 && grove > -0.05 || grove > 0.32 {
            tree::PINE
        } else if grove < -0.30 {
            tree::CYPRESS + r.below(2) as u16
        } else {
            tree::PARASOL + r.below(2) as u16
        };
        (self.trees + kind, [0.40, 0.32, 0.28, 0.42, 0.30, 0.24, 0.20, 0.26, 0.30][kind as usize])
    }

    pub fn plant(&self, t: &Terrain, lib: &mut Library, posts: &mut Vec<Post>) {
        paperwood::plant(t, self, lib, posts);
        let mut r = Rng::new(404);
        let half = WORLD * 0.5 - 40.0;

        // ---- Groves: a fine jittered grid near home, a coarse one far away. And here and there one that
        // stands alone, bent the way the wind goes.
        for (cell, inner, outer) in [(6.8f32, 0.0f32, 860.0f32), (13.0, 860.0, 1700.0)] {
            let n = (outer / cell) as i32;
            for j in -n..=n {
                for i in -n..=n {
                    let p = (Vec2::new(i as f32, j as f32) + Vec2::new(r.f(), r.f()) * 0.86) * cell;
                    let (d, roll, turn, s) = (p.length(), r.f(), r.f() * TAU, r.range(0.78, 1.28));
                    if d < inner || d >= outer || p.x.abs() > half || p.y.abs() > half || p.distance(place::PAPERWOOD) < 196.0 {
                        continue;
                    }
                    let b = t.biome_at(p.x, p.y);
                    let alone = roll > 1.0 - 0.0065 * ground::lonely(p);
                    if roll > b[1] * 0.80 * (1.0 - smoothstep(0.02, 0.12, t.road_near(p.x, p.y))) && !alone || t.road_near(p.x, p.y) > 0.05 {
                        continue;
                    }
                    let h = t.height(p.x, p.y);
                    if h < 1.0 || t.water(p).is_some() || 1.0 - t.normal(p.x, p.y).y > 0.215 {
                        continue;
                    }
                    let (kind, radius) = if alone { (self.trees + tree::THORN, 0.42) } else { self.species(p, h, &mut r) };
                    let yaw = if alone { WIND + (turn - PI) * 0.08 } else { turn };
                    let pos = Vec3::new(p.x, h - 0.05, p.y);
                    lib.place(kind, Inst::new(pos, yaw, s).tint(r.range(0.84, 1.12)));
                    if d < 900.0 {
                        posts.push(Post { pos, radius: radius * s, height: 6.0 });
                    }
                }
            }
        }

        // ---- Boulders, more of them where the ground is steep.
        let shapes = foliage::rock_outlines();
        let cell = 11.0f32;
        let n = (1300.0 / cell) as i32;
        for j in -n..=n {
            for i in -n..=n {
                let p = (Vec2::new(i as f32, j as f32) + Vec2::new(r.f(), r.f())) * cell;
                let h = t.height(p.x, p.y);
                if h < SEA - 1.5 {
                    continue;
                }
                let steep = 1.0 - t.normal(p.x, p.y).y;
                let chance = (0.010 + 0.30 * smoothstep(0.10, 0.24, steep)) * smoothstep(0.38, 0.28, steep);
                if !r.chance(chance) || t.road_near(p.x, p.y) > 0.03 || p.distance(place::THRESHOLD) < 100.0 || p.distance(place::LANDFALL) < 16.0 || ground::on_avenue(p).1.abs() < 40.0 && p.x > 60.0 {
                    continue;
                }
                let s = 0.35 + r.f().powi(3) * if p.length() > 700.0 { 4.2 } else { 1.9 };
                let n = t.normal(p.x, p.y);
                let rot = Quat::from_rotation_arc(Vec3::Y, Vec3::Y.lerp(n, 0.7).normalize()) * Quat::from_rotation_y(r.f() * TAU);
                let pos = Vec3::new(p.x, h - 0.10 * s, p.y);
                let kind = if s > 2.2 && r.chance(0.30) { 3 } else { r.below(3) };
                lib.place(self.rocks + kind as u16, Inst::posed(pos, rot, s).tint(r.range(0.75, 1.1)));
                if s > 1.2 {
                    posts.extend(boulder(&shapes[kind], pos, rot, s));
                } else if s > 0.55 {
                    posts.push(Post { pos, radius: 0.88 * s, height: 0.8 * s });
                }
            }
        }
    }
}
