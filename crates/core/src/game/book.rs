//! Everything about oneself, for the key that opens it, and the map.

use super::data::*;
use super::json::{object, J};
use super::skills;
use super::week::Verdict;
use super::windows::yes;
use super::Game;
use crate::math::*;
use crate::sets;

impl Game {
    pub(super) fn book(&mut self, rest: &str) -> String {
        let (word, arg) = rest.split_once(' ').unwrap_or((rest, ""));
        match word {
            "stat" => yes(arg.parse().is_ok_and(|i| self.spend(i))),
            "unstat" => yes(arg.parse().is_ok_and(|i| self.unspend(i))),
            "art" => {
                let (key, slot) = arg.split_once(' ').unwrap_or((arg, ""));
                yes(self.put_art(key, slot.parse().ok()))
            }
            "done" => {
                self.win.fresh = [0; STATS.len()];
                if self.is_up("book") {
                    self.close();
                }
                yes(true)
            }
            _ => self.book_json(),
        }
    }
    /// A point for one of the six.
    fn spend(&mut self, i: usize) -> bool {
        let ok = i < STATS.len() && self.sheet.points > 0;
        if ok {
            let before = self.sheet.max_hp();
            self.sheet.points -= 1;
            self.sheet.stats[i] += 1;
            self.win.fresh[i] += 1;
            self.hero.hp += self.sheet.max_hp() - before;
            self.fx.ui("pick");
        }
        ok
    }
    /// And back, as long as the book is open.
    fn unspend(&mut self, i: usize) -> bool {
        let ok = i < STATS.len() && self.win.fresh[i] > 0;
        if ok {
            self.sheet.points += 1;
            self.sheet.stats[i] -= 1;
            self.win.fresh[i] -= 1;
            self.hero.hp = self.hero.hp.min(self.sheet.max_hp());
            self.fx.ui("pick");
        }
        ok
    }
    /// Lays an art on a key, or takes it off if there is none. Whatever lay there changes places with it.
    fn put_art(&mut self, key: &str, slot: Option<usize>) -> bool {
        let Some(e) = skills::entry(key).filter(|e| e.art.is_some() && self.skill(e.key) > 0) else { return false };
        let old = self.sheet.arts.iter().position(|a| *a == Some(e.key));
        match slot {
            Some(s) if s < 4 => {
                let there = self.sheet.arts[s];
                if let Some(o) = old {
                    self.sheet.arts[o] = there;
                    self.hero.cools.swap(o, s);
                }
                self.sheet.arts[s] = Some(e.key);
            }
            Some(_) => return false,
            None => {
                let Some(o) = old else { return false };
                self.sheet.arts[o] = None;
            }
        }
        self.fx.ui("pick");
        true
    }

    fn book_json(&self) -> String {
        let (s, w) = (&self.sheet, &self.week);
        let weapon = self.weapon();
        let stats: Vec<String> = STATS
            .iter()
            .zip(s.stats)
            .map(|(t, n)| {
                object(|j| {
                    j.str("k", t.0).str("t", t.1).str("x", t.2).int("n", n);
                })
            })
            .collect();
        let known: Vec<String> = s
            .skills
            .iter()
            .filter_map(|k| Some((k, skills::entry(k.key)?)))
            .map(|(k, e)| {
                let goal = skills::GROWS.get(k.lvl as usize - 1).copied();
                object(|j| {
                    j.str("k", e.key).str("n", e.name).int("lvl", k.lvl).num("use", goal.map_or(1.0, |g| saturate(k.good as f32 / g as f32))).yes("art", e.art.is_some());
                    match s.arts.iter().position(|a| *a == Some(e.key)) {
                        Some(i) => j.int("slot", i as u32),
                        None => j.raw("slot", "null"),
                    };
                    j.str("x", e.text);
                })
            })
            .collect();
        let things: Vec<String> = THINGS
            .iter()
            .filter(|t| s.has(**t) > 0)
            .map(|t| {
                object(|j| {
                    j.str("k", t.key()).str("t", t.name()).str("x", t.text()).int("n", s.has(*t));
                })
            })
            .collect();
        let notes: Vec<String> = w
            .notes
            .iter()
            .map(|n| {
                object(|j| {
                    j.str("t", &n.0).str("x", &n.1);
                })
            })
            .collect();
        let friends: Vec<String> = w.friends().map(|(k, n)| format!("[{},{},{n}]", super::json::quote(k), super::json::quote(&self.name_of(k)))).collect();
        let right = w.cases.iter().filter(|c| c.1 == Verdict::Right).count();
        object(|j: &mut J| {
            j.str("name", &w.over_head()).str("badge", &w.badge).int("lvl", s.lvl).int("xp", s.xp).int("need", xp_for(s.lvl)).int("points", s.points).int("coin", s.coin).int("pay", w.pay);
            j.num("hp", self.hero.hp.max(0.0)).num("hpm", s.max_hp()).num("atk", self.atk().round()).str("origin", w.origin.trade().name).str("disc", w.disc.trade().key).list("stats", &stats);
            j.obj("weapon", |j| {
                j.str("k", &format!("{}{}", w.disc.trade().key, s.tier)).str("t", weapon.name).str("x", weapon.text).int("plus", s.plus).num("atk", weapon.atk + 2.5 * s.plus as f32);
            });
            j.list("skills", &known).int("slots", 4).list("things", &things).raw("oaths", "[]").strs("titles", &s.titles).list("notes", &notes).list("friends", &friends);
            j.raw("cases", &format!("[{right},{}]", w.cases.len() - right));
        })
    }

    pub(super) fn map_json(&self) -> String {
        let p = self.hero.pos;
        let (corner, side) = super::hud::SHEET;
        let mut marks = vec![];
        let mut mark = |k: &str, at: glam::Vec3, t: &str, on: bool| {
            marks.push(object(|j| {
                j.str("k", k).num("x", at.x).num("z", at.z).str("t", t).yes("on", on);
            }));
        };
        if let Some(g) = self.goal.at.filter(|g| !sets::inside(*g)) {
            mark("goal", g, &self.goal.task, true);
        }
        for (key, spot, name) in [("landfall", "blots 1", "Landfall"), ("toll", "toll keeper", "Tollbridge"), ("threshold", "square", "Threshold"), ("paperwood", "paperwood deep", "Paperwood"), ("cut", "cut duel", "The Cut"), ("archive", "archive mouth", "The Archive"), ("avenue", "avenue mid", "The Long Avenue"), ("worldsend", "worlds end", "World's End")] {
            mark("name", self.spot(spot), name, self.week.flag(&format!("been {key}")));
        }
        for f in self.folk.iter().filter(|f| !f.hidden && !f.aloof && !sets::inside(f.pos)) {
            mark("person", f.pos, &self.name_of(f.key()), true);
        }
        let place = self.place_name();
        object(|j| {
            j.num("x", p.x).num("z", p.z).num("yaw", wrap_angle(self.hero.yaw)).num("x0", corner.x).num("z0", corner.y).num("side", side).yes("inside", sets::inside(p));
            j.list("marks", &marks).list("trail", &[Game::flat_json(p)]).str("t", place).str("sub", "");
        })
    }
}
