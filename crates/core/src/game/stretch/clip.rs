//! The clip: ninety seconds as the best player in the world, against somebody who has all night.
//!
//! Still thin: the plates that teach light and dodge, the lamps coming on behind him one by one, and
//! the last picture, which the wide view on Monday night repeats.

use super::kit::*;
use crate::game::hero::Sheet;

steps! {
    /// World's End. He comes down the Avenue and has everything lit.
    Fight = "fight",
    /// He has had enough.
    Blow = "blow",
}

pub const PART: Part = Part {
    key: "clip",
    day: Day::Mon,
    night: true,
    title: "Seventy seconds",
    under: "Monday, 8:11",
    steps: STEPS,
    script: include_str!("clip.txt"),
    lvl: 1,
    record: false,
    leaves: &[],
    make: || Box::new(Clip::default()),
};

/// How long he plays along.
const LASTS: f32 = 70.0;

#[derive(Default)]
struct Clip {
    at: Chain<At>,
}

impl Stretch for Clip {
    fn begin(&mut self, g: &mut Game) {
        g.role = Some(Who::Vantage);
        // Nothing has been earned yet, so there is nothing to put away: this is somebody else's.
        g.sheet = Sheet { lvl: 99, stats: [40; 6], arts: [Some("dashcut"), Some("crescent"), Some("fullstop"), Some("paperstorm")], ..Sheet::default() };
        g.set_hour(22.4);
        g.place("worlds end");
        g.rest();
        g.hero.holds = Some(Gear::Vantage);
        g.great(Breed::Hal, 99, "hal");
    }
    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        match self.at.at {
            At::Fight => {
                if first {
                    g.wake(Breed::Hal, 19.0);
                    g.say_lines("clip hal lit");
                }
                if self.at.t > LASTS {
                    self.at.next();
                }
            }
            At::Blow => {
                if first {
                    g.call_out("hal", "The lamps are lit. Go home.");
                    let s = g.spot("hal");
                    let from = g.hero.pos + Vec3::Y * 0.9;
                    g.play(Cine::new("clip", 0.2, vec![Take::still(2.6, from, s + Vec3::Y * 4.4, 0.85)], vec![]).cutting());
                }
                if self.at.t > 2.5 {
                    // The blow lands as the bell of a tram.
                    g.fx.ui("tram_bell");
                    g.sheet = Sheet::default();
                    g.turn_page_in(0.0);
                }
            }
        }
    }
    fn goal(&self, _g: &Game) -> Goal {
        Goal::new("Vantage, level 99", "Stay on your feet")
    }
    /// Nobody beats him, and nobody dies of it in a clip.
    fn beaten(&mut self, g: &mut Game) -> bool {
        g.hero.hp = 1.0;
        if self.at.at == At::Fight {
            self.at.next();
        }
        true
    }
    fn mood(&self, _g: &Game) -> Option<&'static str> {
        Some("clip")
    }
    keeps!();
}
