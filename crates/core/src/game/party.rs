//! Friends who fight at one's side. In the world they are the same thing as creatures, with the flag
//! `ours`: they have blows, health and a mind of their own (`foe.rs`). Here is who is with us, what
//! happens when one of them goes down, and how they part.
//!
//! Still thin: whom the great one is looking at (the *eye* of `docs/FIGHTING.md`), and what each of
//! them can do that nobody else can.

use super::data::Breed;
use super::foe::State;
use super::Game;
use crate::cast::Who;
use crate::math::*;
use glam::Vec3;

pub struct Member {
    pub who: Who,
    /// Which of the creatures.
    pub id: u32,
    /// Seconds until they are on their feet again; 0 if they are.
    pub down: f32,
}

#[derive(Default)]
pub struct Party {
    pub members: Vec<Member>,
}

impl Party {
    pub fn clear(&mut self) {
        self.members.clear();
    }
    pub fn has(&self, who: Who) -> bool {
        self.members.iter().any(|m| m.who == who)
    }
}

/// How long somebody sits there and catches their breath.
const DOWN: f32 = 12.0;

/// Who fights how. Nobody else does.
fn breed(who: Who) -> Option<Breed> {
    Some(match who {
        Who::Quiet => Breed::Quiet,
        Who::Wick => Breed::Wick,
        Who::Regards => Breed::Regards,
        _ => return None,
    })
}

impl Game {
    /// Somebody comes along and fights with us. If they stand here already, they do so from there.
    pub fn join(&mut self, who: Who, at: Vec3) {
        let Some(b) = breed(who).filter(|_| !self.party.has(who)) else { return };
        let (at, yaw) = match self.person(who) {
            Some(i) => {
                let f = self.folk.remove(i);
                (f.pos, f.yaw)
            }
            None => (at, dir_yaw(flat(self.hero.pos - at))),
        };
        let lvl = self.sheet.lvl;
        let i = self.spawn(b, lvl, at, yaw, usize::MAX);
        let f = &mut self.foes[i];
        (f.ours, f.spared) = (true, true);
        let id = f.id;
        self.party.members.push(Member { who, id, down: 0.0 });
    }
    /// They stop fighting and stand where they are, as people one can talk to.
    pub fn part_with(&mut self, who: Who) {
        let Some(k) = self.party.members.iter().position(|m| m.who == who) else { return };
        let m = self.party.members.remove(k);
        if let Some(i) = self.foes.iter().position(|f| f.id == m.id) {
            let f = self.foes.remove(i);
            self.put_at(who, f.pos, f.yaw);
        }
    }

    pub(super) fn step_party(&mut self, dt: f32) {
        let mut members = std::mem::take(&mut self.party.members);
        let calm = !self.danger();
        for m in &mut members {
            let Some(f) = self.foes.iter_mut().find(|f| f.id == m.id) else { continue };
            if m.down > 0.0 {
                // In peace one gets one's breath back sooner.
                m.down -= dt * if calm { 3.0 } else { 1.0 };
                f.set(State::Show(crate::anim::Move::Kneel));
                f.t = 0.6;
                if m.down <= 0.0 {
                    f.hp = f.max * 0.5;
                    f.set(State::Idle);
                }
            } else if f.hp <= 1.5 {
                m.down = DOWN;
                let p = f.pos;
                self.fx.sound("collapse", p, 0.7);
            } else if calm {
                f.hp = (f.hp + f.max * 0.05 * dt).min(f.max);
            }
        }
        self.party.members = members;
    }
}
