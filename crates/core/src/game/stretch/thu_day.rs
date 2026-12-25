//! Thursday by day: two people are four minutes late, and a plan is drawn on a pizza box.
//!
//! Still thin: the roof at noon, who writes what on the box, and the last one out, who is shown a
//! photograph.

use super::kit::*;

steps! {
    /// So is Dom.
    Late = "late",
    /// Cases ten and eleven.
    Desk = "desk",
    /// Lunch on the roof, with all four.
    Roof = "roof",
    /// Whom do you help get ready?
    Slot = "slot",
    /// The folder is not in the cabinet.
    Leave = "leave",
}

pub const PART: Part = Part {
    key: "thu_day",
    day: Day::Thu,
    night: false,
    title: "The Plan",
    under: "Thursday",
    steps: STEPS,
    script: include_str!("thu_day.txt"),
    lvl: 12,
    record: false,
    leaves: &["flag knows regards", "flag the plan", "slot nell", "perk edge", "pay 16", "thread folder", "thread theory"],
    make: || Box::new(ThuDay::default()),
};

#[derive(Default)]
struct ThuDay {
    at: Chain<At>,
}

impl Stretch for ThuDay {
    fn begin(&mut self, g: &mut Game) {
        let (spot, hour) = match self.at.at {
            At::Late => ("lift", 9.07),
            At::Desk => ("desk you", 9.4),
            At::Roof => ("roof door", 12.6),
            At::Slot | At::Leave => ("desk you", 13.6),
        };
        g.set_hour(hour);
        g.place(spot);
        if self.at.at == At::Roof {
            for (w, s) in [(Who::Nell, "roof 1"), (Who::Tam, "roof 2"), (Who::Dom, "roof 3")] {
                g.stand(w, s, IDLE);
            }
        } else {
            g.stand(Who::Dom, if self.at.at == At::Late { "reception" } else { "desk dom" }, IDLE);
            g.seat(Who::Nell, "desk nell");
            g.stand(Who::Tam, "cabinet", Habit::Work(Move::Pick, 4.0));
        }
    }
    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        match self.at.at {
            At::Desk if first => {
                g.sit_down("desk you");
                g.open("desk", "thu");
            }
            At::Slot if first => {
                let rows = vec![
                    Offer::new("nell", "Great enemies strike on a beat you can hear.", "The door has a crack. Help me with the door."),
                    Offer::new("tam", "New enemies show their weak side once.", "Nine thousand footprints. One edge as straight as a ruler. Look!"),
                    Offer::new("dom", "Your weapon is one step better in the first fight.", "I have a second glove. I haven't worn it for years. Hold this end."),
                ];
                g.offer("One afternoon", "One of them could use a hand.", rows);
            }
            At::Leave if first => g.stand_hero(),
            _ => {}
        }
    }
    fn offers(&self, g: &Game, o: &mut Offers) {
        match self.at.at {
            At::Leave => o.add("lift", g.spot("lift"), "Take", "the lift home"),
            At::Desk if g.up.is_none() => o.add("roof", g.spot("stairs"), "Go up to", "the roof"),
            _ => {}
        }
    }
    fn used(&mut self, g: &mut Game, what: &'static str) {
        match what {
            "lift" => g.turn_page(),
            "roof" => {
                self.at.go(At::Roof);
                g.fade(0.5, false, |g| {
                    g.stand_hero();
                    g.set_hour(12.6);
                    for (w, s) in [(Who::Nell, "roof 1"), (Who::Tam, "roof 2"), (Who::Dom, "roof 3")] {
                        g.stand(w, s, IDLE);
                    }
                    g.place("roof door");
                });
            }
            _ => {}
        }
    }
    fn cue(&mut self, g: &mut Game, words: &str) -> bool {
        match words {
            "work" => self.at.go(At::Desk),
            "done desk" => g.stand_hero(),
            "plan" => {
                self.at.go(At::Slot);
                g.fade(0.5, false, |g| {
                    g.set_hour(13.6);
                    g.place("desk you");
                });
            }
            _ => {
                let Some(who) = words.strip_prefix("slots ") else { return false };
                if who != "nobody" {
                    g.chat(&format!("thu_day help {who}"));
                }
                self.at.go(At::Leave);
            }
        }
        true
    }
    fn goal(&self, g: &Game) -> Goal {
        let to = |t: &str, s: &str| Goal::new("Thursday", t).at(g.spot(s));
        match self.at.at {
            At::Late => to("Somebody else is four minutes late", "reception"),
            At::Desk if g.up.is_none() => to("Lunch is on the roof", "stairs"),
            At::Roof => to("They have a pizza and a plan", "roof you"),
            At::Leave => to("Go home. Early, for once", "lift"),
            _ => Goal::default(),
        }
    }
    keeps!();
}
