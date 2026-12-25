//! Tuesday night: a smith, a queue, a very loud friend, wolves made of paper, and a man in a grey coat.
//!
//! Still thin: the hunt through the wood, Dogear's fourth fold and the ear one holds on to, the paper
//! cut that drips, and how one finds out whose parry is early.

use super::kit::*;

steps! {
    /// Threshold by day. Joss shakes your other hand.
    Town = "town",
    /// The queue at the head of the Avenue.
    Queue = "queue",
    /// Somebody is looking for whoever was Served.
    Quiet = "quiet",
    /// Paperwood.
    Hunt = "hunt",
    /// Their leader.
    Dogear = "dogear",
    /// The short way home.
    Cut = "cut",
    /// A duel one may lose.
    Duel = "duel",
    /// He leaves his card.
    Card = "card",
}

pub const PART: Part = Part {
    key: "tue_night",
    day: Day::Tue,
    night: true,
    title: "Pages",
    under: "Tuesday night",
    steps: STEPS,
    script: include_str!("tue_night.txt"),
    lvl: 5,
    record: true,
    leaves: &["flag knows joss", "flag met quiet", "flag overtime", "weapon 1", "promise quiet", "skill crescent", "thread notch", "thread number", "thread hold", "thread regards", "offer refuse", "coin 90"],
    make: || Box::new(TueNight::default()),
};

#[derive(Default)]
struct TueNight {
    at: Chain<At>,
}

impl Stretch for TueNight {
    fn begin(&mut self, g: &mut Game) {
        let (spot, hour) = match self.at.at {
            At::Town => ("inn door", 13.0),
            At::Queue | At::Quiet => ("east gate", 14.0),
            At::Hunt => ("paperwood edge", 16.6),
            At::Dogear => ("paperwood deep", 17.4),
            At::Cut => ("cut north", 18.6),
            At::Duel | At::Card => ("cut duel", 19.0),
        };
        g.week.set("overtime");
        g.set_hour(hour);
        g.place(spot);
        g.addie.gone = false;
        g.stand(Who::Quince, "quince", Habit::Stand(&[Move::Pick]));
        g.stand(Who::Joss, "joss", Habit::Work(Move::Hammer, 6.0));
        g.stand(Who::Pym, "avenue head", IDLE);
        g.stand(Who::Passer4, "east gate", IDLE);
        if self.at.at <= At::Quiet {
            g.stand(Who::Quiet, "north gate", Habit::Stand(&[Move::Cheer, Move::Wave]));
        } else if self.at.at <= At::Cut {
            let p = g.hero.pos + Vec3::X * 2.0;
            g.join(Who::Quiet, p);
        }
        if self.at.at == At::Card {
            g.stand(Who::Regards, "cut south", IDLE);
        }
    }

    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        match self.at.at {
            At::Town if first => g.say_lines("tue_night addie town"),
            At::Hunt => {
                if first {
                    g.drift_to(17.4, 60.0);
                    g.band(Breed::Crease, 4, 3, "paperwood edge", 9.0);
                    g.week.name("Paperwood");
                }
                if self.at.t > 0.5 && g.left() == 0 && g.near("paperwood deep", 40.0) {
                    self.at.next();
                }
            }
            At::Dogear => {
                if first {
                    g.great(Breed::Dogear, 6, "paperwood deep");
                    g.wake(Breed::Dogear, 24.0);
                    g.versus("{handle} and Big Quiet", "Dogear");
                }
                if self.at.t > 0.5 && g.left() == 0 {
                    g.finding("settled");
                    g.arena = None;
                    g.week.thread("hold");
                    self.at.next();
                }
            }
            At::Cut => {
                if first {
                    g.drift_to(19.0, 40.0);
                    g.say_lines("tue_night quiet cut");
                }
                if g.near("cut duel", 9.0) {
                    self.at.next();
                }
            }
            At::Duel => {
                if first {
                    // She has gone ahead. He would not have come otherwise.
                    g.party.clear();
                    g.foes.clear();
                    g.great(Breed::Regards, 12, "cut south");
                    if let Some(i) = g.foe(Breed::Regards) {
                        g.foes[i].spared = true;
                    }
                    g.wake(Breed::Regards, 20.0);
                    g.week.name("Kind Regards");
                    g.say_lines("tue_night regards duel");
                }
                let tired = g.foe(Breed::Regards).is_some_and(|i| g.foes[i].hp < g.foes[i].max * 0.6);
                if self.at.t > 60.0 || tired {
                    self.at.next();
                }
            }
            At::Card if first => {
                g.end_fight();
                g.finding("adjourned");
                let p = g.hero.pos + yaw_dir(g.hero.yaw) * 2.6;
                let yaw = g.hero.yaw + PI;
                g.put_at(Who::Regards, p, yaw);
                g.hero.go(Act::Free, 0.2);
                g.chat("tue_night regards card");
            }
            _ => {}
        }
    }

    fn cue(&mut self, g: &mut Game, words: &str) -> bool {
        match words {
            "forged" => self.at.go(At::Queue),
            "number" => self.at.go(At::Quiet),
            "come along" => {
                g.join(Who::Quiet, g.hero.pos);
                self.at.go(At::Hunt);
            }
            "gone" => g.turn_page(),
            _ => return false,
        }
        true
    }
    fn goal(&self, g: &Game) -> Goal {
        let to = |head: &'static str, t: &str, s: &str| Goal::new(head, t).at(g.spot(s));
        match self.at.at {
            At::Town => Goal::new("Threshold", "See the smith about your weapon").at(g.where_is(Who::Joss)),
            At::Queue => to("The Long Avenue", "Get in line", "avenue head"),
            At::Quiet => Goal::new("Threshold", "Find whoever is shouting").at(g.where_is(Who::Quiet)),
            At::Hunt if g.left() > 0 => g.who_is_left(Goal::new("Paperwood", "Follow the folded ones")),
            At::Hunt => to("Paperwood", "Deeper into the wood", "paperwood deep"),
            At::Dogear => Goal::new("Paperwood", "Dogear"),
            At::Cut => to("The Cut", "Take the short way home", "cut duel"),
            At::Duel => Goal::new("The Cut", "A man in a grey coat"),
            At::Card => Goal::default(),
        }
    }
    /// He is polite about it.
    fn beaten(&mut self, g: &mut Game) -> bool {
        let his = self.at.at == At::Duel;
        if his {
            g.hero.hp = 1.0;
            self.at.next();
        }
        his || self.at.at == At::Card
    }
    keeps!();
}
