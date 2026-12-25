//! People who are not trying to kill anyone: they stand on their spots, stroll, sit, work, follow,
//! turn to whoever speaks to them, and hold what they hold. `staging.rs` has the words with which a
//! stretch tells them what to do.

use super::Game;
use crate::anim::{bearing, locomotion, sit, stride, Loco, Manner, Move};
use crate::beast::Kind;
use crate::cast::{self, Gear, Who};
use crate::doll::{Human, Look, Mood, Stage};
use crate::gesture::Say;
use crate::math::*;
use crate::rig::{bone, Pose, L, R};
use crate::scene::DrawList;
use glam::{Quat, Vec2, Vec3};

/// What someone does all day.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Habit {
    /// Stands about, and now and then does one of these.
    Stand(&'static [Move]),
    Sit,
    /// Does the same thing over and over, with a pause in between: at an anvil, at a shelf.
    Work(Move, f32),
    /// Strolls from one of these spots to the next.
    Stroll(&'static [&'static str]),
    /// Comes along with us.
    Follow,
    /// Has gone down on one knee, and stays there.
    Kneel,
    /// Lies there.
    Lie,
}

/// Nothing in particular.
pub const IDLE: Habit = Habit::Stand(&[Move::Shrug]);

pub struct Folk {
    pub who: Who,
    pub pos: Vec3,
    pub yaw: f32,
    pub body: Human,
    pub home: Vec3,
    pub face: f32,
    pub habit: Habit,
    /// Someone is talking to them.
    pub turn_to: Option<Vec3>,
    /// A move they perform and how much longer.
    pub play: Option<(Move, f32)>,
    /// What their hands do while they speak.
    pub say: Option<Say>,
    /// Seconds into that move.
    at: f32,
    wait: f32,
    leg: usize,
    speed: f32,
    phase: f32,
    /// The way they are on, and how fast. The last point is where they have been sent.
    way: Vec<Vec3>,
    pace: f32,
    /// What they keep an eye on.
    pub heed: Option<Vec3>,
    /// Does not turn to whoever comes near, and has nothing to say.
    pub aloof: bool,
    pub hidden: bool,
    /// A face the story has put on, whatever is being said.
    pub mood: Option<Mood>,
}

impl Folk {
    pub fn new(stage: &Stage, who: Who, pos: Vec3, yaw: f32, seed: f32) -> Folk {
        let kind = Kind::Person(who);
        // By day nobody has a weapon, and at night most have theirs on their back.
        let mut body = Human::new(stage, kind, cast::carries(who), seed);
        body.off = cast::carries_left(who);
        body.drawn = matches!(who, Who::Hal | Who::Wick | Who::Usher | Who::HeadUsher | Who::Snuffer);
        if let Some(h) = cast::height(who) {
            body.size = h / stage.tall(kind);
        }
        Folk {
            who,
            pos,
            yaw,
            body,
            home: pos,
            face: yaw,
            habit: IDLE,
            turn_to: None,
            play: None,
            say: None,
            at: 0.0,
            wait: 2.0 + 9.0 * seed,
            leg: 0,
            speed: 0.0,
            phase: seed,
            way: vec![],
            pace: 1.3,
            heed: None,
            aloof: false,
            hidden: false,
            mood: None,
        }
    }
    /// They belong here now.
    pub fn settle(&mut self, stage: &Stage, pos: Vec3, yaw: f32) {
        (self.pos, self.home, self.yaw, self.face) = (pos, pos, yaw, yaw);
        self.way.clear();
        self.speed = 0.0;
        self.body.settle(stage);
    }
    /// Does this once.
    pub fn does(&mut self, stage: &Stage, m: Move) {
        self.body.cross(0.25);
        self.play = Some((m, stage.moves[m].len));
        self.at = 0.0;
    }
    /// Goes along these points.
    pub fn goes(&mut self, way: Vec<Vec3>, pace: f32) {
        (self.way, self.pace) = (way, pace);
        self.way.reverse();
        if matches!(self.habit, Habit::Sit | Habit::Kneel | Habit::Lie) {
            self.body.cross(0.4);
            self.habit = IDLE;
        }
    }
    /// On the way to somewhere.
    pub fn walks(&self) -> bool {
        !self.way.is_empty()
    }
    pub fn takes(&mut self, g: Option<Gear>) {
        self.body.gear = g;
        self.body.drawn = true;
    }

    /// Name in the script.
    pub fn key(&self) -> &'static str {
        self.who.key()
    }
    /// The hand that has nothing to hold, and whether the other one is free as well.
    fn free_hand(&self) -> (usize, bool) {
        let right = self.body.gear.is_some() && self.body.drawn;
        let left = self.body.off.is_some();
        if right { (L, false) } else { (R, !left) }
    }
    pub fn gesture(&mut self, s: Say) {
        self.body.cross(0.25);
        self.say = Some(s);
    }
}

impl Game {
    pub fn step_folk(&mut self, dt: f32) {
        let hero = self.hero.pos;
        let eye = self.cam.view.pos;
        let wind = self.wind();
        let mut all = std::mem::take(&mut self.folk);
        for (i, f) in all.iter_mut().enumerate() {
            if f.hidden {
                continue;
            }
            // Nobody poses for an empty street. Whoever is on the way somewhere goes on all the same.
            if f.pos.distance(eye) > 160.0 && f.pos.distance(hero) > 160.0 && f.way.is_empty() {
                continue;
            }
            let near = f.pos.distance(hero);
            let close = near < 4.5 && !f.aloof;
            let time = self.time + f.body.seed * 50.0;
            f.at += dt;
            f.wait -= dt;
            if let Some((_, left)) = &mut f.play {
                *left -= dt;
                if *left <= 0.0 {
                    f.play = None;
                    f.at = 0.0;
                    f.body.cross(0.25);
                }
            }
            let still = matches!(f.habit, Habit::Sit | Habit::Kneel | Habit::Lie);
            if f.way.is_empty() {
                if let (Some(t), false) = (f.turn_to, still) {
                    f.yaw = damp_angle(f.yaw, dir_yaw(flat(t - f.pos)), 6.0, dt);
                } else {
                    self.idles(f, i, near, close, dt);
                }
            }
            // Walking there.
            while f.way.last().is_some_and(|p| flat(*p - f.pos).length() < if f.way.len() == 1 { 0.12 } else { 0.5 }) {
                let p = f.way.pop();
                if let (Some(p), true) = (p, f.way.is_empty()) {
                    f.home = p;
                }
            }
            let step = f.way.last().map_or(Vec3::ZERO, |g| flat(*g - f.pos).normalize_or(Vec3::ZERO));
            let before = near < 0.9 && step.dot(flat(hero - f.pos)) > 0.0;
            // We stand where they were going. Then this is near enough.
            if before && f.way.len() == 1 && flat(f.way[0] - f.pos).length() < 1.8 {
                f.way.clear();
                f.home = f.pos;
            }
            let want = if f.way.is_empty() || before { 0.0 } else { f.pace };
            f.speed = damp(f.speed, want, 6.0, dt);
            if f.speed > 0.03 && step != Vec3::ZERO {
                let q = self.world.push_out(f.pos + step * f.speed * dt, 0.22);
                f.pos = Vec3::new(q.x, f.pos.y, q.z);
                f.yaw = damp_angle(f.yaw, dir_yaw(step), 7.0, dt);
            } else if f.way.is_empty() && f.speed < 0.2 && f.turn_to.is_none() && !still && f.home.distance(f.pos) < 0.3 && f.habit != Habit::Follow && f.heed.is_none() && !close {
                f.yaw = damp_angle(f.yaw, f.face, 4.0, dt);
            }
            let floor = self.world.floor(f.pos + Vec3::Y * 0.4);
            f.pos.y = damp(f.pos.y, floor, 15.0, dt.max(1e-3));
            self.poses(f, i, close, time, wind, dt);
        }
        self.folk = all;
    }

    /// What they do when nobody has told them anything.
    fn idles(&mut self, f: &mut Folk, i: usize, near: f32, close: bool, dt: f32) {
        let hero = self.hero.pos;
        match f.habit {
            Habit::Stand(moves) => {
                // Turns to whoever comes near, but not all the way.
                let to = f.heed.or(close.then_some(hero));
                let want = to.map_or(f.face, |t| dir_yaw(flat(t - f.pos)));
                let most = if f.heed.is_some() { PI } else { 1.0 };
                let want = f.face + wrap_angle(want - f.face).clamp(-most, most);
                f.yaw = damp_angle(f.yaw, want, 2.5, dt);
                if f.wait <= 0.0 && f.play.is_none() && !moves.is_empty() {
                    f.wait = self.rng.range(9.0, 19.0);
                    let m = *self.rng.pick(moves);
                    f.does(&self.stage, m);
                }
            }
            Habit::Work(m, pause) => {
                f.yaw = damp_angle(f.yaw, f.face, 4.0, dt);
                if f.wait <= 0.0 && f.play.is_none() {
                    f.does(&self.stage, m);
                    f.wait = f.play.map_or(0.0, |p| p.1) + pause * self.rng.range(0.7, 1.3);
                }
            }
            Habit::Stroll(spots) => {
                if f.wait <= 0.0 && !spots.is_empty() {
                    f.leg += 1;
                    f.wait = self.rng.range(4.0, 11.0);
                    let to = self.world.spot(spots[f.leg % spots.len()]);
                    let way = self.nav.path(&self.world, f.pos, to.pos);
                    f.face = to.yaw;
                    f.goes(way, 1.25);
                }
            }
            Habit::Follow => {
                let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
                let yaw = self.hero.yaw;
                let heel = hero - yaw_dir(yaw) * (0.9 + 0.35 * i as f32) + yaw_dir(yaw - PI * 0.5) * side * 1.3;
                if near > 45.0 {
                    let q = Vec3::new(heel.x, self.world.floor(heel + Vec3::Y), heel.z);
                    f.settle(&self.stage, q, yaw);
                } else if near > 2.8 && f.wait <= 0.0 {
                    // Looks for the way twice a second, and hurries the more the further behind.
                    f.wait = 0.5;
                    let way = self.nav.path(&self.world, f.pos, heel);
                    f.goes(way, (self.hero.speed + 0.7 * (near - 2.0)).clamp(1.4, 7.8));
                    f.habit = Habit::Follow;
                } else if near < 2.8 {
                    f.yaw = damp_angle(f.yaw, dir_yaw(flat(hero - f.pos)), 2.0, dt);
                }
            }
            Habit::Sit | Habit::Kneel | Habit::Lie => f.yaw = damp_angle(f.yaw, f.face, 6.0, dt),
        }
    }

    /// The pose of somebody for this picture.
    fn poses(&mut self, f: &mut Folk, i: usize, close: bool, time: f32, wind: Vec3, dt: f32) {
        let scale = f.body.scale(&self.stage);
        f.phase += f.speed / scale * dt / stride(f.speed / scale);
        let sitting = f.habit == Habit::Sit && f.way.is_empty();
        let hold = self.stage.rig(f.body.kind);
        let talked = self.talk.as_ref().filter(|t| t.with == Some(i));
        let mut pose: Pose = if sitting {
            let mut p = sit(time);
            p.head.x -= 0.18;
            p
        } else if f.habit == Habit::Lie {
            self.stage.moves[Move::Rise].at(0.0)
        } else if f.habit == Habit::Kneel && f.play.is_none() {
            let c = &self.stage.moves[Move::Kneel];
            let mut p = c.at(c.len * 0.5);
            // Spoken to, one looks up in the end.
            let up = talked.map_or(0.0, |t| if t.n > 1 { 1.0 } else { smoothstep(0.7, 2.2, t.t) });
            p.torso.x -= 0.14 * up;
            p.head.x -= 0.50 * up;
            p.lids *= 1.0 - up;
            p
        } else if let Some((m, _)) = f.play {
            let c = &self.stage.moves[m];
            if m == Move::Hammer {
                // Sparks on every blow.
                let before = ((f.at - dt) / c.len).fract() * c.len;
                let now = (f.at / c.len).fract() * c.len;
                if before < c.hit.0 && now >= c.hit.0 {
                    let (_, tip) = f.body.blade(&self.stage);
                    self.fx.sparks(tip, Vec3::Y, Vec3::new(4.0, 1.9, 0.5), 9, 3.0);
                    self.fx.sound("anvil", tip, 0.8);
                }
                c.at(now)
            } else if f.free_hand().1 || matches!(m, Move::Slash1 | Move::Slash2 | Move::Slash3 | Move::Overhead | Move::Touch) {
                c.at(f.at.min(c.len))
            } else {
                // The right hand has something to hold: what the clip does with it, the left one does.
                let own = bearing(hold, Manner::of(f.who), time);
                let mut p = own.split(&c.at(f.at.min(c.len)).mirrored(), 1.0, 0.0);
                (p.hand[R], p.aim[R], p.elbow[R]) = (own.hand[R], own.aim[R], own.elbow[R]);
                p
            }
        } else if f.speed > 0.05 {
            locomotion(&Loco { phase: f.phase, speed: f.speed / scale, dir: Vec2::Y, armed: 0.0, time, ..Loco::default() })
        } else {
            bearing(hold, Manner::of(f.who), time)
        };
        if let Some(mut s) = f.say {
            let (hand, two) = f.free_hand();
            s.over(hold, &mut pose, hand, two);
            f.say = s.step(dt).then_some(s);
        }
        let calm = Mood::of(f.who);
        let said = self.talk.as_ref().filter(|t| t.who == f.key()).map(|t| if t.played { calm.put(t.mood) } else { calm.plus(t.mood) });
        f.body.mood = f.mood.or(said).unwrap_or(calm);
        f.body.look = if talked.is_none() { f.heed.map(|t| t + Vec3::Y * 1.4) } else { None }.or((f.turn_to.is_some() || close).then_some(self.hero.pos + Vec3::Y * 1.55));
        let rot = Quat::from_rotation_y(f.yaw);
        let ground = (!sitting && f.habit != Habit::Lie).then_some(&self.world);
        f.body.act(&self.stage, ground, &pose, f.pos, rot, wind, time, dt.max(1e-4));
    }

    pub fn draw_folk(&self, list: &mut DrawList) {
        for (i, f) in self.folk.iter().enumerate() {
            if f.hidden || f.pos.distance(list.view.pos) > 160.0 {
                continue;
            }
            // Whoever steps before the lens is there, but does not stand in the way.
            let fade = if self.quiet() { 0.0 } else { self.cam.aside(f.pos + Vec3::Y * 1.2, 0.35, self.hero.pos + Vec3::Y * 1.3, 0.35) };
            f.body.draw(&self.stage, 10 + i as u32, &Look { dissolve: -fade, ..Look::default() }, list);
            list.push.push(f.pos.extend(0.5));
        }
    }

    /// Head of someone, for markers above it.
    pub fn folk_head(&self, i: usize) -> Vec3 {
        let f = &self.folk[i];
        f.body.joint(bone::HEAD) + Vec3::Y * 0.42 * f.body.size
    }
}
