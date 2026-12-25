//! Monday: the tram, the badge, the desk that wobbles, three cases, and half an hour that belongs to
//! somebody.
//!
//! Still thin: the drizzle on the window and the poster, Tam's camera, what each colleague does all
//! morning, and the last one out.

use super::kit::*;

steps! {
    /// Line 9, in the drizzle.
    Tram = "tram",
    /// The badge system has lost your photo.
    Lobby = "lobby",
    /// The kiosk is open.
    Badge = "badge",
    /// Dom, Nell, and an old folder under one leg of the desk.
    Floor = "floor",
    /// Cases one to three.
    Desk = "desk",
    /// Who gets your half hour.
    Lunch = "lunch",
    /// The lift goes down.
    Leave = "leave",
}

pub const PART: Part = Part {
    key: "mon_day",
    day: Day::Mon,
    night: false,
    title: "The Badge",
    under: "Monday",
    steps: STEPS,
    script: include_str!("mon_day.txt"),
    lvl: 1,
    record: false,
    leaves: &["flag met dom", "flag met nell", "slot nell", "perk clause", "pay 24", "thread folder", "thread theory"],
    make: || Box::new(MonDay::default()),
};

#[derive(Default)]
struct MonDay {
    at: Chain<At>,
    /// Whom the half hour went to.
    guest: String,
}

impl MonDay {
    /// Everybody at work.
    fn office(&self, g: &mut Game) {
        g.seat(Who::Dom, "desk dom");
        g.holds(Who::Dom, Some(Gear::Mug));
        g.seat(Who::Nell, "desk nell");
        g.stand(Who::Tam, "reception", IDLE);
        g.seat(Who::Osman, "desk 5");
        g.seat(Who::Bea, "desk 6");
    }
}

impl Stretch for MonDay {
    fn begin(&mut self, g: &mut Game) {
        match self.at.at {
            At::Tram => {
                g.set_hour(8.2);
                g.seat_hero("tram you");
            }
            At::Lobby | At::Badge => {
                g.set_hour(8.9);
                g.place("lift");
            }
            At::Floor => {
                g.set_hour(9.2);
                g.place("badge mark");
            }
            At::Desk | At::Lunch => {
                g.set_hour(if self.at.at == At::Desk { 9.7 } else { 12.5 });
                g.seat_hero("desk you");
            }
            At::Leave => {
                g.set_hour(17.5);
                g.place("desk you");
            }
        }
        self.office(g);
    }

    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        match self.at.at {
            At::Tram => {
                if first {
                    g.caption("place", "Monday, 8:12", "Drizzle.", 3.0);
                    g.week.name("the clip");
                }
                if self.at.after(3.5, real) {
                    g.phone_label("boards", "mon_day boards");
                }
            }
            At::Lobby | At::Floor if first => {
                g.week.name("the office");
                g.stand_hero();
            }
            At::Badge if first => g.open("badge", "you"),
            At::Desk if first => {
                g.sit_down("desk you");
                g.week.name("the desk");
                g.open("desk", "mon");
            }
            At::Lunch if first => {
                g.drift_to(12.5, 1.0);
                g.week.name("slots");
                g.offer(
                    "Lunch",
                    "Half an hour. One thing.",
                    vec![
                        Offer::new("nell", "The first clause of tonight's oath is known.", "I have two sandwiches and a drawing of a bridge."),
                        Offer::new("tam", "Two more draughts.", "Snack trolley. I need somebody to hold the biscuits. It's a real job."),
                        Offer::new("osman", "You land with 30 crowns.", "Ten says the lift stops on nine again."),
                    ],
                );
            }
            At::Leave => {
                if first {
                    g.stand_hero();
                    g.drift_to(17.6, 2.0);
                }
            }
            _ => {}
        }
    }

    fn offers(&self, g: &Game, o: &mut Offers) {
        match self.at.at {
            At::Tram if self.at.t > 6.0 && g.up.is_none() => o.from(9.0, "off", g.spot("tram door"), "Get off at", "Harbour Street"),
            At::Floor if g.week.flag("met dom") => o.add("sit", g.spot("desk you"), "Sit down at", "your desk"),
            At::Leave => o.add("lift", g.spot("lift"), "Take", "the lift home"),
            _ => {}
        }
    }
    fn used(&mut self, g: &mut Game, what: &'static str) {
        match what {
            "off" => {
                g.fx.ui("tram_door");
                g.fade(0.5, false, |g| {
                    g.stand_hero();
                    g.set_hour(8.9);
                    g.place("lift");
                });
                self.at.go(At::Lobby);
            }
            "sit" => self.at.go(At::Desk),
            "lift" => g.turn_page(),
            _ => {}
        }
    }

    fn cue(&mut self, g: &mut Game, words: &str) -> bool {
        match words {
            // Tam has found the camera.
            "badge" => self.at.go(At::Badge),
            "done badge" => {
                g.fx.ui("shutter");
                g.emit(|j| {
                    j.str("e", "shutter");
                });
                self.at.go(At::Floor);
            }
            "done desk" => self.at.go(At::Lunch),
            "slots nobody" => self.at.go(At::Leave),
            _ => {
                let Some(who) = words.strip_prefix("slots ") else { return false };
                self.guest = who.to_string();
                g.stand_hero();
                g.chat(&format!("mon_day lunch {who}"));
                self.at.go(At::Leave);
            }
        }
        true
    }

    fn goal(&self, g: &Game) -> Goal {
        let g_ = |t: &str, s: &str| Goal::new("Monday", t).at(g.spot(s));
        match self.at.at {
            At::Tram if self.at.t > 6.0 => g_("Get off at Harbour Street", "tram door"),
            At::Tram => Goal::default(),
            At::Lobby => g_("Get a badge", "reception"),
            At::Floor if g.week.flag("met dom") => g_("Sit down at your desk", "desk you"),
            At::Floor => g_("Say hello to your team lead", "desk dom"),
            At::Leave => g_("Go home", "lift"),
            _ => Goal::default(),
        }
    }
    keeps!();
}
