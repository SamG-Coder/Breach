//! Thursday, half past five: ten parries in the first light, against somebody with a watch.
//!
//! Still thin: the ten blows with their three grades, what he says to each of them, and the vow one
//! swears with two buttons.

use super::kit::*;

steps! {
    /// He is early, too.
    Meet = "meet",
    /// Late, later, to the letter.
    Ten = "ten",
    /// One may swear, too.
    Vow = "vow",
}

pub const PART: Part = Part {
    key: "thu_dawn",
    day: Day::Thu,
    night: true,
    title: "I'll Be Early",
    under: "Thursday, 5:30",
    steps: STEPS,
    script: include_str!("thu_dawn.txt"),
    lvl: 12,
    record: false,
    leaves: &["skill countersign", "flag vows", "promise regards", "thread regards", "thread nod"],
    make: || Box::new(ThuDawn::default()),
};

/// How many he asks for.
const TEN: u32 = 10;

#[derive(Default)]
struct ThuDawn {
    at: Chain<At>,
    met: u32,
}

impl Stretch for ThuDawn {
    fn begin(&mut self, g: &mut Game) {
        g.set_hour(5.5);
        g.week.promise("regards");
        g.place(if self.at.at == At::Meet { "cut south" } else { "cut duel" });
        g.addie.gone = false;
        if self.at.at != At::Ten {
            g.stand(Who::Regards, "cut duel", IDLE);
        }
    }
    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        if self.at.at != At::Ten {
            return;
        }
        if first {
            self.met = 0;
            g.leave(Who::Regards);
            g.great(Breed::Regards, 10, "cut duel");
            if let Some(i) = g.foe(Breed::Regards) {
                g.foes[i].spared = true;
            }
            g.wake(Breed::Regards, 16.0);
            g.learn("guard");
        }
        if self.met >= TEN || self.at.t > 75.0 {
            g.end_fight();
            g.stand(Who::Regards, "cut duel", IDLE);
            self.at.next();
        }
    }
    fn note(&mut self, _g: &mut Game, n: Note) {
        if n == Note::Parry {
            self.met += 1;
        }
    }
    fn cue(&mut self, g: &mut Game, words: &str) -> bool {
        match words {
            "ten" => self.at.go(At::Ten),
            "nine o'clock" => g.turn_page(),
            _ => return false,
        }
        true
    }
    fn goal(&self, g: &Game) -> Goal {
        match self.at.at {
            At::Meet => Goal::new("The Cut", "He is early").at(g.spot("cut duel")),
            At::Ten => Goal::new("The Cut", "Late. Later. To the letter").count(self.met, TEN),
            At::Vow => Goal::new("The Cut", "Hear him out").at(g.spot("cut duel")),
        }
    }
    /// Nobody gets hurt before breakfast.
    fn beaten(&mut self, g: &mut Game) -> bool {
        g.hero.hp = g.sheet.max_hp();
        true
    }
    keeps!();
}
