//! Next week, for as long as one likes.
//!
//! Still thin: the days of one minute, bounties, tears in the sky, duels, and the three drafts in the
//! Registrar's bottom drawer.

use super::kit::*;
use crate::game::foe::Nest;

steps! {
    /// Threshold, and everything around it.
    Week = "week",
}

pub const PART: Part = Part {
    key: "free",
    day: Day::Free,
    night: true,
    title: "Next Week",
    under: "Next week",
    steps: STEPS,
    script: include_str!("free.txt"),
    lvl: 23,
    record: false,
    leaves: &[],
    make: || Box::new(Free::default()),
};

#[derive(Default)]
struct Free {
    at: Chain<At>,
}

impl Stretch for Free {
    fn begin(&mut self, g: &mut Game) {
        g.set_hour(9.0);
        g.clock = true;
        g.place("square");
        g.addie.gone = false;
        g.week.set("armed");
        // He is gone, for everybody. The lamps are dark.
        g.wicks.fill(0.0);
        g.stand(Who::Quince, "quince", Habit::Stand(&[Move::Pick]));
        g.stand(Who::Joss, "joss", Habit::Work(Move::Hammer, 6.0));
        g.stand(Who::Oona, "oona", IDLE);
        g.stand(Who::Pym, "pym", IDLE);
        g.stand(Who::Quiet, "board", IDLE);
        g.stand(Who::Passer0, "square", Habit::Stroll(&["square", "west gate", "pym", "board"]));
        g.stand(Who::Passer3, "east gate", Habit::Stroll(&["east gate", "oona", "joss"]));
        g.nests = vec![
            Nest::new(Breed::Blot, 18, g.spot("blots 1"), 12.0, 4, 70.0),
            Nest::new(Breed::RedBlot, 20, g.spot("blots 3"), 10.0, 3, 90.0),
            Nest::new(Breed::Crease, 21, g.spot("paperwood deep"), 14.0, 4, 120.0),
            Nest::new(Breed::Wickling, 22, g.spot("avenue mid"), 12.0, 4, 120.0),
        ];
    }
    fn step(&mut self, _g: &mut Game, _dt: f32, real: f32) {
        self.at.tick(real);
    }
    fn goal(&self, _g: &Game) -> Goal {
        Goal::default()
    }
    keeps!();
}
