//! What the page can ask for: one line of text each, answered in JSON. The first word is the name of
//! a window, or one of the few words below. The contract is `docs/PROTOCOL.md`.

use super::flow::{part, ORDER};
use super::hero::{Act, Sheet};
use super::json::object;
use super::talk::Do;
use super::week::Week;
use super::windows::yes;
use super::Game;
use crate::math::*;
use glam::Vec3;

impl Game {
    pub fn command(&mut self, line: &str) -> String {
        let (k, arg) = line.split_once(' ').unwrap_or((line, ""));
        let arg = arg.trim();
        let on = arg == "1";
        match k {
            // Conversations and scenes.
            "next" => yes(self.talk_next()),
            "choose" => yes(arg.parse().is_ok_and(|i| self.talk_pick(i))),
            "skip" => yes(self.skip()),
            "dead" => {
                let lying = self.dead.is_some();
                if arg == "go" {
                    self.up_again();
                }
                yes(lying)
            }
            // The week.
            "title" => {
                self.show_title(on);
                yes(true)
            }
            "new" => {
                self.show_title(false);
                self.new_week();
                yes(true)
            }
            "load" => {
                self.show_title(false);
                yes(self.restore(arg))
            }
            "store" => super::json::quote(&self.store()),
            "part" => {
                let (p, step) = arg.split_once(' ').unwrap_or((arg, ""));
                let i = part(p).filter(|i| step.is_empty() || ORDER[*i].steps.contains(&step));
                if let Some(i) = i {
                    self.show_title(false);
                    self.jump_to(i, step);
                }
                yes(i.is_some())
            }
            "parts" => {
                let all: Vec<String> = ORDER
                    .iter()
                    .map(|p| {
                        object(|j| {
                            j.str("k", p.key).str("day", p.day.name()).str("t", p.title).strs("steps", p.steps);
                        })
                    })
                    .collect();
                format!("[{}]", all.join(","))
            }
            // The page itself.
            "pause" => {
                self.paused = on;
                yes(true)
            }
            // Somebody is being shown a key.
            "lull" => {
                self.lull = if on { 5.0 } else { 0.0 };
                yes(true)
            }
            "set" => {
                let (what, v) = arg.split_once(' ').unwrap_or((arg, ""));
                yes(self.setting(what, v.parse().unwrap_or(1.0)))
            }
            _ => self.window(k, arg).unwrap_or_else(|| "null".into()),
        }
    }

    fn setting(&mut self, what: &str, v: f32) -> bool {
        match what {
            // 0 gentle, 1 as intended, 2 sharp.
            "ease" => (self.harm, self.mercy) = [(0.5, 1.5), (1.0, 1.0), (1.4, 0.8)][(v as usize).min(2)],
            "relax" => self.generous = if v > 0.5 { 1.5 } else { 1.0 },
            "numbers" => self.numbers = v > 0.5,
            "flash" => self.flashes = v > 0.5,
            "eyes" => self.keep_eyes = v > 0.5,
            "shake" => self.cam.sway = v.clamp(0.0, 1.0),
            // Reduced motion.
            "still" => self.cam.sway = if v > 0.5 { 0.0 } else { 1.0 },
            "fov" => self.cam.wide = v.clamp(0.7, 1.4),
            "peril" => self.peril = (v as usize).min(2),
            "patience" => self.patience = v.clamp(0.5, 4.0),
            "light" => self.light = v.clamp(0.6, 1.6),
            // The meeting asks for these when it begins.
            "ring" | "marks" | "slowly" | "lag" => {
                self.said.insert(format!("set {what}"), v);
            }
            _ => return false,
        }
        true
    }
    /// A setting that only one window cares about.
    pub fn set_to(&self, what: &str) -> f32 {
        self.said.get(&format!("set {what}")).copied().unwrap_or(0.0)
    }

    // ------------------------------------------------------------ Beginning a week

    /// The world as a backdrop for the title.
    pub fn show_title(&mut self, on: bool) {
        if on == self.title_on {
            return;
        }
        self.title_on = on;
        self.title_t = 0.0;
        self.cam.cut = true;
        self.clear_stage();
        self.paused = false;
        self.turn = None;
        self.stretch = None;
        self.hush = 0.0;
        if on {
            // Nobody is in this picture, and nobody's place is kept for it.
            let s = self.world.spot("last lamp");
            self.place_at(s.pos, s.yaw);
        }
    }
    /// From the clip on.
    pub fn new_week(&mut self) {
        self.sheet = Sheet::default();
        self.week = Week::default();
        self.turn = None;
        self.over = Default::default();
        self.region = "";
        self.begin_part(0, "");
    }
    /// Straight to some stretch, with everything one would have by then.
    pub fn jump_to(&mut self, i: usize, step: &str) {
        let (you, avatar) = (self.week.you.clone(), self.week.avatar.clone());
        self.new_week();
        (self.week.you, self.week.avatar) = (you, avatar);
        self.clear_stage();
        self.stretch = None;
        for p in &ORDER[..i] {
            for d in p.leaves {
                let d = Do::read(d).unwrap_or_else(|| panic!("{} leaves behind {d}", p.key));
                self.does(&d);
            }
            if p.day == ORDER[i].day && p.night == ORDER[i].night {
                continue;
            }
            // What was brought along for one night is gone after it.
            self.week.perks.clear();
        }
        let lvl = ORDER[i].lvl;
        self.sheet.lvl = lvl;
        self.sheet.xp = 0;
        // The points of all levels but the last, spread as most people do it.
        let pts = super::data::POINTS * lvl.saturating_sub(2);
        for k in 0..pts {
            self.sheet.stats[[2, 0, 1, 2, 3, 0, 4, 5][k as usize % 8]] += 1;
        }
        self.sheet.points = super::data::POINTS * lvl.saturating_sub(1) - pts;
        self.rest();
        self.events.clear();
        self.fx.sounds.clear();
        self.begin_part(i, step);
    }
    /// Lies there with everything whole; for films and tests.
    pub fn whole(&mut self) {
        self.rest();
        if self.hero.act == Act::Dead {
            self.hero.go(Act::Free, 0.0);
        }
        self.dead = None;
    }
    /// A place in the world as the page counts it: x and z, one decimal.
    pub(super) fn flat_json(p: Vec3) -> String {
        format!("[{:.1},{:.1}]", xz(p).x, xz(p).y)
    }
}
