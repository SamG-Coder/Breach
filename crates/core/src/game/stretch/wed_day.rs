//! Wednesday: the storm, no power, cases by torchlight, and one of them is yours.
//!
//! Still thin: the dark itself, how far a torch reaches, and what everybody does without a screen.

use super::kit::*;

steps! {
    /// The lights go out as the lift opens.
    Dark = "dark",
    /// Cases seven to nine, and the one that comes back.
    Desk = "desk",
    /// Somebody comes by with a lamp.
    Lamp = "lamp",
    /// The one break that takes place.
    Break = "break",
    /// Into the rain.
    Leave = "leave",
}

pub const PART: Part = Part {
    key: "wed_day",
    day: Day::Wed,
    night: false,
    title: "Outage",
    under: "Wednesday",
    steps: STEPS,
    script: include_str!("wed_day.txt"),
    lvl: 9,
    record: false,
    leaves: &["flag knows halvard", "flag put right", "slot nell", "perk lamp", "pay 20", "thread stay"],
    make: || Box::new(WedDay::default()),
};

#[derive(Default)]
struct WedDay {
    at: Chain<At>,
}

impl Stretch for WedDay {
    fn begin(&mut self, g: &mut Game) {
        let (spot, hour) = match self.at.at {
            At::Dark => ("lift", 8.9),
            At::Desk => ("desk you", 9.6),
            At::Lamp | At::Break => ("desk you", 12.0),
            At::Leave => ("desk you", 17.2),
        };
        g.set_hour(hour);
        g.place(spot);
        g.air.storm = 1.0;
        g.air.power = 0.0;
        g.seat(Who::Dom, "desk dom");
        g.seat(Who::Nell, "desk nell");
        g.holds(Who::Nell, Some(Gear::Torch));
        g.stand(Who::Tam, "kitchen", IDLE);
        g.stand(Who::Halvard, if self.at.at < At::Lamp { "stairs" } else { "cabinet" }, IDLE);
        g.holds(Who::Halvard, Some(Gear::Lantern));
    }
    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        match self.at.at {
            At::Dark if first => g.say_lines("wed_day tallowgate"),
            At::Desk if first => {
                g.sit_down("desk you");
                g.open("desk", "wed");
            }
            At::Lamp if first => {
                g.stand_hero();
                g.send(Who::Halvard, "cabinet", 1.1);
            }
            At::Break if first => {
                let rows = vec![
                    Offer::new("nell", "Great enemies strike on a beat you can hear.", "Two breaks were promised. Take mine. I have a drawer full of them."),
                    Offer::new("tam", "Two more draughts.", "The trolley works without power! It's a TROLLEY!"),
                    Offer::new("halvard", "Blots keep their distance after dark.", "Hold the ladder for a minute, would you."),
                ];
                g.offer("One break", "Two were promised.", rows);
            }
            At::Leave if first => g.stand_hero(),
            _ => {}
        }
    }
    fn offers(&self, g: &Game, o: &mut Offers) {
        match self.at.at {
            At::Dark => o.add("sit", g.spot("desk you"), "Feel your way to", "your desk"),
            At::Leave => o.add("stairs", g.spot("stairs"), "Take", "the stairs. All fourteen of them"),
            _ => {}
        }
    }
    fn used(&mut self, g: &mut Game, what: &'static str) {
        match what {
            "sit" => self.at.go(At::Desk),
            "stairs" => g.turn_page(),
            _ => {}
        }
    }
    fn cue(&mut self, g: &mut Game, words: &str) -> bool {
        match words {
            "done desk" => self.at.go(At::Lamp),
            "lamp" => self.at.go(At::Break),
            _ => {
                let Some(who) = words.strip_prefix("slots ") else { return false };
                if who != "nobody" {
                    g.chat(&format!("wed_day break {who}"));
                }
                self.at.go(At::Leave);
            }
        }
        true
    }
    fn goal(&self, g: &Game) -> Goal {
        let to = |t: &str, s: &str| Goal::new("Wednesday", t).at(g.spot(s));
        match self.at.at {
            At::Dark => to("Find your desk", "desk you"),
            At::Lamp => to("Somebody has a lamp", "cabinet"),
            At::Leave => to("Go home. The lift is not taking questions", "stairs"),
            _ => Goal::default(),
        }
    }
    keeps!();
}
