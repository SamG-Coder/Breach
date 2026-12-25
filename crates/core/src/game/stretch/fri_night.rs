//! Friday night: Lindqvist v. Tallowgate.
//!
//! Still thin: nearly everything. The three phases follow one another here with plain fights in them;
//! the eye, the crowd and its lights, the call, the handle, the oath read aloud and the sunrise are
//! for whoever writes the last night.

use super::kit::*;

steps! {
    /// Everybody one knows, before the gate.
    Gate = "gate",
    /// By lamplight. There is a plan.
    Plan = "plan",
    /// In the dark. The plan is broken.
    Crowd = "crowd",
    /// The last lamp. Nobody fights any more.
    Stay = "stay",
    /// The sun over the Avenue.
    Dawn = "dawn",
    /// A sheet of paper on the ground.
    Fold = "fold",
}

pub const PART: Part = Part {
    key: "fri_night",
    day: Day::Fri,
    night: true,
    title: "Until Morning",
    under: "Friday night",
    steps: STEPS,
    script: include_str!("fri_night.txt"),
    lvl: 19,
    record: true,
    leaves: &["flag relieved", "promise addie", "keep quince", "keep quiet", "keep hal", "keep regards", "keep addie", "thread stay", "thread hold", "thread nod", "thread carter", "thread kerb", "thread number", "thread pencil", "thread regards", "thread theory", "thread notch"],
    make: || Box::new(FriNight::default()),
};

/// How long the dark holds out.
const NIGHT: f32 = 70.0;

#[derive(Default)]
struct FriNight {
    at: Chain<At>,
}

impl Stretch for FriNight {
    fn begin(&mut self, g: &mut Game) {
        g.set_hour(match self.at.at {
            At::Gate | At::Plan => 23.9,
            At::Crowd | At::Stay => 2.0,
            At::Dawn | At::Fold => 6.4,
        });
        g.place(if self.at.at == At::Gate { "east gate" } else { "worlds end" });
        g.addie.gone = self.at.at >= At::Dawn;
        for (w, s) in [(Who::Quince, "avenue head"), (Who::Pym, "avenue head"), (Who::Joss, "avenue head"), (Who::Oona, "avenue head")] {
            let i = g.stand(w, s, IDLE);
            g.folk[i].pos += yaw_dir(w as usize as f32) * 2.4;
        }
        if self.at.at == At::Gate {
            g.stand(Who::Quiet, "avenue head", IDLE);
        } else if self.at.at < At::Stay {
            for w in [Who::Quiet, Who::Wick, Who::Regards] {
                let p = g.hero.pos + yaw_dir(w as usize as f32) * 2.0;
                g.join(w, p);
            }
        }
        if self.at.at >= At::Crowd {
            g.wicks.fill(0.0);
        }
        if self.at.at >= At::Stay {
            let i = g.stand(Who::Hal, "hal", IDLE);
            g.folk[i].aloof = self.at.at == At::Stay;
        }
    }
    fn step(&mut self, g: &mut Game, _dt: f32, real: f32) {
        let first = self.at.tick(real);
        match self.at.at {
            At::Plan => {
                if first {
                    self.fight(g);
                    g.versus("Lindqvist", "Tallowgate");
                    g.week.name("the folding away of the world");
                    g.week.thread("theory");
                }
                if self.done(g, 0.6) {
                    self.at.next();
                }
            }
            At::Crowd => {
                if first {
                    self.fight(g);
                    g.wicks.fill(0.0);
                    g.fx.ui("lamp_off");
                    g.week.name("the crowd and its lights");
                    let crowd = [Who::Passer0, Who::Passer1, Who::Passer2, Who::Passer3, Who::Passer4, Who::Passer5];
                    for (i, s) in crate::sets::spots::crowd().iter().take(24).enumerate() {
                        let s = g.world.spot(s);
                        let k = g.extra(crowd[i % 6], s.pos, s.yaw, IDLE);
                        g.folk[k].takes(Some(Gear::Lantern));
                    }
                    g.week.thread("number");
                    g.week.thread("carter");
                }
                if self.done(g, 0.3) {
                    self.at.next();
                }
            }
            At::Stay => {
                if first {
                    g.end_fight();
                    g.party.clear();
                    g.foes.clear();
                    g.hero.armed = 0.0;
                    g.week.name("staying");
                    if g.person(Who::Hal).is_none() {
                        let i = g.stand(Who::Hal, "hal", IDLE);
                        g.folk[i].aloof = true;
                    }
                    g.chat("fri_night addie unfold");
                    g.drift_to(6.4, NIGHT);
                }
                if self.at.t > NIGHT && g.talk.is_none() {
                    self.at.next();
                }
            }
            At::Dawn if first => {
                g.wicks.fill(0.0);
                if let Some(i) = g.person(Who::Hal) {
                    g.folk[i].aloof = false;
                }
            }
            At::Fold if first => {
                for (k, _, _) in crate::game::week::PROMISES {
                    g.keep_word(k);
                }
            }
            _ => {}
        }
    }
    fn offers(&self, g: &Game, o: &mut Offers) {
        match self.at.at {
            At::Gate => o.from(4.0, "gate", g.spot("avenue head"), "Go through", "the gate"),
            At::Fold => o.from(3.0, "sheet", g.spot("worlds end"), "Pick up", "a sheet of paper"),
            _ => {}
        }
    }
    fn used(&mut self, g: &mut Game, what: &'static str) {
        match what {
            "gate" => {
                self.at.next();
                g.fade(0.7, false, |g| {
                    g.place("worlds end");
                    for w in [Who::Quiet, Who::Wick, Who::Regards] {
                        g.leave(w);
                        let p = g.hero.pos + yaw_dir(w as usize as f32) * 2.0;
                        g.join(w, p);
                    }
                });
            }
            "sheet" => {
                g.fx.ui("fold");
                g.addie.gone = false;
                g.chat("fri_night addie fold");
            }
            _ => {}
        }
    }
    fn cue(&mut self, g: &mut Game, words: &str) -> bool {
        match words {
            "gone home" => {
                g.week.set("relieved");
                let by = g.fill("{handle} and others");
                g.announce("THE LAST LAMPLIGHTER HAS BEEN RELIEVED OF HIS OATH", &by, "");
                g.send(Who::Hal, "avenue mid", 1.7);
                self.at.go(At::Fold);
            }
            "folded" => g.turn_page_in(1.6),
            _ => return false,
        }
        true
    }
    fn goal(&self, g: &Game) -> Goal {
        match self.at.at {
            At::Gate => Goal::new("Friday, 23:58", "Whenever you are ready").at(g.spot("avenue head")),
            At::Plan => Goal::new("World's End", "Keep him busy with the lamps"),
            At::Crowd => Goal::new("World's End", "Somebody else's light"),
            At::Stay => Goal::new("World's End", "Stay until morning"),
            At::Dawn => Goal::new("World's End", "He has something to ask").at(g.where_is(Who::Hal)),
            At::Fold => Goal::new("World's End", "There is something on the ground").at(g.spot("worlds end")),
        }
    }
    fn light(&self, _g: &Game, e: &mut Env) {
        if self.at.at == At::Crowd {
            e.exposure *= 1.15;
        }
    }
    keeps!();
}

impl FriNight {
    fn fight(&self, g: &mut Game) {
        g.end_fight();
        g.great(Breed::Hal, 24, "hal");
        if let Some(i) = g.foe(Breed::Hal) {
            g.foes[i].spared = true;
            g.foes[i].max = g.atk() * 240.0;
            g.foes[i].hp = g.foes[i].max;
        }
        g.wake(Breed::Hal, 19.0);
    }
    /// So much of his health is left, or it has taken long enough.
    fn done(&self, g: &Game, left: f32) -> bool {
        let weak = g.foe(Breed::Hal).is_some_and(|i| g.foes[i].hp < g.foes[i].max * left);
        self.at.t > 0.5 && (weak || self.at.t > 120.0)
    }
}
