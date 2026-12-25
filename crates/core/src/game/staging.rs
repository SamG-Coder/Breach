//! The words with which a stretch tells its story: who stands where, who goes where, what happens
//! next. Everybody is named by [`Who`], every place by its spot.
//!
//! ```ignore
//! g.stand(Who::Dom, "desk dom", IDLE);          // puts him there
//! g.seat(Who::Nell, "desk nell");               // sits down
//! g.send(Who::Tam, "reception", 1.4);           // goes there; g.there(Who::Tam) says when
//! g.seat_hero("desk you");  g.stand_hero();
//! g.chat("mon_day dom hello");                  // a conversation from the script
//! g.band(Breed::Blot, 1, 3, "blots 2", 4.0);    // a fight; g.left() counts who still stands
//! g.open("desk", "mon");                        // a window; its end comes as the cue "done desk"
//! ```

use super::data::Breed;
use super::flow::Goal;
use super::foe::{State, BAND};
use super::folk::{Folk, Habit};
use super::hero::Act;
use super::week::PROMISES;
use super::Game;
use crate::anim::Move;
use crate::cast::{Gear, Who};
use crate::math::*;
use glam::Vec3;

impl Game {
    // ------------------------------------------------------------ People

    /// Where in `folk` somebody is.
    pub fn person(&self, who: Who) -> Option<usize> {
        self.folk.iter().position(|f| f.who == who)
    }
    /// Where somebody is, for a goal. Whoever is not here is where we are.
    pub fn where_is(&self, who: Who) -> Vec3 {
        self.person(who).map_or(self.hero.pos, |i| self.folk[i].pos)
    }
    /// Puts somebody on a spot, doing something there. If they are about already, they are there now.
    pub fn stand(&mut self, who: Who, spot: &str, habit: Habit) -> usize {
        let s = self.world.spot(spot);
        let i = self.put_at(who, s.pos, s.yaw);
        self.folk[i].habit = habit;
        i
    }
    pub fn seat(&mut self, who: Who, spot: &str) -> usize {
        self.stand(who, spot, Habit::Sit)
    }
    /// The same anywhere.
    pub fn put_at(&mut self, who: Who, pos: Vec3, yaw: f32) -> usize {
        let pos = pos.with_y(self.world.floor(pos + Vec3::Y * 0.6));
        match self.person(who) {
            Some(i) => {
                self.folk[i].settle(&self.stage, pos, yaw);
                self.folk[i].hidden = false;
                i
            }
            None => {
                let seed = (0.13 + who as usize as f32 * 0.37).fract();
                self.folk.push(Folk::new(&self.stage, who, pos, yaw, seed));
                self.folk.len() - 1
            }
        }
    }
    /// More than one of the same kind: a crowd, passers-by.
    pub fn extra(&mut self, who: Who, pos: Vec3, yaw: f32, habit: Habit) -> usize {
        let pos = pos.with_y(self.world.floor(pos + Vec3::Y * 0.6));
        let seed = self.rng.f();
        let mut f = Folk::new(&self.stage, who, pos, yaw, seed);
        (f.habit, f.aloof) = (habit, true);
        self.folk.push(f);
        self.folk.len() - 1
    }
    /// Gone, as if never here.
    pub fn leave(&mut self, who: Who) {
        if self.talk.is_none() {
            self.folk.retain(|f| f.who != who);
        } else if let Some(i) = self.person(who) {
            // Somebody may be talking to whoever has a higher number.
            self.folk[i].hidden = true;
        }
    }
    /// Goes to a spot, at so many metres a second, and stays there.
    pub fn send(&mut self, who: Who, spot: &str, pace: f32) {
        let s = self.world.spot(spot);
        self.send_to(who, s.pos, s.yaw, pace);
    }
    pub fn send_to(&mut self, who: Who, to: Vec3, yaw: f32, pace: f32) {
        let Some(i) = self.person(who) else { return };
        let way = self.nav.path(&self.world, self.folk[i].pos, to);
        let f = &mut self.folk[i];
        (f.home, f.face) = (to, yaw);
        f.goes(way, pace);
    }
    /// Has arrived, or is not here at all.
    pub fn there(&self, who: Who) -> bool {
        self.person(who).is_none_or(|i| !self.folk[i].walks())
    }
    pub fn follow(&mut self, who: Who) {
        if let Some(i) = self.person(who) {
            self.folk[i].habit = Habit::Follow;
        }
    }
    /// Does something once: a wave, a shrug.
    pub fn act(&mut self, who: Who, m: Move) {
        if let Some(i) = self.person(who) {
            self.folk[i].does(&self.stage, m);
        }
    }
    /// Takes something in the right hand, or puts it away.
    pub fn holds(&mut self, who: Who, g: Option<Gear>) {
        if let Some(i) = self.person(who) {
            self.folk[i].takes(g);
        }
    }
    /// Looks at something from now on, or at nothing in particular.
    pub fn looks(&mut self, who: Who, at: Option<Vec3>) {
        if let Some(i) = self.person(who) {
            self.folk[i].heed = at;
        }
    }

    // ------------------------------------------------------------ Whoever plays

    /// Stands somebody else on a spot: us, with the camera behind.
    pub fn place(&mut self, spot: &str) {
        let s = self.world.spot(spot);
        self.place_at(s.pos, s.yaw);
    }
    pub fn place_at(&mut self, pos: Vec3, yaw: f32) {
        let pos = pos.with_y(self.world.floor(pos + Vec3::Y * 0.6));
        self.hero.place(pos, yaw);
        self.hero.go(Act::Free, 0.0);
        self.dress();
        self.cam.jump(pos, yaw);
        self.addie.jump(pos + Vec3::Y * 1.8);
    }
    pub fn seat_hero(&mut self, spot: &str) {
        self.place(spot);
        self.hero.go(Act::Sit, 0.0);
    }
    /// Sits down where one is standing, without a cut.
    pub fn sit_down(&mut self, spot: &str) {
        let s = self.world.spot(spot);
        self.hero.pos = s.pos;
        self.hero.yaw = s.yaw;
        self.hero.vel = Vec3::ZERO;
        self.hero.go(Act::Sit, 0.35);
    }
    pub fn stand_hero(&mut self) {
        if matches!(self.hero.act, Act::Sit | Act::Lie | Act::Led) {
            self.hero.go(Act::Free, 0.4);
        }
    }
    pub fn spot(&self, name: &str) -> Vec3 {
        self.world.spot(name).pos
    }
    /// Are we within `r` metres of a spot?
    pub fn near(&self, spot: &str, r: f32) -> bool {
        flat(self.spot(spot) - self.hero.pos).length() < r
    }

    // ------------------------------------------------------------ Fights

    /// Calls `n` of a breed to a spot, `r` metres wide. They belong together: whoever is seen by one
    /// is seen by all.
    pub fn band(&mut self, b: Breed, lvl: u32, n: usize, spot: &str, r: f32) {
        let s = self.world.spot(spot);
        for i in 0..n {
            let a = i as f32 / n.max(1) as f32 * TAU + self.rng.range(-0.3, 0.3);
            let o = if n == 1 { Vec3::ZERO } else { yaw_dir(a) * r * self.rng.range(0.5, 1.0) };
            // Nobody begins a fight beside the bridge or on a roof.
            let level = |p: Vec3| p.with_y(self.world.floor(p + Vec3::Y * 1.2));
            let near = [1.0, 0.7, 0.45, 0.2, 0.0].map(|k| level(self.world.push_out(s.pos + o * k, 0.8)));
            let p = near.into_iter().find(|p| (p.y - s.pos.y).abs() < 2.0).unwrap_or(s.pos);
            let yaw = s.yaw + self.rng.range(-0.6, 0.6);
            self.spawn(b, lvl, p, yaw, BAND);
        }
    }
    /// How many of them still stand.
    pub fn left(&self) -> usize {
        self.foes.iter().filter(|f| f.alive() && !f.ours).count()
    }
    /// The same goal, wherever the nearest of them is: nobody has to look for the last one.
    pub fn who_is_left(&self, goal: Goal) -> Goal {
        let me = self.hero.pos;
        let near = self.foes.iter().filter(|f| f.alive() && !f.ours && f.state != State::Sleep).min_by(|a, b| a.pos.distance(me).total_cmp(&b.pos.distance(me)));
        match near {
            Some(f) => goal.at(f.pos),
            None => goal,
        }
    }
    /// One great one on a spot, asleep until [`Game::wake`].
    pub fn great(&mut self, b: Breed, lvl: u32, spot: &str) {
        let s = self.world.spot(spot);
        let i = self.spawn(b, lvl, s.pos, s.yaw, BAND);
        self.foes[i].set(State::Sleep);
        self.foes[i].still = true;
    }
    pub fn foe(&self, b: Breed) -> Option<usize> {
        self.foes.iter().position(|f| f.breed == b && !f.ours)
    }
    /// The fight with a great one begins: its card, the lock, a circle to stay in if `r` is not 0.
    pub fn wake(&mut self, b: Breed, r: f32) {
        let Some(i) = self.foe(b) else { return };
        let f = &mut self.foes[i];
        f.begin();
        f.wait(1.9);
        let (id, p) = (f.id, f.pos);
        if r > 0.0 {
            self.arena = Some((p, r));
        }
        self.cam.yaw = dir_yaw(flat(p - self.hero.pos));
        if self.keep_eyes {
            self.hero.lock = Some(id);
        }
        let info = b.info();
        self.emit(|j| {
            j.str("e", "boss").str("n", info.name).str("s", info.sub).str("odds", info.odds).num("d", 3.2);
        });
        self.fx.ui("boss");
        self.week.name(info.name);
    }
    /// The caption of a fight, while one is already moving: "a v. b".
    pub fn versus(&mut self, a: &str, b: &str) {
        let a = self.fill(a);
        self.emit(|j| {
            j.str("e", "case").str("a", &a).str("b", b);
        });
    }
    /// And how it ended: settled, adjourned, breached, removed.
    pub fn finding(&mut self, how: &str) {
        self.emit(|j| {
            j.str("e", "finding").str("t", how);
        });
    }
    /// Everybody who means harm is gone, and so is what they have thrown.
    pub fn end_fight(&mut self) {
        self.foes.retain(|f| f.ours);
        self.shots.clear();
        self.falls.clear();
        self.waves.clear();
        self.arena = None;
        self.hero.lock = None;
    }

    // ------------------------------------------------------------ What comes of it

    /// Something is brought along for tonight: the toast says what it does.
    pub fn perk(&mut self, k: &str, n: u32) {
        self.week.gain_perk(k, n);
        let text = super::windows::perk_text(k);
        self.toast("perk", "Tonight", text);
    }
    /// One's word is given. A small seal clicks in the corner, and nobody says anything about it.
    pub fn promise(&mut self, k: &str) {
        if self.week.promise(k) {
            self.seal(k, "");
        }
    }
    pub fn keep_word(&mut self, k: &str) {
        if self.week.keep(k) {
            self.seal(k, "kept");
        }
    }
    pub fn break_word(&mut self, k: &str) {
        if self.week.break_(k) {
            self.seal(k, "broken");
        }
    }
    fn seal(&mut self, k: &str, how: &str) {
        let n = PROMISES.iter().position(|p| p.0 == k).map_or(0, |i| i + 1) as u32;
        self.emit(|j| {
            j.str("e", "seal").int("n", n);
            if !how.is_empty() {
                j.str("how", how);
            }
        });
        self.fx.ui("seal");
    }
    /// To eleven million people at once. `by` is `tallowgate` if the studio says it, else nothing.
    pub fn announce(&mut self, t: &str, x: &str, by: &str) {
        let x = self.fill(x);
        self.emit(|j| {
            j.str("e", "world").str("t", t).str("x", &x).num("d", 8.0);
            if !by.is_empty() {
                j.str("by", by);
            }
        });
        self.fx.ui("message");
    }
    /// What teaches: it waits on the page until nobody is after us. `k` is `level`, `thing`, `rule`.
    pub fn card(&mut self, k: &str, t: &str, x: &str) {
        self.week.name(t);
        self.emit(|j| {
            j.str("e", "card").str("k", k).str("t", t).str("x", x);
        });
    }
    /// Words over the picture: a place and a time, or black.
    pub fn caption(&mut self, k: &str, t: &str, x: &str, secs: f32) {
        self.emit(|j| {
            j.str("e", "caption").str("k", k).str("t", t).str("x", x).num("d", secs);
        });
    }
}

// ------------------------------------------------------------ For tests

#[cfg(test)]
pub(crate) use trial::{field, run};

#[cfg(test)]
mod trial {
    use super::super::{Btn, Game, Input};
    use crate::doll::Stage;
    use crate::scene::Library;
    use crate::terrain::Terrain;
    use crate::world::World;

    /// The whole world and nobody in it, on the meadow of Landfall, with a weapon.
    pub(crate) fn field() -> Game {
        let mut g = Game::new(World::build(Terrain::generate(), &mut Library::default()), Stage::bare());
        g.week.set("armed");
        g
    }
    /// Lets time go by, with these buttons pressed in the first picture.
    pub(crate) fn run(g: &mut Game, secs: f32, keys: &[Btn]) {
        let dt = 1.0 / 60.0;
        for i in 0..(secs / dt).ceil() as i32 {
            let mut k = Input::default();
            if i == 0 {
                keys.iter().for_each(|b| k.press(*b));
            }
            g.update(dt, k);
        }
    }
}
