//! Things that fly, fall and roll: arts, what the great ones throw, and Addie's help in a fight.
//!
//! Still that of the engine; which shape belongs to which art is in `skills.rs`.

use super::data::*;
use super::foe::State;
use super::hero::{walk, Act};
use super::skills;
use super::spell::{scatter, Form};
use super::{By, Game, Hit, Note};
use crate::fx::{Elem, Puff, EMBER};
use crate::math::*;
use crate::rig::bone;
use crate::scene::{mark, part, ribbon, shape, DrawList, Light, Mark, Shape, ShapeMesh};
use glam::{Quat, Vec3};

pub struct Shot {
    pub pos: Vec3,
    pub vel: Vec3,
    pub elem: Elem,
    /// Thrown at us rather than by us.
    pub foe: bool,
    pub dmg: f32,
    pub poise: f32,
    pub size: f32,
    pub life: f32,
    pub homing: f32,
    pub target: Option<u32>,
    pub pierce: bool,
    pub burst: f32,
    pub gravity: f32,
    pub wait: f32,
    pub lance: bool,
    pub rock: bool,
    /// One of Addie's.
    pub addie: bool,
    /// Angle, distance and speed for things that circle.
    pub orbit: Option<(f32, f32, f32)>,
    pub hit: Vec<(u32, f32)>,
    pub path: Vec<Vec3>,
}

impl Shot {
    pub fn new(pos: Vec3, vel: Vec3, elem: Elem, dmg: f32) -> Shot {
        Shot {
            pos,
            vel,
            elem,
            foe: false,
            dmg,
            poise: 10.0,
            size: 1.0,
            life: 2.4,
            homing: 0.0,
            target: None,
            pierce: false,
            burst: 0.0,
            gravity: 0.0,
            wait: 0.0,
            lance: false,
            rock: false,
            addie: false,
            orbit: None,
            hit: vec![],
            path: vec![],
        }
    }
}

/// Something that comes down on a place after a while.
pub struct Fall {
    pub pos: Vec3,
    pub r: f32,
    pub t: f32,
    pub wait: f32,
    pub dmg: f32,
    pub elem: Elem,
    pub foe: bool,
    /// Comes from the sky, or out of the ground.
    pub sky: bool,
}

/// A ring rolling outwards along the ground.
pub struct Wave {
    pub pos: Vec3,
    pub r: f32,
    pub max: f32,
    pub speed: f32,
    pub dmg: f32,
    pub done: bool,
    pub color: Vec3,
}

impl Game {
    /// Where the player is aiming: an enemy near the middle of the view, or far ahead.
    pub fn aim(&self) -> (Option<usize>, Vec3) {
        let dir = yaw_dir(self.cam.yaw);
        let lock = self.hero.lock.and_then(|id| self.foes.iter().position(|f| f.id == id));
        let i = lock.or_else(|| self.seek(dir, 30.0));
        match i {
            Some(i) => (Some(i), self.foes[i].center()),
            None => {
                let p = self.hero.pos + dir * 14.0;
                (None, Vec3::new(p.x, self.world.floor(p + Vec3::Y * 2.0) + 0.6, p.z))
            }
        }
    }

    pub fn try_cast(&mut self, slot: usize) -> bool {
        let Some(art) = self.sheet.arts[slot].and_then(skills::art) else {
            self.fx.ui("deny");
            return false;
        };
        if self.hero.cools[slot] > 0.0 {
            self.fx.ui("deny");
            return false;
        }
        let (_, at) = self.aim();
        self.hero.aim = at;
        let d = flat(at - self.hero.pos);
        if d.length() > 0.5 {
            self.hero.yaw = dir_yaw(d);
        }
        self.hero.go(Act::Cast(slot as u8), 0.06);
        self.hero.armed = 9.0;
        // Its name stands in the picture while the arm goes back.
        let key = self.sheet.arts[slot].unwrap_or("");
        let uses = self.used_art(key);
        if let Some(e) = skills::entry(key) {
            self.emit(|j| {
                j.str("e", "art").str("k", e.key).str("n", e.name).str("x", e.text).int("uses", uses);
            });
        }
        let p = self.hero.pos;
        self.fx.mark(mark::SPELL, p, 1.7, art.shape.elem.color() * 0.20, 0.7, true);
        self.fx.sound("cast", self.hero.chest(), 0.6);
        true
    }

    pub fn cast(&mut self, slot: usize) {
        let Some(art) = self.sheet.arts[slot].and_then(skills::art) else { return };
        let s = art.shape;
        self.hero.cools[slot] = art.wait;
        let (target, at) = self.aim();
        let id = target.map(|i| self.foes[i].id);
        let hand = self.hero.body.joint(bone::HAND[0]);
        let dir = (at - hand).normalize_or(yaw_dir(self.hero.yaw));
        let p = self.sheet.magic() * s.force();
        let c = s.elem.color();
        self.fx.light(hand + dir * 0.4, 8.0, c * 0.7, 0.35);
        self.fx.glint(hand, c, 0.9, 0.22);
        self.fx.sparks(hand, dir, c, 14, 7.0);
        let voice = match s.elem {
            Elem::Fire => "cast_fire",
            Elem::Ice => "cast_ice",
            Elem::Storm => "cast_storm",
            Elem::Wind => "cast_wind",
            Elem::Earth => "cast_earth",
            Elem::Water => "cast_water",
            Elem::Light => "cast_light",
            Elem::Shade => "cast_shade",
        };
        self.fx.sound(voice, hand, 0.85);
        let n = s.count as usize;
        let side = dir.cross(Vec3::Y).normalize_or(Vec3::X);
        match s.form {
            Form::Bolt | Form::Lance => {
                let lance = s.form == Form::Lance;
                for k in 0..n {
                    let fan = k as f32 - (n - 1) as f32 * 0.5;
                    let d = (dir + side * fan * if lance { 0.05 } else { 0.16 } + Vec3::Y * if lance { 0.0 } else { 0.05 }).normalize();
                    let speed = if lance { 46.0 } else { 23.0 };
                    let from = hand + side * fan * 0.45 + Vec3::Y * (0.25 - 0.10 * fan.abs()) * if n > 1 { 1.0 } else { 0.0 };
                    self.shots.push(Shot {
                        poise: if lance { 20.0 } else { 11.0 },
                        size: s.size,
                        homing: if s.homing { 9.0 } else if lance { 0.0 } else { 3.6 },
                        target: id,
                        pierce: lance,
                        burst: if lance { 0.0 } else { 0.9 * s.size },
                        wait: k as f32 * if lance { 0.09 } else { 0.05 },
                        lance,
                        ..Shot::new(from, d * speed, s.elem, p)
                    });
                }
            }
            Form::Burst => {
                for k in 0..n {
                    let o = if k == 0 { Vec3::ZERO } else { scatter(&mut self.rng, 1.8) };
                    self.falls.push(Fall { pos: at + o, r: 2.3 * s.size, t: 0.0, wait: 0.22 + 0.17 * k as f32, dmg: p, elem: s.elem, foe: false, sky: false });
                }
            }
            Form::Nova => {
                let q = self.hero.pos + Vec3::Y * 0.7;
                let r = 4.4 * s.size;
                self.fx.blast(s.elem, q, r * 0.72);
                self.fx.ring(q, c * 0.35, 0.4, r * 0.8, 0.45);
                self.burst(q, r, p, s.elem, 34.0, if s.elem == Elem::Wind { 9.0 } else { 4.0 });
                self.fx.sound("boom", q, 0.8);
            }
            Form::Rain => {
                let r = 3.4 * s.size.max(0.8);
                let ground = Vec3::new(at.x, self.world.floor(at + Vec3::Y), at.z);
                self.fx.mark(mark::SPELL, ground, r, c * 0.16, 2.4, true);
                for k in 0..7 + 3 * n {
                    let o = scatter(&mut self.rng, r);
                    let q = ground + o;
                    let q = Vec3::new(q.x, self.world.floor(q + Vec3::Y), q.z);
                    self.falls.push(Fall { pos: q, r: 1.25, t: 0.0, wait: 0.35 + k as f32 * 1.7 / (7 + 3 * n) as f32, dmg: p, elem: s.elem, foe: false, sky: true });
                }
            }
            Form::Rift => {
                let f = flat(at - self.hero.pos).normalize_or(yaw_dir(self.hero.yaw));
                for k in 0..(6 + 2 * n).min(14) {
                    let q = self.hero.pos + f * (1.7 + 1.45 * k as f32);
                    let q = Vec3::new(q.x, self.world.floor(q + Vec3::Y * 1.5), q.z);
                    self.falls.push(Fall { pos: q, r: 1.35 * s.size, t: 0.0, wait: 0.03 + 0.065 * k as f32, dmg: p, elem: s.elem, foe: false, sky: false });
                }
            }
            Form::Ward => self.raise_ward(p * 1.15, 10.0, s.elem),
            Form::Mend => {
                self.heal(p * 0.9);
                let q = self.hero.pos;
                self.fx.pillar(q, c * 0.6, 0.7, 3.2, 0.9);
                self.fx.ui("heal");
            }
            Form::Edge => {
                self.hero.edge = Some((s.elem, 18.0, s.force()));
                let (a, b) = self.hero.body.blade(&self.stage);
                for k in 0..20 {
                    let q = a.lerp(b, k as f32 / 20.0);
                    self.fx.motes(q, c, 2, 0.06, 1.0);
                }
            }
            Form::Orbit => {
                let m = n.max(2) + 1;
                for k in 0..m {
                    self.shots.push(Shot {
                        size: 0.9 * s.size,
                        life: 10.0,
                        orbit: Some((TAU * k as f32 / m as f32, 2.1, 3.1)),
                        pierce: true,
                        poise: 8.0,
                        ..Shot::new(hand, Vec3::ZERO, s.elem, p)
                    });
                }
            }
            Form::Chain => {
                let mut from = hand;
                let mut hit: Vec<u32> = vec![];
                for _ in 0..2 + 2 * n {
                    let next = self
                        .foes
                        .iter()
                        .filter(|f| f.hostile() && !hit.contains(&f.id) && f.center().distance(from) < if hit.is_empty() { 24.0 } else { 8.5 })
                        .min_by(|a, b| {
                            let key = |f: &super::foe::Foe| f.center().distance(from) - if hit.is_empty() && Some(f.id) == id { 100.0 } else { 0.0 };
                            key(a).total_cmp(&key(b))
                        })
                        .map(|f| (f.id, f.center()));
                    let Some((fid, q)) = next else { break };
                    for _ in 0..2 {
                        self.fx.arc(from, q, c, 0.09 * s.size, 0.26);
                    }
                    self.fx.light(q, 7.0, c * 1.3, 0.25);
                    hit.push(fid);
                    self.spell_hit(fid, p, s.elem, from, 16.0, 1.5);
                    from = q;
                }
                if hit.is_empty() {
                    self.fx.arc(hand, at, c, 0.07, 0.2);
                }
            }
            Form::Step => {
                let f = flat(at - self.hero.pos);
                let far = if target.is_some() { (f.length() + 2.2).min(13.0) } else { 7.0 };
                let f = f.normalize_or(yaw_dir(self.hero.yaw));
                let a = self.hero.pos;
                let (b, _) = walk(&self.world, a, f * far, 0.32);
                let b = Vec3::new(b.x, self.world.floor(b + Vec3::Y * 1.5), b.z);
                self.fx.motes(a + Vec3::Y, c, 40, 0.8, 1.0);
                self.hero.pos = b;
                self.hero.safe = 0.5;
                self.hero.yaw = if target.is_some() { dir_yaw(-f) } else { dir_yaw(f) };
                self.fx.motes(b + Vec3::Y, c, 40, 0.8, 1.0);
                for _ in 0..3 {
                    self.fx.arc(a + Vec3::Y, b + Vec3::Y, c, 0.10, 0.3);
                }
                self.fx.jolt(0.15);
                let ids: Vec<u32> = self.foes.iter().filter(|q| q.hostile() && seg_dist2(xz(q.pos), xz(a), xz(b)).0.sqrt() < q.radius() + 1.0).map(|q| q.id).collect();
                for q in ids {
                    self.spell_hit(q, p, s.elem, a, 26.0, 1.0);
                }
            }
        }
        self.note(Note::Cast(slot));
    }

    pub fn raise_ward(&mut self, amount: f32, secs: f32, e: Elem) {
        let h = &mut self.hero;
        h.ward = amount;
        h.ward_max = amount;
        h.ward_t = secs;
        h.ward_elem = e;
        let q = h.chest();
        self.fx.ring(q, e.color() * 0.5, 0.4, 1.3, 0.4);
        self.fx.sound("ward", q, 0.8);
    }

    /// A struck ward gives something back.
    pub fn answer(&mut self, foe: Option<u32>) {
        let e = self.hero.ward_elem;
        if let Some(id) = foe {
            let p = self.sheet.magic() * 0.5;
            let from = self.hero.chest();
            self.spell_hit(id, p, e, from, 12.0, 2.0);
        }
    }

    pub fn spell_hit(&mut self, id: u32, dmg: f32, e: Elem, from: Vec3, poise: f32, push: f32) {
        if let Some(i) = self.foes.iter().position(|f| f.id == id) {
            let at = self.foes[i].center();
            self.hurt_foe(i, Hit { dmg, poise, from, at, push, elem: Some(e), weight: 0.8, by: By::Hero, magic: true });
        }
    }

    /// Damage to every enemy in a ball.
    pub fn burst(&mut self, p: Vec3, r: f32, dmg: f32, e: Elem, poise: f32, push: f32) {
        let ids: Vec<u32> = self.foes.iter().filter(|f| f.hostile() && f.center().distance(p) < r + f.radius().max(f.height() * 0.4)).map(|f| f.id).collect();
        for id in ids {
            self.spell_hit(id, dmg, e, p, poise, push);
        }
    }

    /// The parts of a creature's attack that are more than a swing.
    pub fn special(&mut self, id: u32, b: &Blow, pos: Vec3, yaw: f32, atk: f32) {
        let dir = yaw_dir(yaw);
        match b.extra {
            Extra::None | Extra::Blink => {}
            Extra::Wave => {
                let c = Vec3::new(2.6, 1.3, 0.5);
                self.waves.push(Wave { pos: pos + dir * 1.6, r: 1.0, max: 15.0, speed: 11.0, dmg: atk * 0.75, done: false, color: c });
            }
            Extra::Boulder => {
                let from = pos + Vec3::Y * 3.6 + dir * 1.4;
                let to = self.hero.pos + flat(self.hero.vel) * 0.5;
                let t = (from.distance(to) / 17.0).clamp(0.7, 1.7);
                let g = 13.0;
                let v = (to - from) / t + Vec3::Y * 0.5 * g * t;
                self.shots.push(Shot { foe: true, rock: true, gravity: g, size: 1.5, burst: 2.4, life: 4.0, ..Shot::new(from, v, Elem::Earth, atk * b.dmg) });
                self.fx.mark(mark::CIRCLE, Vec3::new(to.x, self.world.floor(to + Vec3::Y), to.z), 2.6, self.danger_color(), t, true);
            }
            Extra::Howl => {
                self.fx.sound("howl", pos + Vec3::Y, 1.0);
                self.fx.ring(pos + Vec3::Y * 1.6, Vec3::new(0.8, 0.9, 1.6), 0.5, 9.0, 1.0);
                let lvl = self.foes.iter().find(|f| f.id == id).map_or(4, |f| f.lvl.saturating_sub(2).max(1));
                for s in [-1.0f32, 1.0] {
                    let q = pos + yaw_dir(yaw + s * 1.9) * 9.0;
                    let q = self.world.push_out(Vec3::new(q.x, self.world.floor(q + Vec3::Y * 2.0), q.z), 0.8);
                    let k = self.spawn(Breed::Crease, lvl, q, yaw, super::foe::BAND);
                    self.foes[k].aware = true;
                    self.foes[k].set(State::Chase);
                }
            }
            Extra::Spears => {
                let n = if self.foes.iter().any(|f| f.id == id && f.stage > 0) { 16 } else { 9 };
                self.fx.sound("cast_shade", pos + Vec3::Y * 2.0, 1.0);
                for k in 0..n {
                    let lead = flat(self.hero.vel) * (0.4 + 0.12 * k as f32);
                    let o = if k % 3 == 0 { Vec3::ZERO } else { scatter(&mut self.rng, 5.5) };
                    let q = self.hero.pos + lead * 0.5 + o;
                    let q = Vec3::new(q.x, self.world.floor(q + Vec3::Y), q.z);
                    self.falls.push(Fall { pos: q, r: 1.35, t: 0.0, wait: 0.95 + 0.14 * k as f32, dmg: atk * b.dmg, elem: Elem::Shade, foe: true, sky: true });
                }
            }
        }
    }

    pub fn step_shots(&mut self, dt: f32) {
        // Projectiles.
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|s| self.fly(s, dt));
        shots.append(&mut self.shots);
        self.shots = shots;
        // Falling things.
        let mut falls = std::mem::take(&mut self.falls);
        falls.retain_mut(|f| {
            f.t += dt;
            if f.t < f.wait {
                return true;
            }
            let c = f.pos + Vec3::Y * 0.4;
            self.fx.blast(f.elem, c, f.r * 0.8);
            if f.sky {
                self.fx.sound("impact", c, 0.55);
            } else {
                self.fx.sound("boom", c, 0.6);
            }
            if f.foe {
                let p = self.hero.pos;
                if flat(p - f.pos).length() < f.r + 0.25 && (p.y - f.pos.y).abs() < 1.6 {
                    self.hurt_hero(f.dmg, f.pos, None, false, false);
                }
                let friends: Vec<u32> = self.foes.iter().filter(|e| e.ours && e.alive() && flat(e.pos - f.pos).length() < f.r + e.radius()).map(|e| e.id).collect();
                for id in friends {
                    if let Some(i) = self.foes.iter().position(|e| e.id == id) {
                        self.hurt_foe(i, Hit { dmg: f.dmg * 0.5, poise: 10.0, from: f.pos, at: c, push: 1.0, elem: None, weight: 0.3, by: By::Foe, magic: true });
                    }
                }
            } else {
                self.burst(c, f.r, f.dmg, f.elem, 13.0, 2.0);
            }
            false
        });
        falls.append(&mut self.falls);
        self.falls = falls;
        // Shockwaves.
        let mut waves = std::mem::take(&mut self.waves);
        waves.retain_mut(|w| {
            let before = w.r;
            w.r += w.speed * dt;
            let p = self.hero.pos;
            let d = flat(p - w.pos).length();
            if !w.done && d > before - 0.3 && d < w.r + 0.3 {
                let up = p.y - self.world.floor(p);
                if up < 0.42 {
                    w.done = true;
                    self.hurt_hero(w.dmg * (1.0 - 0.5 * w.r / w.max), w.pos, None, false, false);
                }
            }
            w.r < w.max
        });
        self.waves = waves;
    }

    fn fly(&mut self, s: &mut Shot, dt: f32) -> bool {
        if s.wait > 0.0 {
            s.wait -= dt;
            return true;
        }
        s.life -= dt;
        if s.life <= 0.0 {
            return false;
        }
        let c = s.elem.color();
        let before = s.pos;
        if let Some((a, r, w)) = &mut s.orbit {
            *a += *w * dt;
            let want = self.hero.pos + Vec3::new(a.cos() * *r, 1.05 + 0.15 * (*a * 2.0).sin(), a.sin() * *r);
            s.pos = damp3(s.pos, want, 14.0, dt);
        } else {
            if s.homing > 0.0 {
                let to = s.target.and_then(|id| self.foes.iter().find(|f| f.id == id && f.alive())).map(|f| f.center());
                match to {
                    Some(q) => {
                        let v = s.vel.length();
                        let d = (q - s.pos).normalize_or(s.vel / v);
                        s.vel = (s.vel / v).lerp(d, saturate(s.homing * dt)).normalize_or(d) * v;
                    }
                    None => s.target = self.foes.iter().filter(|f| f.hostile() && f.center().distance(s.pos) < 9.0).map(|f| f.id).next(),
                }
            }
            s.vel.y -= s.gravity * dt;
            s.pos += s.vel * dt;
        }
        s.path.push(s.pos);
        if s.path.len() > 14 {
            s.path.remove(0);
        }
        for h in &mut s.hit {
            h.1 -= dt;
        }
        if s.orbit.is_some() {
            s.hit.retain(|h| h.1 > 0.0);
        }
        // What it leaves behind on the way.
        let r = 0.16 * s.size;
        if s.rock {
            self.fx.dust(s.pos, Vec3::new(0.5, 0.42, 0.34), 1, 0.3, 0.3);
        } else {
            let d = self.fx.rng.unit3();
            let (kind, size, up) = match s.elem {
                Elem::Fire => (part::FIRE, 0.12, 1.2),
                Elem::Shade => (part::FIRE, 0.10, 0.4),
                Elem::Storm => (part::SPARK, 0.02, 0.0),
                Elem::Wind => (part::LEAF, 0.05, 0.3),
                Elem::Water => (part::DROP, 0.05, -1.0),
                Elem::Earth => (part::SHARD, 0.05, -2.0),
                _ => (part::MOTE, 0.08, 0.2),
            };
            let life = self.fx.rng.range(0.2, 0.5);
            let col = if s.elem == Elem::Wind { Vec3::new(0.4, 0.6, 0.2) } else { c * 0.8 };
            self.fx.puff(Puff::new(kind, s.pos + d * r * 0.7, col, size * s.size, life).vel(d * 0.8 + Vec3::Y * up).grow(0.005));
        }
        // Hits.
        if s.foe {
            let p = self.hero.chest();
            let near = seg_dist3(p, before, s.pos) < 0.55 + r;
            let ground = self.world.floor(s.pos + Vec3::Y * 0.5);
            if near || s.pos.y < ground + 0.2 {
                if s.burst > 0.0 {
                    self.fx.blast(s.elem, s.pos, s.burst * 0.7);
                    self.fx.sound("boom", s.pos, 0.9);
                    if p.distance(s.pos) < s.burst + 0.5 {
                        self.hurt_hero(s.dmg, s.pos, None, true, false);
                    }
                }
                return false;
            }
            return true;
        }
        let hit = self.foes.iter().filter(|f| f.hostile() && !s.hit.iter().any(|h| h.0 == f.id)).find(|f| {
            let up = f.height() * 0.5;
            let c = f.pos + Vec3::Y * (f.lift + up);
            let d = seg_dist3(c, before, s.pos);
            d < (f.radius().max(up * 0.75)) + r + if s.lance { 0.25 } else { 0.1 }
        });
        if let Some(f) = hit {
            let id = f.id;
            let from = s.pos - s.vel.normalize_or(Vec3::Z);
            s.hit.push((id, 0.7));
            if s.addie {
                if let Some(i) = self.foes.iter().position(|f| f.id == id) {
                    self.hurt_foe(i, Hit { dmg: s.dmg, poise: s.poise, from, at: s.pos, push: 2.0, elem: None, weight: 0.6, by: By::Addie, magic: true });
                }
                self.fx.glint(s.pos, EMBER * 1.3, 1.2, 0.25);
                return false;
            }
            if s.burst > 0.0 {
                self.fx.blast(s.elem, s.pos, s.burst);
                self.fx.sound("impact", s.pos, 0.7);
                let (p, b, d, e, q) = (s.pos, s.burst, s.dmg, s.elem, s.poise);
                self.burst(p, b, d, e, q, 2.4);
            } else {
                self.spell_hit(id, s.dmg, s.elem, from, s.poise, 1.5);
            }
            if !s.pierce {
                return false;
            }
        }
        if s.orbit.is_none() {
            let floor = self.world.floor(s.pos + Vec3::Y * 0.5);
            if s.pos.y < floor + 0.05 || self.world.clear(before, s.pos, 0.05) < 1.0 {
                self.fx.blast(s.elem, s.pos, 0.6 * s.size);
                self.fx.sound("impact", s.pos, 0.5);
                return false;
            }
        }
        true
    }

    // ------------------------------------------------------------ Addie lends a wing

    /// Q in a fight: whatever helps most right now.
    pub fn assist(&mut self) {
        if self.hero.assist > 0.0 {
            self.fx.ui("deny");
            return;
        }
        let from = self.addie.pos;
        let near = self.seek(yaw_dir(self.cam.yaw), 16.0).or_else(|| self.seek(yaw_dir(self.hero.yaw), 16.0));
        if self.hero.hp < self.sheet.max_hp() * 0.5 && self.hero.act != Act::Dead {
            self.raise_ward(self.sheet.max_hp() * 0.35, 6.0, Elem::Light);
            self.fx.arc(from, self.hero.chest(), EMBER, 0.05, 0.4);
            self.fx.sound("fold", from, 0.9);
            self.hero.assist = 15.0;
        } else if let Some(i) = near {
            let (id, q) = (self.foes[i].id, self.foes[i].center());
            for k in 0..3 {
                let d = (q - from).normalize_or(Vec3::Y) + self.rng.unit3() * 0.55;
                self.shots.push(Shot { homing: 10.0, target: Some(id), wait: 0.09 * k as f32, addie: true, poise: 24.0, size: 0.8, ..Shot::new(from, d.normalize() * 20.0, Elem::Light, self.sheet.magic() * 0.75) });
            }
            self.fx.sound("unfold", from, 0.7);
            self.hero.assist = 12.0;
        }
    }

    // ------------------------------------------------------------ Pictures

    pub fn draw_shots(&self, list: &mut DrawList) {
        for s in self.shots.iter().filter(|s| s.wait <= 0.0) {
            let c = if s.addie { EMBER } else { s.elem.color() };
            if s.rock {
                let mut a = Shape::new(shape::STONE, s.pos, 0.5 * s.size, Vec3::new(0.34, 0.30, 0.27));
                a.rot = Quat::from_euler(glam::EulerRot::XYZ, s.life * 5.0, s.life * 3.0, 0.0).into();
                list.shapes.push((ShapeMesh::Rock, a));
                continue;
            }
            list.lights.push(Light::new(s.pos, 5.0 + 2.0 * s.size, c * 0.8));
            if s.path.len() > 1 {
                let pts: Vec<Vec3> = s.path.iter().rev().copied().collect();
                let w = if s.lance { 0.26 } else { 0.62 } * s.size;
                list.streak(&pts, w, w * 0.5, c, ribbon::STREAK, 0.3, 0.94);
            }
            if s.lance {
                let mut a = Shape::new(shape::SOLID, s.pos, 1.0, c);
                a.kind = shape::CRYSTAL;
                a.rot = Quat::from_rotation_arc(Vec3::Z, s.vel.normalize_or(Vec3::Y)).into();
                a.size = [0.75 * s.size, 0.75 * s.size, 1.25 * s.size, 1.0];
                list.shapes.push((ShapeMesh::Spike, a));
            } else {
                list.shapes.push((ShapeMesh::Sphere, Shape::new(shape::SOLID, s.pos, 0.17 * s.size, c)));
                list.particles.push(crate::scene::Particle { pos: s.pos.into(), size: 0.62 * s.size, color: (c * 0.45).into(), kind: part::GLOW, age: 0.3, ..Default::default() });
            }
        }
        for f in &self.falls {
            let c = f.elem.color();
            let k = saturate(f.t / f.wait);
            if f.foe {
                list.marks.push(Mark { pos: f.pos.into(), radius: f.r + 0.15, kind: mark::CIRCLE, progress: k, color: [1.6, 0.35, 2.4], strength: smoothstep(0.0, 0.1, k), ..Default::default() });
            }
            let left = f.wait - f.t;
            if f.sky && left < 0.34 {
                let p = f.pos + Vec3::new(0.8, 9.0, 0.5) * (left / 0.34);
                let mut a = Shape::new(shape::CRYSTAL, p, 1.0, c);
                let d = Vec3::new(-0.8, -9.0, -0.5).normalize();
                a.rot = Quat::from_rotation_arc(Vec3::Z, d).into();
                a.size = [1.0, 1.0, 1.7, 1.0];
                list.shapes.push((ShapeMesh::Spike, a));
                list.lights.push(Light::new(p, 6.0, c * 0.6));
            }
        }
        for w in &self.waves {
            let c = w.color;
            list.marks.push(Mark { pos: w.pos.into(), radius: w.max, kind: mark::WAVE, progress: w.r / w.max, color: (c * 0.8).into(), strength: 1.0, ..Default::default() });
            // A low wall of flames that shows how high to jump.
            let n = ((w.r * 5.0) as usize).min(72);
            for k in 0..n {
                let a = k as f32 / n as f32 * TAU + hash01(k as i32, 3, 9) * 0.1;
                let p = w.pos + Vec3::new(a.cos() * w.r, 0.0, a.sin() * w.r);
                let h = 0.12 + 0.35 * hash01(k as i32, (self.time * 20.0) as i32, 5);
                let y = self.world.floor(p + Vec3::Y * 0.5);
                let size = (0.17 + h * 0.62) * (1.0 - 0.6 * w.r / w.max);
                list.particles.push(crate::scene::Particle { pos: [p.x, y + size * 0.85, p.z], size, color: c.into(), opacity: 1.0, kind: part::FLAME, age: 0.3, seed: hash01(k as i32, 1, 4), ..Default::default() });
            }
        }
        if self.hero.ward > 0.0 {
            let c = self.hero.ward_elem.color();
            let mut a = Shape::new(shape::WARD, self.hero.pos + Vec3::Y * 0.95, 1.28, c * 0.5);
            a.opacity = smoothstep(0.0, 0.5, self.hero.ward_t) * (0.35 + 0.5 * saturate(self.hero.ward / self.hero.ward_max));
            list.shapes.push((ShapeMesh::Sphere, a));
        }
    }
}

fn seg_dist3(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let d = b - a;
    let t = if d.length_squared() > 1e-9 { saturate((p - a).dot(d) / d.length_squared()) } else { 0.0 };
    p.distance(a + d * t)
}
