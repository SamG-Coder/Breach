//! Wednesday night: the servers are down, the world is empty, and somebody lights the lamps because it
//! is his job.
//!
//! Still thin: the wicks one lights together, carrying the flame, the blow he takes himself, and the
//! long silences. He walks as a person here, five metres tall, not as an enemy.

use super::kit::*;

steps! {
    /// Ten past one. The visor lights up by itself.
    Wake = "wake",
    /// Down the Avenue, beside him.
    Walk = "walk",
    /// Somebody wants the light.
    Thieves = "thieves",
    /// The last lamp.
    Last = "last",
}

pub const PART: Part = Part {
    key: "wed_night",
    day: Day::Wed,
    night: true,
    title: "Maintenance",
    under: "Wednesday night",
    steps: STEPS,
    script: include_str!("wed_night.txt"),
    lvl: 9,
    record: true,
    leaves: &["skill wickfire", "promise hal", "thread carter", "thread stay", "thread kerb"],
    make: || Box::new(WedNight::default()),
};

#[derive(Default)]
struct WedNight {
    at: Chain<At>,
    /// How many of the lamps burn.
    lit: usize,
}

impl Stretch for WedNight {
    fn begin(&mut self, g: &mut Game) {
        g.set_hour(1.2);
        let (me, him) = match self.at.at {
            At::Wake => ("east gate", "avenue head"),
            At::Walk => ("avenue head", "avenue head"),
            At::Thieves => ("avenue mid", "avenue mid"),
            At::Last => ("worlds end", "worlds end"),
        };
        g.place(me);
        g.addie.gone = false;
        let i = g.stand(Who::Hal, him, IDLE);
        g.folk[i].pos += Vec3::Z * 1.8;
        let n = g.wicks.len();
        self.lit = if self.at.at < At::Thieves { 4 } else { n / 2 };
        for (k, w) in g.wicks.iter_mut().enumerate() {
            *w = if k < self.lit { 1.0 } else { 0.0 };
        }
    }
    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        // He lights them as he passes.
        if let Some(i) = g.person(Who::Hal) {
            let p = g.folk[i].pos;
            for (k, l) in g.world.avenue.iter().enumerate() {
                if flat(l.pos - p).length() < 6.5 && g.wicks[k] == 0.0 {
                    g.wicks[k] = 0.02;
                    g.fx.sound("lamp_on", l.pos, 0.8);
                }
            }
        }
        for w in &mut g.wicks {
            if *w > 0.0 {
                *w = (*w + real * 0.8).min(1.0);
            }
        }
        match self.at.at {
            At::Wake if first => {
                g.week.name("the empty Avenue");
                g.say_lines("wed_night addie empty");
            }
            At::Walk => {
                if first {
                    g.send(Who::Hal, "avenue mid", 2.2);
                    g.say_lines("wed_night hal walk");
                }
                if g.near("avenue mid", 14.0) && g.there(Who::Hal) {
                    self.at.next();
                }
            }
            At::Thieves => {
                if first {
                    g.band(Breed::Wickling, 9, 4, "avenue mid", 7.0);
                    g.week.name("Wicklings");
                }
                if self.at.t > 0.5 && g.left() == 0 {
                    g.send(Who::Hal, "worlds end", 2.6);
                    self.at.next();
                }
            }
            _ => {}
        }
    }
    fn cue(&mut self, g: &mut Game, words: &str) -> bool {
        match words {
            "walk" => self.at.go(At::Walk),
            "last lamp" => {
                g.wicks.fill(1.0);
                g.fx.ui("lamp_on");
                g.turn_page_in(1.6);
            }
            _ => return false,
        }
        true
    }
    fn goal(&self, g: &Game) -> Goal {
        let him = g.person(Who::Hal).map_or(g.spot("avenue mid"), |i| g.folk[i].pos);
        match self.at.at {
            At::Wake => Goal::new("Nobody is online", "Somebody is lighting lamps").at(him),
            At::Walk => Goal::new("The Long Avenue", "Walk with him").at(g.spot("avenue mid")),
            At::Thieves => g.who_is_left(Goal::new("The Long Avenue", "Keep them off the flame")),
            At::Last => Goal::new("World's End", "See it to the last one").at(him),
        }
    }
    keeps!();
}
