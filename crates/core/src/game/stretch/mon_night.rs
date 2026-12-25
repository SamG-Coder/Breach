//! Monday night: out of the sky, into the grass, over a bridge, and then he comes down the road.
//!
//! Still thin: the fall itself and the kite, the lamps coming on along the road, the carter with the
//! lantern, how he looks at Addie, and the picture in which the wick is served.

use super::kit::*;

steps! {
    /// Lying in the grass. Something made of paper is talking.
    Fall = "fall",
    /// The wide view.
    View = "view",
    /// The first Blot of one's life.
    One = "one",
    /// And three of them at once.
    Three = "three",
    /// The road down to the bridge.
    Road = "road",
    /// A tollhouse that turns out to be somebody.
    Toll = "toll",
    /// His bell has called every Blot in the gorge, and it is getting dark.
    Run = "run",
    /// The Last Lamplighter.
    Hal = "hal",
    /// A burning wick on one's palm.
    Served = "served",
    /// An inn bed, by the window.
    Bed = "bed",
}

pub const PART: Part = Part {
    key: "mon_night",
    day: Day::Mon,
    night: true,
    title: "Served",
    under: "Monday night",
    steps: STEPS,
    script: include_str!("mon_night.txt"),
    lvl: 1,
    record: true,
    leaves: &["flag armed", "flag served", "flag notch", "flag toll done", "give key", "promise quince", "skill slipstream", "thread notch", "thread carter", "thread kerb", "coin 40"],
    make: || Box::new(MonNight::default()),
};

/// Nobody lasts longer than this against him, on a Monday.
const LASTS: f32 = 90.0;

#[derive(Default)]
struct MonNight {
    at: Chain<At>,
    /// How many Blots this step began with.
    blots: usize,
}

impl MonNight {
    /// How many Blots are left to turn back, and where the nearest is.
    fn blots(&self, g: &Game) -> Goal {
        let near = g.foes.iter().filter(|f| f.alive() && f.breed == Breed::Blot).min_by(|a, b| a.pos.distance(g.hero.pos).total_cmp(&b.pos.distance(g.hero.pos)));
        let left = g.foes.iter().filter(|f| f.alive() && f.breed == Breed::Blot).count().min(self.blots);
        let goal = Goal::new("Landfall", "Turn back the Blots").count((self.blots - left) as u32, self.blots as u32);
        near.map_or(goal.clone(), |f| goal.at(f.pos))
    }
    /// Past him, one way or another.
    fn across(&mut self, g: &mut Game) {
        g.week.set("toll done");
        self.at.go(At::Run);
    }
}

impl Stretch for MonNight {
    fn begin(&mut self, g: &mut Game) {
        g.week.set("armed");
        let (spot, hour) = match self.at.at {
            At::Fall | At::View => ("landfall", 17.2),
            At::One => ("landfall view", 17.4),
            At::Three => ("blots 1", 17.6),
            At::Road => ("blots 3", 17.9),
            At::Toll => ("toll board", 18.2),
            At::Run => ("toll keeper", 18.6),
            At::Hal => ("toll far", 20.6),
            At::Served => ("toll far", 21.0),
            At::Bed => ("inn bed", 6.6),
        };
        g.set_hour(hour);
        g.place(spot);
        g.addie.gone = self.at.at == At::Fall;
        g.stand(Who::Quince, "quince", Habit::Stand(&[Move::Pick]));
        g.stand(Who::Pym, "pym", IDLE);
        // Somebody else who came out of the crack today.
        g.stand(Who::Passer5, "toll board", IDLE);
        if self.at.at < At::Run {
            g.great(Breed::Toll, 3, "toll keeper");
        }
    }

    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        match self.at.at {
            At::Fall => {
                if first {
                    g.hero.go(Act::Lie, 0.0);
                    g.week.name("Addie");
                }
                if self.at.after(2.6, real) {
                    g.addie.gone = false;
                    g.chat("mon_night addie awake");
                }
                if self.at.t > 3.0 && g.talk.is_none() {
                    g.hero.go(Act::Do(Move::Rise), 0.3);
                    self.at.next();
                }
            }
            At::View => {
                if g.near("landfall view", 4.0) && g.cine.is_none() {
                    let (me, to) = (g.spot("landfall view"), g.spot("square"));
                    let back = flat(me - to).normalize_or(Vec3::Z);
                    let take = Take::new(2.5, (me + back * 5.0 + Vec3::Y * 2.0, me + back * 6.4 + Vec3::Y * 2.6), (to + Vec3::Y * 40.0, to + Vec3::Y * 34.0), 0.9);
                    g.play(Cine::new("view", 0.8, vec![take], vec![]));
                    g.caption("title", "BREACH", "", 2.4);
                    self.at.next();
                }
            }
            At::One | At::Three => {
                if first {
                    let (n, spot) = if self.at.at == At::One { (1, "blots 1") } else { (3, "blots 2") };
                    self.blots = n;
                    g.band(Breed::Blot, 1, n, spot, 3.5);
                    g.week.name("Blots");
                    g.learn(if n == 1 { "strike" } else { "dodge" });
                }
                if self.at.t > 0.5 && !g.foes.iter().any(|f| f.alive() && f.breed == Breed::Blot) {
                    self.at.next();
                }
            }
            At::Road if first => {
                g.drift_to(18.2, 40.0);
                g.say_lines("mon_night addie road");
            }
            At::Toll => {
                if self.at.t > 0.5 && g.near("toll keeper", 13.0) && g.foe(Breed::Toll).is_some_and(|i| !g.foes[i].aware) {
                    g.wake(Breed::Toll, 0.0);
                    g.versus("{handle}", "The Toll Keeper");
                }
                if self.at.t > 0.5 && g.foe(Breed::Toll).is_none_or(|i| !g.foes[i].alive()) {
                    g.finding("settled");
                    self.across(g);
                }
            }
            At::Run => {
                if first {
                    g.fx.ui("bell_toll");
                    g.drift_to(20.6, 12.0);
                    g.band(Breed::Blot, 2, 5, "toll board", 5.0);
                }
                if g.near("toll far", 9.0) {
                    g.end_fight();
                    self.at.next();
                }
            }
            At::Hal => {
                if first {
                    // He comes to meet us, from the town.
                    let p = g.hero.pos + flat(g.spot("west gate") - g.hero.pos).normalize_or(Vec3::X) * 14.0;
                    g.great(Breed::Hal, 40, "west gate");
                    if let Some(i) = g.foe(Breed::Hal) {
                        g.foes[i].pos = p.with_y(g.world.floor(p + Vec3::Y * 2.0));
                    }
                    g.wake(Breed::Hal, 0.0);
                    g.versus("{handle}", "The Last Lamplighter");
                    g.say_lines("mon_night hal");
                }
                if self.at.t > LASTS {
                    self.at.next();
                }
            }
            At::Served => {
                if first {
                    g.end_fight();
                    g.finding("adjourned");
                    g.week.set("served");
                    g.week.set("notch");
                    g.week.thread("notch");
                    g.week.notes.push(("Served".into(), "World's End. Friday, midnight.".into()));
                    g.week.name("SERVED");
                    g.hero.go(Act::Lie, 0.4);
                    g.emit(|j| {
                        j.str("e", "served");
                    });
                    g.fx.ui("served");
                }
                if self.at.after(4.0, real) {
                    g.fade(0.9, false, |g| {
                        g.set_hour(6.6);
                        g.place("inn bed");
                        g.hero.go(Act::Lie, 0.0);
                    });
                    self.at.next();
                }
            }
            At::Bed if self.at.after(2.2, real) => g.stand_hero(),
            _ => {}
        }
    }

    fn offers(&self, g: &Game, o: &mut Offers) {
        if matches!(self.at.at, At::Road | At::Toll) {
            o.add("board", g.spot("toll board"), "Read", "his terms");
        }
        if self.at.at == At::Bed && g.week.word("quince").is_some() {
            o.add("out", g.spot("inn door"), "Log off at", "the door");
        }
    }
    fn used(&mut self, g: &mut Game, what: &'static str) {
        match what {
            "board" => g.read_label("board", "mon_night board"),
            "out" => g.turn_page(),
            _ => {}
        }
    }
    fn cue(&mut self, g: &mut Game, words: &str) -> bool {
        match words {
            "done read" => {
                if self.at.at == At::Road {
                    self.at.next();
                }
            }
            "pay" => {
                g.sheet.coin = g.sheet.coin.saturating_sub(10);
                g.foes.retain(|f| f.breed != Breed::Toll);
                g.week.set("toll paid");
                self.across(g);
            }
            _ => return false,
        }
        true
    }
    fn goal(&self, g: &Game) -> Goal {
        let to = |head: &'static str, t: &str, s: &str| Goal::new(head, t).at(g.spot(s));
        match self.at.at {
            At::View => to("Landfall", "Look around", "landfall view"),
            At::One | At::Three => self.blots(g),
            At::Road => to("Landfall", "Read the board at the bridge", "toll board"),
            At::Toll => to("Tollbridge", "Get past the Toll Keeper", "toll keeper"),
            At::Run => to("Tollbridge", "Run", "toll far"),
            At::Hal => Goal::new("The Last Lamplighter", "Stay on your feet"),
            At::Bed if g.week.word("quince").is_some() => to("Threshold", "Go to the door", "inn door"),
            At::Bed => to("Threshold", "Somebody is waiting for you", "quince"),
            _ => Goal::default(),
        }
    }
    /// He beats everybody, and it is the best thing that could have happened.
    fn beaten(&mut self, g: &mut Game) -> bool {
        let his = self.at.at == At::Hal;
        if his {
            g.hero.hp = 1.0;
            g.hero.go(Act::Down, 0.05);
            self.at.next();
        }
        his || self.at.at > At::Hal
    }
    keeps!();
}
