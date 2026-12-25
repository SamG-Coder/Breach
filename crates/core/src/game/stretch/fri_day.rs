//! Friday by day: no choices, one straight run. The last file is missing. It is under your desk.
//!
//! Still thin: the clock on the wall, the desk falling over, and everybody running for the tram.

use super::kit::*;

steps! {
    /// Cases thirteen to fifteen, against the clock.
    Desk = "desk",
    /// One is missing.
    Folder = "folder",
    /// Lindqvist v. Tallowgate.
    File = "file",
    /// 17:58.
    Run = "run",
}

pub const PART: Part = Part {
    key: "fri_day",
    day: Day::Fri,
    night: false,
    title: "Load-Bearing",
    under: "Friday",
    steps: STEPS,
    script: include_str!("fri_day.txt"),
    lvl: 19,
    record: false,
    leaves: &["flag stayed", "pay 30", "thread folder", "thread stay"],
    make: || Box::new(FriDay::default()),
};

#[derive(Default)]
struct FriDay {
    at: Chain<At>,
}

impl Stretch for FriDay {
    fn begin(&mut self, g: &mut Game) {
        g.set_hour([16.4, 17.4, 17.7, 17.97][self.at.at as usize]);
        g.place("desk you");
        g.stand(Who::Dom, "desk dom", Habit::Stand(&[Move::Explain]));
        g.seat(Who::Nell, "desk nell");
        g.stand(Who::Tam, "cabinet", Habit::Work(Move::Pick, 3.0));
        g.stand(Who::Bea, "printer", IDLE);
    }
    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        if !first {
            return;
        }
        match self.at.at {
            At::Desk => {
                g.sit_down("desk you");
                g.open("desk", "fri");
            }
            At::Folder => {
                g.stand_hero();
                g.chat("fri_day dom missing");
            }
            At::File => {
                g.week.name("the file under the desk");
                g.open("desk", "file");
            }
            At::Run => {
                g.stand_hero();
                g.fx.ui("thud");
                g.week.set("stayed");
                g.week.thread("stay");
                g.say_lines("fri_day run");
                for w in [Who::Dom, Who::Nell, Who::Tam] {
                    g.send(w, "lift", 3.6);
                }
            }
        }
    }
    fn offers(&self, g: &Game, o: &mut Offers) {
        match self.at.at {
            At::Folder => o.add("folder", g.spot("folder"), "Pull out", "the yellow folder"),
            At::Run => o.add("lift", g.spot("lift"), "Run for", "the tram"),
            _ => {}
        }
    }
    fn used(&mut self, g: &mut Game, what: &'static str) {
        match what {
            "folder" => {
                g.week.thread("folder");
                g.fx.ui("paper");
                self.at.go(At::File);
            }
            "lift" => g.turn_page(),
            _ => {}
        }
    }
    fn cue(&mut self, _g: &mut Game, words: &str) -> bool {
        let done = words == "done desk";
        if done {
            self.at.go(if self.at.at == At::File { At::Run } else { At::Folder });
        }
        done
    }
    fn goal(&self, g: &Game) -> Goal {
        let to = |t: &str, s: &str| Goal::new("Friday", t).at(g.spot(s));
        match self.at.at {
            At::Folder => to("The last file is missing", "folder"),
            At::Run => to("17:58", "lift"),
            _ => Goal::default(),
        }
    }
    keeps!();
}
