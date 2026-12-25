//! The antechamber: the terms, a box to tick, and somebody to be.
//!
//! Still thin: the hanging sheets, the way from step to step through the paper, and Addie, who is
//! loose in the terms already.

use super::kit::*;
use crate::game::windows::Paper;

steps! {
    /// The terms of service run past, and stop at one box.
    Terms = "terms",
    /// Discipline, origin, looks, a name.
    Make = "make",
    /// The gate.
    Dive = "dive",
}

pub const PART: Part = Part {
    key: "create",
    day: Day::Mon,
    night: true,
    title: "Terms of Service",
    under: "Monday evening",
    steps: STEPS,
    script: include_str!("create.txt"),
    lvl: 1,
    record: false,
    leaves: &["flag met addie"],
    make: || Box::new(Create::default()),
};

#[derive(Default)]
struct Create {
    at: Chain<At>,
}

impl Stretch for Create {
    fn begin(&mut self, g: &mut Game) {
        g.set_hour(21.0);
        g.place("ante you");
    }
    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        match self.at.at {
            // There is a moment of nothing first.
            At::Terms if self.at.after(1.4, real) => {
                let body = vec![
                    "You accept that the night ends when we say so.".to_string(),
                    "You accept that words given inside are given.".to_string(),
                    "§ 41.3 You accept that you have read this.".to_string(),
                ];
                g.read(Paper { skin: "terms", title: "Terms of Service".into(), body, sign: String::new(), tick: Some(("I have actually read this.".into(), false)) });
            }
            At::Make if first => g.open("make", "avatar"),
            At::Dive => {
                if first {
                    g.fx.ui("dive");
                }
                if self.at.t > 0.6 {
                    g.turn_page_in(0.8);
                }
            }
            _ => {}
        }
    }
    fn cue(&mut self, g: &mut Game, words: &str) -> bool {
        match words {
            "done read" => {
                let read = g.win.paper.as_ref().and_then(|p| p.tick.as_ref()).is_some_and(|t| t.1);
                if read {
                    g.week.set("fine print");
                    g.title("Fine Print");
                }
                g.say_lines(if read { "create addie read" } else { "create addie unread" });
                g.week.set("met addie");
                self.at.go(At::Make);
            }
            "done make" => self.at.go(At::Dive),
            _ => return false,
        }
        true
    }
    fn goal(&self, _g: &Game) -> Goal {
        Goal::default()
    }
    keeps!();
}
