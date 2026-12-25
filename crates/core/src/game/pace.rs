//! A player with a stopwatch: plays the whole week through buttons and commands, as a page would, and
//! writes down how long everything took. `cg test the_week_can_be_played -- --nocapture` prints the
//! table.
//!
//! Still thin: it reads nothing, fights plainly, and is only asked to get to the end. The numbers of
//! `docs/DESIGN.md`, section 9, are for when the stretches are more than their skeletons.

use super::data::Area;
use super::flow::ORDER;
use super::hero::Act;
use super::staging::field;
use super::{Btn, Game, Input};
use crate::math::*;
use glam::{Vec2, Vec3};

/// How long a picture takes for this player.
const DT: f32 = 1.0 / 30.0;

#[derive(Default)]
pub struct Player {
    /// The way to wherever, from here on, and where it leads.
    way: Vec<Vec3>,
    to: Vec3,
    /// Seconds until the way is looked for again, until something is pressed again, and without
    /// getting anywhere.
    look: f32,
    press: f32,
    stuck: f32,
    was: Vec3,
    /// Seconds in which there was nothing to do, now and at the most.
    idle: f32,
    pub longest: f32,
    /// Was the guard up in the last picture?
    guard: bool,
}

impl Player {
    /// One picture: looks, thinks, presses.
    pub fn step(&mut self, g: &mut Game) {
        self.press -= DT;
        self.look -= DT;
        // Points are for spending: strength, health, breath, in turns.
        while g.sheet.points > 0 {
            let i = [2, 0, 2, 1][g.sheet.points as usize % 4];
            g.command(&format!("book stat {i}"));
        }
        let mut k = Input::default();
        let waits = if let Some(name) = g.up.as_ref().map(|u| u.name) {
            if self.press <= 0.0 {
                self.press = 0.5;
                window(g, name);
            }
            false
        } else if g.talk.is_some() {
            if self.press <= 0.0 && g.talk.as_ref().is_some_and(|t| t.done()) {
                self.press = 0.4;
                if g.command("choose 0") == "false" {
                    g.command("next");
                }
            }
            false
        } else if g.dead.is_some() {
            g.command("dead go");
            false
        } else if g.quiet() || !matches!(g.hero.act, Act::Free | Act::Guard | Act::Swing(_) | Act::Dodge | Act::Heavy) {
            // Sitting somewhere, one may still press what there is to press.
            if g.reach().is_some() && self.press <= 0.0 {
                self.press = 0.6;
                k.press(Btn::Use);
            }
            true
        } else if g.danger() {
            self.fight(g, &mut k);
            false
        } else {
            self.walk(g, &mut k)
        };
        self.idle = if waits { self.idle + DT } else { 0.0 };
        self.longest = self.longest.max(self.idle);
        g.update(DT, k);
    }

    /// Which way to push the stick to go in a direction of the world.
    fn stick(g: &Game, d: Vec3) -> Vec2 {
        let foe = g.hero.lock.and_then(|id| g.foes.iter().find(|f| f.id == id));
        let yaw = foe.filter(|_| !g.hero.sprint).map_or(g.cam.yaw, |f| dir_yaw(f.pos - g.hero.pos));
        let d = flat(d).normalize_or(Vec3::ZERO);
        Vec2::new(d.dot(yaw_dir(yaw - PI * 0.5)), d.dot(yaw_dir(yaw)))
    }

    /// Goes where the story wants us. True if it wants us nowhere.
    fn walk(&mut self, g: &mut Game, k: &mut Input) -> bool {
        let near = g.reach().map(|r| r.1);
        let Some(goal) = g.goal.at else {
            if near.is_some() && self.press <= 0.0 {
                self.press = 0.8;
                k.press(Btn::Use);
            }
            return near.is_none();
        };
        // Whatever can be pressed close to where we should be is what is meant.
        if near.is_some_and(|p| flat(p - goal).length() < 3.0) && self.press <= 0.0 {
            self.press = 0.8;
            k.press(Btn::Use);
            return false;
        }
        let me = g.hero.pos;
        if self.look <= 0.0 || self.to.distance(goal) > 2.0 {
            (self.look, self.to) = (6.0, goal);
            self.way = g.nav.path(&g.world, me, goal);
        }
        while self.way.len() > 1 && flat(self.way[0] - me).length() < 1.1 {
            self.way.remove(0);
        }
        let to = self.way.first().copied().unwrap_or(goal);
        k.mv = Player::stick(g, to - me);
        k.press(Btn::Run);
        // Something is in the way: a step to the side, and look again.
        if me.distance(self.was) < 0.02 {
            self.stuck += DT;
            if self.stuck > 1.0 {
                k.mv = Vec2::new((g.real * 3.0).sin(), (g.real * 2.0).cos());
                self.look = 0.0;
            }
            if self.stuck > 2.5 {
                self.stuck = 0.0;
                k.press(Btn::Jump);
            }
        } else {
            self.stuck = 0.0;
        }
        self.was = me;
        false
    }

    fn fight(&mut self, g: &mut Game, k: &mut Input) {
        let me = g.hero.pos;
        let Some(f) = g.foes.iter().filter(|f| f.hostile() && f.aware).min_by(|a, b| a.pos.distance(me).total_cmp(&b.pos.distance(me))) else { return };
        let to = flat(f.pos - me);
        let gap = to.length() - f.radius();
        // The next blow that will land here.
        let coming = g.foes.iter().filter(|f| f.after_hero() && !f.struck).filter_map(|f| {
            let b = f.current()?;
            let r = match b.area {
                Area::Circle { r, ahead } => r + ahead,
                Area::Cone { r, .. } => r,
                Area::Lane { len, .. } => len,
            } + b.lunge
                + f.radius();
            let t = f.times(&g.stage).0 - f.t;
            (flat(f.pos - me).length() < r + 0.6 && t > 0.0).then_some((t, b.parry, f.pos))
        });
        let coming = coming.min_by(|a, b| a.0.total_cmp(&b.0));
        let guard = match coming {
            Some((t, true, _)) => t < 0.13,
            Some((t, false, p)) => {
                if t < 0.16 && self.press <= 0.0 {
                    self.press = 0.5;
                    k.mv = Player::stick(g, flat(me - p).cross(Vec3::Y));
                    k.press(Btn::Dodge);
                }
                false
            }
            None => false,
        };
        if guard {
            k.press(Btn::Guard);
        } else if g.hero.hp < g.sheet.max_hp() * 0.4 && self.press <= 0.0 && coming.is_none() {
            self.press = 1.2;
            k.press(Btn::Draught);
        } else if gap > 1.4 {
            k.mv = Player::stick(g, to);
        } else if self.press <= 0.0 && coming.is_none_or(|c| c.0 > 0.45) {
            self.press = 0.30;
            k.mv = Player::stick(g, to) * 0.3;
            k.press(Btn::Attack);
        }
        self.guard = guard;
    }
}

/// What this player does with a window: the first thing that ends it.
fn window(g: &mut Game, name: &str) {
    match name {
        "phone" => {
            if g.command("phone next").contains("\"more\":true") {
                return;
            }
            g.command("phone answer 0");
            if g.win.phone.as_ref().is_some_and(|p| p.shown < p.rows.len()) {
                return;
            }
        }
        "slots" => {
            let who = g.win.lunch.as_ref().and_then(|l| l.rows.first()).map(|r| r.who);
            if let Some(w) = who {
                g.command(&format!("slots pick {w}"));
                return;
            }
        }
        _ => {}
    }
    g.command(&format!("{name} done"));
}

#[test]
fn the_week_can_be_played() {
    let mut g = field();
    g.command("new");
    // Nobody measures the fighting here: that is what `docs/FIGHTING.md` is for.
    g.command("set ease 0");
    let mut p = Player::default();
    // Minutes in each stretch, and the longest time without anything to do.
    let mut table: Vec<(f32, f32)> = vec![(0.0, 0.0); ORDER.len()];
    let mut since = 0.0;
    let mut at = (0, String::new());
    while g.week.part + 1 < ORDER.len() || g.turn.is_some() {
        let i = g.week.part;
        p.step(&mut g);
        g.events();
        table[i].0 += DT / 60.0;
        table[i].1 = table[i].1.max(p.longest);
        let now = (g.week.part, g.step_key());
        if now != at {
            if now.0 != at.0 {
                p.longest = 0.0;
            }
            (at, since) = (now, 0.0);
        }
        since += DT;
        assert!(since < 400.0, "stuck in {} at {}: {} (at {:?}, we are at {:.1} in {:?}, foes {:?}, up {:?}, talk {:?})", ORDER[at.0].key, at.1, g.goal.task, g.goal.at, g.hero.pos, g.hero.act, g.foes.iter().map(|f| (f.breed.key(), f.state, f.pos, f.hp as i32)).collect::<Vec<_>>(), g.up.as_ref().map(|u| u.name), g.talk.as_ref().map(|t| &t.text));
    }
    let sum: f32 = table.iter().map(|t| t.0).sum();
    println!("{:12} {:>7} {:>9}", "", "minutes", "idle, s");
    for (t, part) in table.iter().zip(ORDER) {
        println!("{:12} {:7.1} {:9.1}", part.key, t.0, t.1);
    }
    println!("{:12} {sum:7.1}   {} of the forty-five", "all of it", g.week.named.len());
    // Whatever a stretch says it leaves behind is really there in the end.
    for f in ["armed", "served", "notch", "met quiet", "knows quiet", "knows wick", "knows regards", "the oath", "erased", "relieved"] {
        assert!(g.week.flag(f), "nobody has seen to {f}");
    }
}
