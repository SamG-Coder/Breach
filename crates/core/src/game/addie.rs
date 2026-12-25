//! Addie: a page folded into a crane. She flies at one's shoulder, knows the way, and lends a wing in
//! a fight (`assist` in `shots.rs`).
//!
//! Still thin: the great folds (kite, shield, lantern, the hundred cranes), and that she opens up on
//! Friday. Both belong to the stretches they happen in; what they need is `gone`, `at` and `size`.

use super::{Act, Game};
use crate::cast::Gear;
use crate::doll::Look;
use crate::fx::EMBER;
use crate::math::*;
use crate::scene::{mark, DrawList, Light, Mark};
use glam::{Mat4, Quat, Vec3};

pub struct Addie {
    pub pos: Vec3,
    vel: Vec3,
    yaw: f32,
    /// Not here: before Monday night, by day, and when she is somewhere else.
    pub gone: bool,
    /// Where a stretch wants her, instead of at one's shoulder.
    pub at: Option<Vec3>,
    pub size: f32,
    /// How fast the wings go.
    flap: f32,
    /// Bright while speaking or helping.
    pub glow: f32,
    /// The way she is showing, and for how much longer.
    pub lead: Vec<Vec3>,
    lead_t: f32,
}

impl Addie {
    pub fn new(pos: Vec3) -> Addie {
        Addie { pos, vel: Vec3::ZERO, yaw: 0.0, gone: true, at: None, size: 1.0, flap: 0.0, glow: 0.3, lead: vec![], lead_t: 0.0 }
    }
    pub fn jump(&mut self, p: Vec3) {
        (self.pos, self.vel) = (p, Vec3::ZERO);
        self.lead.clear();
    }
}

const KEY: u32 = 1 << 22;

impl Game {
    /// Q: help in a fight, the way outside of one.
    pub(super) fn ask_addie(&mut self) {
        if self.addie.gone {
            return;
        }
        if self.danger() {
            return self.assist();
        }
        match self.goal.at {
            Some(p) => self.lead_to(p),
            None => self.say_once("nowhere", 9.0, "Nowhere in particular. It's allowed."),
        }
    }
    /// Shows the way to some place.
    pub fn lead_to(&mut self, p: Vec3) {
        let from = self.hero.pos;
        self.scan = Some((from, 0.0, EMBER * 0.8));
        self.fx.ui("scan");
        self.addie.glow = 1.4;
        self.addie.lead = self.nav.path(&self.world, from, p);
        self.addie.lead_t = 14.0;
    }

    pub(super) fn step_addie(&mut self, real: f32) {
        let time = self.real;
        let h = &self.hero;
        let (cam, right) = (yaw_dir(self.cam.yaw), yaw_dir(self.cam.yaw - PI * 0.5));
        let head = h.pos + Vec3::Y * if h.act == Act::Lie { 0.4 } else { 1.62 };
        let c = &mut self.addie;
        c.glow = damp(c.glow, 0.3, 2.0, real);
        c.lead_t -= real;
        if c.lead_t <= 0.0 {
            c.lead.clear();
        }
        if c.gone {
            c.pos = head + Vec3::Y;
            return;
        }
        let bob = Vec3::new((time * 1.3).sin() * 0.05, (time * 1.9).sin() * 0.06, (time * 1.1).cos() * 0.05);
        let mut goal = head - right * 0.62 + cam * 0.10 + Vec3::Y * 0.16;
        if let Some(p) = c.at {
            goal = p;
        } else if !c.lead.is_empty() {
            // A few steps ahead, and back again if nobody follows.
            let near = (0..c.lead.len()).min_by(|a, b| c.lead[*a].distance(h.pos).total_cmp(&c.lead[*b].distance(h.pos))).unwrap_or(0);
            if near + 2 >= c.lead.len() {
                c.lead_t = c.lead_t.min(0.6);
            }
            goal = c.lead[(near + 2).min(c.lead.len() - 1)] + Vec3::Y * 1.9;
        }
        let goal = goal + bob;
        if goal.distance(c.pos) > 30.0 {
            c.jump(goal);
        }
        let want = (goal - c.pos) * 5.0;
        c.vel = c.vel.lerp(want.clamp_length_max(14.0), 1.0 - (-8.0 * real).exp());
        c.pos += c.vel * real;
        let look = if flat(c.vel).length() > 1.2 { dir_yaw(flat(c.vel)) } else { h.yaw };
        c.yaw = damp_angle(c.yaw, look, 5.0, real);
        c.flap += real * (5.0 + 3.0 * c.vel.length().min(4.0));
    }

    pub(super) fn draw_addie(&self, list: &mut DrawList) {
        let c = &self.addie;
        if c.gone {
            return;
        }
        let bank = (c.vel.dot(yaw_dir(c.yaw - PI * 0.5)) * 0.08).clamp(-0.5, 0.5);
        let climb = (c.vel.y * 0.10).clamp(-0.5, 0.5);
        let body = Mat4::from_scale_rotation_translation(Vec3::splat(c.size), Quat::from_rotation_y(c.yaw) * Quat::from_rotation_z(-bank) * Quat::from_rotation_x(climb), c.pos);
        let look = Look { rim: 0.25 + 0.3 * c.glow, ..Look::default() };
        let beat = 0.25 + 0.55 * c.flap.sin();
        let parts = [
            (Gear::CraneBody, Mat4::IDENTITY),
            (Gear::CraneNeck, Mat4::IDENTITY),
            (Gear::CraneTail, Mat4::IDENTITY),
            (Gear::CraneWing, Mat4::from_rotation_z(beat)),
            // The other wing is the same one, turned over.
            (Gear::CraneWing, Mat4::from_rotation_z(-beat) * Mat4::from_rotation_z(PI)),
        ];
        for (i, (g, m)) in parts.into_iter().enumerate() {
            self.stage.draw_gear(g, KEY + i as u32, &(body * m), &look, list);
        }
        list.lights.push(Light::new(c.pos + Vec3::Y * 0.1, 3.0, Vec3::new(1.0, 0.86, 0.62) * (0.5 + 1.2 * c.glow)));
        // The way, drawn on the ground.
        if c.lead.len() > 2 {
            let hero = self.hero.pos;
            let near = (0..c.lead.len()).min_by(|a, b| c.lead[*a].distance(hero).total_cmp(&c.lead[*b].distance(hero))).unwrap_or(0);
            let fade = saturate(c.lead_t / 1.5);
            for (n, i) in (near + 1..c.lead.len() - 1).take(22).enumerate() {
                let d = flat(c.lead[i + 1] - c.lead[i - 1]);
                let run = (self.real * 1.1 - n as f32 * 0.11).rem_euclid(1.0);
                list.marks.push(Mark {
                    pos: c.lead[i].into(),
                    radius: 0.62,
                    kind: mark::TRAIL,
                    progress: run,
                    yaw: dir_yaw(d),
                    color: (EMBER * 1.2).into(),
                    strength: fade * (0.25 + 0.75 * (1.0 - n as f32 / 22.0)),
                    ..Default::default()
                });
            }
        }
    }
}
