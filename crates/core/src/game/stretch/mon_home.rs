//! Monday evening: a flat, a cat, and a parcel from a raffle nobody entered.
//!
//! Still thin: Memo has no body, and the parcel does not come apart yet.

use super::kit::*;

steps! {
    /// Something is lying in the middle of the room.
    Parcel = "parcel",
    /// It is a visor. There is a chair.
    Visor = "visor",
}

pub const PART: Part = Part {
    key: "mon_home",
    day: Day::Mon,
    night: false,
    title: "A Parcel",
    under: "Monday evening",
    steps: STEPS,
    script: include_str!("mon_home.txt"),
    lvl: 1,
    record: false,
    leaves: &["flag visor"],
    make: || Box::new(MonHome::default()),
};

#[derive(Default)]
struct MonHome {
    at: Chain<At>,
}

impl Stretch for MonHome {
    fn begin(&mut self, g: &mut Game) {
        g.set_hour(20.4);
        g.place("flat door");
    }
    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        if first && self.at.at == At::Parcel {
            g.say_lines("mon_home memo");
        }
    }
    fn offers(&self, g: &Game, o: &mut Offers) {
        match self.at.at {
            At::Parcel => o.add("parcel", g.spot("flat parcel"), "Open", "the parcel"),
            At::Visor => o.add("dive", g.spot("flat dive"), "Put on", "the visor"),
        }
        o.from(1.4, "cat", g.spot("flat cat"), "Ask", "Memo");
    }
    fn used(&mut self, g: &mut Game, what: &'static str) {
        match what {
            "parcel" => {
                g.fx.ui("paper");
                g.read_label("letter", "mon_home letter");
            }
            "dive" => {
                g.fx.ui("visor_on");
                g.sit_down("flat dive");
                g.hero.body.mask = Some(Gear::Visor);
                g.turn_page_in(1.2);
            }
            "cat" => g.say_any(&["mon_home cat one", "mon_home cat two"]),
            _ => {}
        }
    }
    fn cue(&mut self, g: &mut Game, words: &str) -> bool {
        if words == "done read" {
            g.week.set("visor");
            self.at.go(At::Visor);
        }
        words == "done read"
    }
    fn goal(&self, g: &Game) -> Goal {
        match self.at.at {
            At::Parcel => Goal::new("Home", "Open the parcel").at(g.spot("flat parcel")),
            At::Visor => Goal::new("Home", "Put it on").at(g.spot("flat dive")),
        }
    }
    keeps!();
}
