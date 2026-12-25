//! Wednesday evening: a noodle bar in the rain. Two of three secrets are out.
//!
//! Still thin: eating, steam, and what each of them does with their hands when the wrong name is said.

use super::kit::*;

steps! {
    /// In from the rain.
    Door = "door",
    /// Nell says more than eleven words.
    Supper = "supper",
    /// Somebody famous has written.
    Letter = "letter",
}

pub const PART: Part = Part {
    key: "wed_supper",
    day: Day::Wed,
    night: false,
    title: "Eleven Words",
    under: "Wednesday evening",
    steps: STEPS,
    script: include_str!("wed_supper.txt"),
    lvl: 9,
    record: false,
    leaves: &["flag knows quiet", "flag knows wick", "offer refuse"],
    make: || Box::new(WedSupper::default()),
};

#[derive(Default)]
struct WedSupper {
    at: Chain<At>,
}

impl Stretch for WedSupper {
    fn begin(&mut self, g: &mut Game) {
        g.set_hour(19.2);
        g.air.storm = 0.8;
        g.stand(Who::Sol, "noodle sol", Habit::Work(Move::Pick, 5.0));
        g.seat(Who::Nell, "noodle 1");
        g.holds(Who::Nell, Some(Gear::Chopsticks));
        g.seat(Who::Tam, "noodle 2");
        if self.at.at == At::Door { g.place("street you") } else { g.seat_hero("noodle you") }
    }
    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        match self.at.at {
            At::Supper if first => {
                g.sit_down("noodle you");
                g.week.name("the noodle bar");
                g.chat("wed_supper table");
            }
            At::Letter if first => g.phone_label("chat", "wed_supper letter"),
            _ => {}
        }
    }
    fn offers(&self, g: &Game, o: &mut Offers) {
        if self.at.at == At::Door {
            o.add("sit", g.spot("noodle you"), "Sit down between", "Nell and Tam");
        }
    }
    fn used(&mut self, _g: &mut Game, what: &'static str) {
        if what == "sit" {
            self.at.go(At::Supper);
        }
    }
    fn cue(&mut self, g: &mut Game, words: &str) -> bool {
        match words {
            "said" => self.at.go(At::Letter),
            "done phone" => g.turn_page_in(1.2),
            _ => return false,
        }
        true
    }
    fn goal(&self, g: &Game) -> Goal {
        match self.at.at {
            At::Door => Goal::new("Wednesday evening", "Get out of the rain").at(g.spot("noodle you")),
            _ => Goal::default(),
        }
    }
    keeps!();
}
