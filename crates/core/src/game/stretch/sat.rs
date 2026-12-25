//! Saturday: how the world heard it, a roof, a sunrise, and a register with six lines.
//!
//! Still thin: the five looks in one minute, the register, the three doors, and the credits.

use super::kit::*;

steps! {
    /// The phone does not stop.
    News = "news",
    /// The office on a free day.
    Office = "office",
    /// An old man on a folding chair, with a lamp beside him.
    Roof = "roof",
    /// The sixth name.
    Register = "register",
    /// Players who have stayed until morning.
    Credits = "credits",
}

pub const PART: Part = Part {
    key: "sat",
    day: Day::Sat,
    night: false,
    title: "The Sixth Name",
    under: "Saturday",
    steps: STEPS,
    script: include_str!("sat.txt"),
    lvl: 22,
    record: false,
    leaves: &["flag credits"],
    make: || Box::new(Sat::default()),
};

#[derive(Default)]
struct Sat {
    at: Chain<At>,
}

impl Stretch for Sat {
    fn begin(&mut self, g: &mut Game) {
        g.set_hour(if self.at.at <= At::Office { 5.4 } else { 5.9 });
        g.place(match self.at.at {
            At::News => "flat you",
            At::Office => "lift",
            _ => "roof door",
        });
        let i = g.seat(Who::Halvard, "roof chair");
        g.folk[i].face = g.world.spot("roof chair").yaw;
        if self.at.at >= At::Roof {
            for (w, s) in [(Who::Nell, "roof 1"), (Who::Tam, "roof 2"), (Who::Dom, "roof 3")] {
                g.stand(w, s, IDLE);
            }
        }
    }
    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        match self.at.at {
            At::News if first => g.phone_label("news", "sat news"),
            At::Roof if first => g.drift_to(6.4, 40.0),
            At::Register if first => g.read_label("register", "sat register"),
            At::Credits if first => {
                g.emit(|j| {
                    j.str("e", "credits");
                });
                g.week.set("credits");
            }
            At::Credits if self.at.t > 4.0 => g.turn_page_in(1.4),
            _ => {}
        }
    }
    fn offers(&self, g: &Game, o: &mut Offers) {
        match self.at.at {
            At::News if g.up.is_none() => o.add("out", g.spot("flat door"), "Go out", "on a Saturday"),
            At::Office => o.add("roof", g.spot("stairs"), "Go up to", "the roof"),
            _ => {}
        }
    }
    fn used(&mut self, g: &mut Game, what: &'static str) {
        match what {
            "out" => {
                self.at.next();
                g.fade(0.7, false, |g| g.place("lift"));
            }
            "roof" => {
                self.at.next();
                g.fade(0.7, false, |g| {
                    for (w, s) in [(Who::Nell, "roof 1"), (Who::Tam, "roof 2"), (Who::Dom, "roof 3")] {
                        g.stand(w, s, IDLE);
                    }
                    g.place("roof door");
                });
            }
            _ => {}
        }
    }
    fn cue(&mut self, _g: &mut Game, words: &str) -> bool {
        match words {
            "done phone" => {}
            "register" => self.at.go(At::Register),
            "done read" => self.at.go(At::Credits),
            _ => return false,
        }
        true
    }
    fn goal(&self, g: &Game) -> Goal {
        let to = |t: &str, s: &str| Goal::new("Saturday", t).at(g.spot(s));
        match self.at.at {
            At::News if g.up.is_none() => to("Nobody has to be anywhere", "flat door"),
            At::Office => to("There is light on the roof", "stairs"),
            At::Roof => Goal::new("Saturday", "Sit with him for a while").at(g.where_is(Who::Halvard)),
            _ => Goal::default(),
        }
    }
    fn mood(&self, _g: &Game) -> Option<&'static str> {
        Some(if self.at.at == At::Credits { "credits" } else { "dawn" })
    }
    keeps!();
}
