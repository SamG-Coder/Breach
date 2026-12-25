//! Tuesday: a meeting in which a nod counts as a signature, three cases, and two breaks.
//!
//! Still thin: the lamps that flicker when you pass, the light in your pocket in the lift, and the
//! last one out, who may hold a ladder.

use super::kit::*;

steps! {
    /// The lift opens. Everybody has seen the clip.
    Lift = "lift",
    /// Gwen has brought slides.
    Meeting = "meeting",
    /// The first break of the day.
    Break = "break",
    /// Cases four to six.
    Desk = "desk",
    /// The second one.
    Lunch = "lunch",
    /// Home.
    Leave = "leave",
}

pub const PART: Part = Part {
    key: "tue_day",
    day: Day::Tue,
    night: false,
    title: "The Budget",
    under: "Tuesday",
    steps: STEPS,
    script: include_str!("tue_day.txt"),
    lvl: 5,
    record: false,
    leaves: &["flag nods", "slot nell", "slot tam", "perk beat", "perk wiki", "perk steady 2", "pay 30", "thread nod", "thread pencil"],
    make: || Box::new(TueDay::default()),
};

#[derive(Default)]
struct TueDay {
    at: Chain<At>,
}

impl TueDay {
    fn offers_for(&self) -> Vec<Offer> {
        let all = vec![
            Offer::new("nell", "Great enemies strike on a beat you can hear.", "I can show you how I count. It's only counting."),
            Offer::new("tam", "New enemies show their weak side once.", "I keep notes. On everything. On EVERYTHING. Do you want to see the notes?"),
            Offer::new("dom", "You get your breath back a fifth faster.", "Coffee. It's terrible. It's always been terrible."),
            Offer::new("gwen", "Addie can help again sooner.", "I have a list. Come and be on it."),
        ];
        // Two in the morning, the other two at noon.
        if self.at.at == At::Break { all[..2].to_vec() } else { all[2..].to_vec() }
    }
}

impl Stretch for TueDay {
    fn begin(&mut self, g: &mut Game) {
        let (spot, hour) = match self.at.at {
            At::Lift => ("lift", 8.9),
            At::Meeting => ("meeting you", 9.5),
            At::Break => ("kitchen", 10.6),
            At::Desk | At::Lunch => ("desk you", 11.2),
            At::Leave => ("desk you", 17.5),
        };
        g.set_hour(hour);
        g.place(spot);
        let meeting = self.at.at <= At::Meeting;
        g.seat(Who::Dom, if meeting { "meeting 4" } else { "desk dom" });
        g.seat(Who::Nell, if meeting { "meeting 2" } else { "desk nell" });
        g.stand(Who::Gwen, "meeting screen", Habit::Stand(&[Move::Explain]));
        g.seat(Who::Osman, if meeting { "meeting 3" } else { "desk 5" });
        g.stand(Who::Tam, if meeting { "trolley" } else { "kitchen" }, IDLE);
    }
    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        if !first {
            return;
        }
        match self.at.at {
            At::Meeting => {
                g.sit_down("meeting you");
                g.week.name("the nod");
                g.week.thread("nod");
                g.week.thread("pencil");
                g.open("meet", "tue");
            }
            At::Break | At::Lunch => {
                g.stand_hero();
                let title = if self.at.at == At::Break { "First break" } else { "Second break" };
                g.offer(title, "Two breaks today. This is one of them.", self.offers_for());
            }
            At::Desk => {
                g.sit_down("desk you");
                g.open("desk", "tue");
            }
            At::Leave => {
                g.stand_hero();
                g.drift_to(17.6, 2.0);
            }
            At::Lift => {}
        }
    }
    fn offers(&self, g: &Game, o: &mut Offers) {
        match self.at.at {
            At::Lift => o.add("sit", g.spot("meeting you"), "Sit down at", "the meeting"),
            At::Leave => o.add("lift", g.spot("lift"), "Take", "the lift home"),
            _ => {}
        }
    }
    fn used(&mut self, g: &mut Game, what: &'static str) {
        match what {
            "sit" => self.at.go(At::Meeting),
            "lift" => g.turn_page(),
            _ => {}
        }
    }
    fn cue(&mut self, g: &mut Game, words: &str) -> bool {
        match words {
            "done meet" => {
                g.week.set("nods");
                g.say_lines("tue_day dom early");
                self.at.go(At::Break);
            }
            "done desk" => self.at.go(At::Lunch),
            _ => {
                let Some(who) = words.strip_prefix("slots ") else { return false };
                if who != "nobody" {
                    g.chat(&format!("tue_day break {who}"));
                }
                self.at.next();
            }
        }
        true
    }
    fn goal(&self, g: &Game) -> Goal {
        match self.at.at {
            At::Lift => Goal::new("Tuesday", "The meeting has started without you").at(g.spot("meeting you")),
            At::Leave => Goal::new("Tuesday", "Go home").at(g.spot("lift")),
            _ => Goal::default(),
        }
    }
    keeps!();
}
