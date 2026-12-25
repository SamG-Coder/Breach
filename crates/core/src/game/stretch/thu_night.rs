//! Thursday night: two skills become one, and then down into the Archive.
//!
//! Still thin: the Avenue by night and its queue, the drawers and their order, the closing bell, and
//! the eight seconds in which something pale goes along with the light.

use super::kit::*;

steps! {
    /// Oona makes two into one.
    Bind = "bind",
    /// Past the queue, by night.
    Avenue = "avenue",
    /// The sunken gate.
    Mouth = "mouth",
    /// Shelves like streets, and Ushers that show people out.
    Ushers = "ushers",
    /// The drawers want the right order.
    Drawers = "drawers",
    /// The Registrar.
    Registrar = "registrar",
    /// The oath of the Avenue, with a torn edge.
    Oath = "oath",
    /// Closing time.
    Closing = "closing",
    /// Somebody famous waits outside.
    Vantage = "vantage",
    /// What you brought becomes a weapon.
    Forge = "forge",
}

pub const PART: Part = Part {
    key: "thu_night",
    day: Day::Thu,
    night: true,
    title: "Closing Time",
    under: "Thursday night",
    steps: STEPS,
    script: include_str!("thu_night.txt"),
    lvl: 14,
    record: true,
    leaves: &["flag the oath", "flag erased", "weapon 2", "offer refuse", "skill smallprint", "coin 160", "thread hold", "thread number"],
    make: || Box::new(ThuNight::default()),
};

const DRAWERS: [&str; 5] = ["drawer 1", "drawer 2", "drawer 3", "drawer 4", "drawer 5"];

#[derive(Default)]
struct ThuNight {
    at: Chain<At>,
    /// How many drawers have been opened in the right order.
    open: usize,
}

impl ThuNight {
    /// The other three come along.
    fn friends(&self, g: &mut Game) {
        for (i, w) in [Who::Quiet, Who::Wick, Who::Regards].into_iter().enumerate() {
            let p = g.hero.pos + yaw_dir(g.hero.yaw + 2.0 + i as f32) * 2.2;
            g.join(w, p);
        }
    }
}

impl Stretch for ThuNight {
    fn begin(&mut self, g: &mut Game) {
        let (spot, hour) = match self.at.at {
            At::Bind => ("inn door", 20.4),
            At::Avenue => ("square", 20.8),
            At::Mouth => ("cut north", 21.4),
            At::Ushers => ("archive in", 21.8),
            At::Drawers => ("archive aisle 3", 22.2),
            At::Registrar => ("archive court", 22.5),
            At::Oath | At::Closing => ("oath", 23.0),
            At::Vantage => ("archive mouth", 23.5),
            At::Forge => ("square", 23.8),
        };
        g.set_hour(hour);
        g.place(spot);
        g.addie.gone = false;
        g.stand(Who::Oona, "oona", IDLE);
        g.stand(Who::Joss, "joss", Habit::Work(Move::Hammer, 6.0));
        g.stand(Who::Quince, "quince", IDLE);
        if (At::Mouth..=At::Closing).contains(&self.at.at) {
            self.friends(g);
        }
        if self.at.at == At::Vantage {
            g.stand(Who::Vantage, "archive mouth", IDLE);
        }
    }
    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        match self.at.at {
            At::Avenue => {
                if first {
                    g.say_lines("thu_night addie queue");
                }
                if g.near("east gate", 14.0) {
                    self.at.next();
                    self.friends(g);
                }
            }
            At::Ushers => {
                if first {
                    g.week.name("the Archive");
                    g.week.name("Ushers");
                    g.band(Breed::Usher, 13, 2, "archive aisle 1", 2.0);
                    g.band(Breed::HeadUsher, 14, 1, "archive aisle 2", 1.0);
                }
                if self.at.t > 0.5 && g.left() == 0 {
                    self.at.next();
                }
            }
            At::Drawers if self.open >= DRAWERS.len() => self.at.next(),
            At::Registrar => {
                if first {
                    g.great(Breed::Registrar, 15, "registrar");
                    g.wake(Breed::Registrar, 22.0);
                    g.versus("{handle} and others", "The Registrar");
                }
                if self.at.t > 0.5 && g.left() == 0 {
                    g.finding("settled");
                    g.arena = None;
                    self.at.next();
                }
            }
            At::Closing => {
                if first {
                    g.fx.ui("bell_toll");
                    g.say_lines("thu_night closing");
                    g.week.name("the Unmaker of Maps");
                    g.emit(|j| {
                        j.str("e", "erase").num("d", 8.0);
                    });
                }
                if self.at.after(4.0, real) && g.week.gap.is_none() {
                    g.week.rub_out();
                    g.week.set("erased");
                }
                if g.near("archive out", 3.0) && self.at.t > 4.2 {
                    self.at.next();
                    g.fade(0.7, false, |g| {
                        g.party.clear();
                        g.foes.clear();
                        g.place("archive mouth");
                        let p = g.hero.pos + yaw_dir(g.hero.yaw) * 3.0;
                        let yaw = g.hero.yaw + PI;
                        g.put_at(Who::Vantage, p, yaw);
                    });
                }
            }
            _ => {}
        }
    }
    fn offers(&self, g: &Game, o: &mut Offers) {
        match self.at.at {
            At::Mouth => o.from(4.0, "down", g.spot("archive mouth"), "Go down into", "the Archive"),
            At::Drawers => o.from(2.6, DRAWERS[self.open.min(4)], g.spot(DRAWERS[self.open.min(4)]), "Open", ["Ferry", "Toll", "Wood", "Watch", "Avenue"][self.open.min(4)]),
            At::Oath => o.from(2.6, "oath", g.spot("oath"), "Read", "the oath of the Long Avenue"),
            _ => {}
        }
    }
    fn used(&mut self, g: &mut Game, what: &'static str) {
        match what {
            "down" => {
                self.at.next();
                g.fade(0.7, false, |g| {
                    g.place("archive in");
                    for f in g.foes.iter_mut().filter(|f| f.ours) {
                        f.pos = g.hero.pos;
                    }
                });
            }
            "oath" => g.read_label("oath", "thu_night oath"),
            _ if DRAWERS.contains(&what) => {
                g.fx.sound("drawer", g.spot(what), 0.9);
                self.open += 1;
            }
            _ => {}
        }
    }
    fn cue(&mut self, g: &mut Game, words: &str) -> bool {
        match words {
            "bind" => g.open("bind", ""),
            "done bind" => self.at.go(At::Avenue),
            "done read" => {
                g.week.set("the oath");
                g.week.thread("hold");
                g.week.name("the oath of the Avenue");
                g.say_lines("thu_night addie edge");
                self.at.go(At::Closing);
            }
            "forge" => {
                self.at.go(At::Forge);
                g.fade(0.7, false, |g| {
                    g.set_hour(23.8);
                    g.place("square");
                });
            }
            "good night" => g.turn_page_in(1.4),
            _ => return false,
        }
        true
    }
    fn goal(&self, g: &Game) -> Goal {
        let to = |head: &'static str, t: &str, s: &str| Goal::new(head, t).at(g.spot(s));
        match self.at.at {
            At::Bind => to("Threshold", "See the binder", "oona"),
            At::Avenue => to("Threshold", "They are waiting at the east gate", "east gate"),
            At::Mouth => to("The Archive", "Go down", "archive mouth"),
            At::Ushers => g.who_is_left(Goal::new("The Archive", "You are being shown out")),
            At::Drawers => to("The Archive", "The right order", DRAWERS[self.open.min(4)]).count(self.open as u32, 5),
            At::Registrar => Goal::new("The Archive", "The Registrar"),
            At::Oath => to("The Archive", "Read it", "oath"),
            At::Closing => to("The Archive", "Closing time", "archive out"),
            At::Vantage => Goal::new("Outside", "Somebody famous").at(g.where_is(Who::Vantage)),
            At::Forge => to("Threshold", "Take it to Joss", "joss"),
        }
    }
    keeps!();
}
