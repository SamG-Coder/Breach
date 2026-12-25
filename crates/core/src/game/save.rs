//! The save file: short lines of `key=value`, kept by the page.

use super::data::*;
use super::flow::{part, ORDER};
use super::hero::Sheet;
use super::skills::{self, Skill};
use super::week::Week;
use super::Game;
use std::collections::HashMap;

/// Goes up when older files stop making sense.
const VERSION: &str = "1";

fn nums<T: ToString>(v: &[T]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

impl Game {
    /// Hands the present state to the page.
    pub fn save(&mut self) {
        let d = self.store();
        if d.is_empty() {
            return;
        }
        let (at, p) = (self.place_name(), self.part());
        let text = format!("{}: {}", p.under, p.title);
        self.emit(|j| {
            j.str("e", "save").str("d", &d).str("at", at).str("t", &text);
        });
    }

    /// The present state as text. Nothing if there is nothing worth keeping: whoever is behind the
    /// title is nobody.
    pub fn store(&self) -> String {
        let Some(at) = self.stretch.as_ref().filter(|_| !self.title_on).map(|s| s.keep()) else { return String::new() };
        let s = &self.sheet;
        let skills = s.skills.iter().map(|k| format!("{}:{}:{}:{}", k.key, k.lvl, k.good, k.uses)).collect::<Vec<_>>().join("|");
        let arts = s.arts.iter().map(|a| a.unwrap_or("-")).collect::<Vec<_>>().join(",");
        let mut o = vec![
            format!("v={VERSION}"),
            format!("part={}", self.part().key),
            format!("at={at}"),
            format!("lvl={}", s.lvl),
            format!("xp={}", s.xp),
            format!("points={}", s.points),
            format!("stats={}", nums(&s.stats)),
            format!("coin={}", s.coin),
            format!("things={}", nums(&s.things)),
            format!("tier={}", s.tier),
            format!("plus={}", s.plus),
            format!("skills={skills}"),
            format!("arts={arts}"),
            format!("kills={}", nums(&s.kills)),
            format!("titles={}", s.titles.join("|")),
            format!("clock={:.3}", self.over.full),
            format!("mercy={:.2}", self.mercy),
            format!("harm={:.2}", self.harm),
        ];
        o.extend(self.week.store());
        o.join("\n")
    }

    /// Goes on from a stored state. False if it makes no sense; then nothing has changed.
    pub fn restore(&mut self, text: &str) -> bool {
        let map: HashMap<&str, &str> = text.lines().filter_map(|l| l.split_once('=')).collect();
        let get = |k: &str| map.get(k).copied().unwrap_or("");
        let Some(i) = part(get("part")).filter(|_| get("v") == VERSION) else { return false };
        let num = |k: &str, or: u32| get(k).parse::<u32>().unwrap_or(or);
        let real = |k: &str, or: f32| get(k).parse::<f32>().ok().filter(|v| v.is_finite()).unwrap_or(or);
        let list = |k: &str| -> Vec<u32> { get(k).split(',').filter_map(|x| x.parse().ok()).collect() };
        let mut s = Sheet {
            lvl: num("lvl", 1).clamp(1, TOP),
            xp: num("xp", 0),
            points: num("points", 0).min(200),
            coin: num("coin", 0),
            tier: (num("tier", 0) as usize).min(2),
            plus: num("plus", 0).min(6),
            titles: get("titles").split('|').filter(|t| !t.is_empty()).map(String::from).collect(),
            ..Sheet::default()
        };
        for (a, b) in s.stats.iter_mut().zip(list("stats")) {
            *a = b.clamp(1, 200);
        }
        for (a, b) in s.things.iter_mut().zip(list("things")) {
            *a = b.min(999);
        }
        for (a, b) in s.kills.iter_mut().zip(list("kills")) {
            *a = b;
        }
        for k in get("skills").split('|') {
            let mut it = k.split(':');
            let (Some(e), lvl, good, uses) = (it.next().and_then(skills::entry), it.next(), it.next(), it.next()) else { continue };
            let n = |v: Option<&str>, or: u32| v.and_then(|v| v.parse().ok()).unwrap_or(or);
            s.skills.push(Skill { key: e.key, lvl: n(lvl, 1).clamp(1, 3), good: n(good, 0), uses: n(uses, 0) });
        }
        for (a, k) in s.arts.iter_mut().zip(get("arts").split(',')) {
            *a = skills::entry(k).filter(|e| e.art.is_some()).map(|e| e.key);
        }
        self.sheet = s;
        self.week = Week::restore(&map);
        (self.week.part, self.week.day) = (i, ORDER[i].day);
        self.turn = None;
        self.over = Default::default();
        self.over.full = real("clock", 0.0).clamp(0.0, 1.0);
        self.mercy = real("mercy", 1.0).clamp(0.5, 2.5);
        self.harm = real("harm", 1.0).clamp(0.2, 2.0);
        self.region = "";
        // The two bodies may have changed: whoever draws them has to hear of it.
        self.show_bodies();
        self.begin_part(i, get("at"));
        true
    }

    /// Has the page bake the two bodies that may change.
    pub fn show_bodies(&mut self) {
        for l in [self.week.you.clone(), self.week.avatar.clone()] {
            self.emit(|j| {
                j.str("e", "looks").str("slot", l.slot.key()).str("code", &l.code());
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::staging::{field, run};
    use super::*;

    /// Every stretch can be put away and taken up again at each of its steps, and is the same then.
    #[test]
    fn a_week_can_be_put_away_anywhere() {
        let mut g = field();
        for (i, p) in ORDER.iter().enumerate() {
            for step in p.steps {
                g.jump_to(i, step);
                run(&mut g, 0.1, &[]);
                let text = g.store();
                assert!(!text.is_empty(), "{} {step}: nothing to keep", p.key);
                let at = text.lines().find(|l| l.starts_with("at=")).unwrap_or("").to_string();
                assert!(g.restore(&text), "{} {step}", p.key);
                let again = g.store();
                let secs = |t: &str| t.lines().filter(|l| !l.starts_with("secs=")).map(String::from).collect::<Vec<_>>();
                assert_eq!(secs(&text), secs(&again), "{} at {at}", p.key);
            }
        }
    }

    /// The page tells the core about the settings while the title is showing. That must never put
    /// whoever is behind it in the place of somebody's week.
    #[test]
    fn the_title_never_saves() {
        let mut g = field();
        g.command("new");
        run(&mut g, 0.2, &[]);
        let saves = |g: &mut Game| g.events().matches("\"e\":\"save\"").count();
        assert!(saves(&mut g) > 0, "a new week is kept");
        g.command("title 1");
        for line in ["set ease 0", "set shake 1", "pause 0"] {
            g.command(line);
        }
        run(&mut g, 1.0, &[]);
        assert_eq!(saves(&mut g), 0);
        assert!(!g.restore("v=1\npart=nowhere"), "there is no such stretch");
    }
}
