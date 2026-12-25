//! How the week goes: its days, its stretches, the steps inside of one, and how a page is turned.
//!
//! A stretch is one piece of the week and one file in `stretch/`. The game calls it every picture and
//! takes it out of its place while it does so; a stretch may therefore do anything to the game. It is a
//! chain of steps, and it can begin at any of them, because that is how it is loaded, tested and tried
//! out again after a fall.

use super::json::J;
use super::stretch::*;
use super::{Game, Note};
use crate::scene::{DrawList, Env};
use glam::Vec3;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default, Hash)]
pub enum Day {
    #[default]
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    /// Next week, for as long as one likes.
    Free,
}

impl Day {
    pub const ALL: [Day; 7] = [Day::Mon, Day::Tue, Day::Wed, Day::Thu, Day::Fri, Day::Sat, Day::Free];
    pub fn key(self) -> &'static str {
        ["mon", "tue", "wed", "thu", "fri", "sat", "free"][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Next week"][self as usize]
    }
    pub fn from_key(k: &str) -> Option<Day> {
        Day::ALL.into_iter().find(|d| d.key() == k)
    }
}

/// What to do now. An empty task shows nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Goal {
    pub head: &'static str,
    pub task: String,
    /// How far, or nothing: "2/3".
    pub n: String,
    pub at: Option<Vec3>,
}

impl Goal {
    pub fn new(head: &'static str, task: impl Into<String>) -> Goal {
        Goal { head, task: task.into(), ..Goal::default() }
    }
    pub fn at(self, p: Vec3) -> Goal {
        Goal { at: Some(p), ..self }
    }
    pub fn count(self, n: u32, of: u32) -> Goal {
        Goal { n: format!("{n}/{of}"), ..self }
    }
}

/// Something to press E for.
#[derive(Clone, Debug)]
pub struct Offer {
    pub what: &'static str,
    pub at: Vec3,
    /// "Open", "Sit down at", "Take".
    pub verb: &'static str,
    pub name: String,
    /// From how near.
    pub reach: f32,
}

#[derive(Default, Debug)]
pub struct Offers(pub Vec<Offer>);

impl Offers {
    pub fn add(&mut self, what: &'static str, at: Vec3, verb: &'static str, name: impl Into<String>) {
        self.0.push(Offer { what, at, verb, name: name.into(), reach: 1.9 });
    }
    /// The same from further away, or only from close by.
    pub fn from(&mut self, reach: f32, what: &'static str, at: Vec3, verb: &'static str, name: impl Into<String>) {
        self.0.push(Offer { what, at, verb, name: name.into(), reach });
    }
}

/// One stretch of the week.
#[allow(unused_variables)]
pub trait Stretch {
    /// Puts everybody in their places. Called when it begins, after loading a save inside of it, and
    /// after a fall; [`Stretch::recall`] has been called before if it begins somewhere else than at
    /// the beginning.
    fn begin(&mut self, g: &mut Game);
    /// `dt` is time in the world, which can run slowly, `real` that of whoever plays.
    fn step(&mut self, g: &mut Game, dt: f32, real: f32);
    /// Things to press E for, besides talking to people.
    fn offers(&self, g: &Game, o: &mut Offers) {}
    fn used(&mut self, g: &mut Game, what: &'static str) {}
    /// Something happened in the world.
    fn note(&mut self, g: &mut Game, n: Note) {}
    /// A `! cue ...` in a script, or an answer from the page: `done desk`, `slots nell`. True if it
    /// was meant for this.
    fn cue(&mut self, g: &mut Game, words: &str) -> bool {
        false
    }
    /// What to do now: the heading, the task, and where.
    fn goal(&self, g: &Game) -> Goal;
    fn draw(&self, g: &Game, list: &mut DrawList) {}
    /// The last word on light and weather.
    fn light(&self, g: &Game, e: &mut Env) {}
    /// More for the page: extra keys in the HUD.
    fn hud(&self, g: &Game, j: &mut J) {}
    /// Where one is inside of it, for the save file. The first word is the step.
    fn keep(&self) -> String {
        String::new()
    }
    fn recall(&mut self, s: &str) {}
    /// Health is at nothing. True if that belongs to the story and nobody has to begin again.
    fn beaten(&mut self, g: &mut Game) -> bool {
        false
    }
    /// The music that fits, if the place and the danger do not say enough.
    fn mood(&self, g: &Game) -> Option<&'static str> {
        None
    }
}

/// The steps of a stretch, in their order, each with its name. See [`steps!`].
pub trait Steps: Copy + PartialEq + PartialOrd + 'static {
    const ALL: &'static [(Self, &'static str)];
    fn key(self) -> &'static str {
        Self::ALL.iter().find(|s| s.0 == self).map_or("", |s| s.1)
    }
    fn from_key(k: &str) -> Option<Self> {
        Self::ALL.iter().find(|s| s.1 == k).map(|s| s.0)
    }
}

/// Writes down the steps of a stretch: an enum in the order of the story, a name for each (for the
/// save file, for tests and for `part=`), and the list `STEPS`.
///
/// ```ignore
/// steps! {
///     /// On the tram, in the drizzle.
///     Tram = "tram",
///     Lobby = "lobby",
/// }
/// ```
macro_rules! steps {
    ($($(#[$note:meta])* $step:ident = $key:literal),+ $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
        pub enum At {
            $($(#[$note])* $step),+
        }
        impl $crate::game::flow::Steps for At {
            const ALL: &'static [(Self, &'static str)] = &[$((At::$step, $key)),+];
        }
        pub const STEPS: &[&str] = &[$($key),+];
    };
}
pub(super) use steps;

/// `keep` and `recall` for a stretch that has nothing to remember but its step, in a field `at`.
macro_rules! keeps {
    () => {
        fn keep(&self) -> String {
            self.at.keep()
        }
        fn recall(&mut self, s: &str) {
            self.at.recall(s);
        }
    };
}
pub(super) use keeps;

/// Where a stretch has got to, and for how long it has been there.
#[derive(Debug)]
pub struct Chain<S> {
    pub at: S,
    /// Seconds, of whoever plays.
    pub t: f32,
    new: bool,
}

impl<S: Steps> Default for Chain<S> {
    fn default() -> Self {
        Chain { at: S::ALL[0].0, t: 0.0, new: true }
    }
}

impl<S: Steps> Chain<S> {
    /// Time goes by. True in the first picture of a step: the moment to set it up. That comes again
    /// when the stretch is loaded in the middle of it.
    pub fn tick(&mut self, real: f32) -> bool {
        self.t += real;
        std::mem::take(&mut self.new)
    }
    pub fn go(&mut self, s: S) {
        (self.at, self.t, self.new) = (s, 0.0, true);
    }
    /// On to whatever comes next in the list.
    pub fn next(&mut self) {
        let i = S::ALL.iter().position(|s| s.0 == self.at).unwrap_or(0);
        self.go(S::ALL[(i + 1).min(S::ALL.len() - 1)].0);
    }
    /// The same step from its beginning, after a fall.
    pub fn again(&mut self) {
        self.go(self.at);
    }
    /// Seconds have gone by since the step began, and this is the picture in which they are full.
    pub fn after(&self, secs: f32, real: f32) -> bool {
        self.t >= secs && self.t - real < secs
    }
    pub fn keep(&self) -> String {
        self.at.key().to_string()
    }
    /// Takes the first word for a step. What nobody knows is the beginning.
    pub fn recall(&mut self, s: &str) {
        self.go(s.split_whitespace().next().and_then(S::from_key).unwrap_or(S::ALL[0].0));
    }
}

/// One line of the table: everything about a stretch that one has to know without beginning it.
pub struct Part {
    /// Its name in scripts, tests, the save file, and the first word of its labels.
    pub key: &'static str,
    pub day: Day,
    /// In the world of the night.
    pub night: bool,
    pub title: &'static str,
    /// "Monday night".
    pub under: &'static str,
    pub steps: &'static [&'static str],
    pub script: &'static str,
    /// The level one has by then.
    pub lvl: u32,
    /// Ends with the nightly record and three skills to choose from.
    pub record: bool,
    /// What one has afterwards that later stretches count on, in the words of a script: `flag armed`,
    /// `promise quince`. The stretch itself has to see to it; this list is for whoever jumps past it.
    pub leaves: &'static [&'static str],
    pub make: fn() -> Box<dyn Stretch>,
}

pub static ORDER: [&Part; 17] = [
    &clip::PART,
    &mon_day::PART,
    &mon_home::PART,
    &create::PART,
    &mon_night::PART,
    &tue_day::PART,
    &tue_night::PART,
    &wed_day::PART,
    &wed_supper::PART,
    &wed_night::PART,
    &thu_dawn::PART,
    &thu_day::PART,
    &thu_night::PART,
    &fri_day::PART,
    &fri_night::PART,
    &sat::PART,
    &free::PART,
];

pub fn part(key: &str) -> Option<usize> {
    ORDER.iter().position(|p| p.key == key)
}

/// Between two stretches.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Leaf {
    /// The picture goes.
    Out,
    /// The nightly record lies on the table.
    Record,
    /// The next stretch has begun behind a page of a manga.
    Page,
    /// The picture comes.
    In,
}

/// A page that is being turned.
pub struct Turn {
    leaf: Leaf,
    t: f32,
    /// How long the picture takes to go.
    secs: f32,
}

/// How long the picture takes to come back.
const COMES: f32 = 0.7;
/// Without any interface after a new day has begun.
pub const HUSH: f32 = 1.5;

impl Game {
    /// This stretch is over: the picture goes, the record of the night and the page of the manga come
    /// if it is time for them, and then the next one.
    pub fn turn_page(&mut self) {
        self.turn_page_in(0.6);
    }
    /// The same with a longer or a shorter fade. 0 is a cut.
    pub fn turn_page_in(&mut self, secs: f32) {
        if self.turn.is_none() && self.week.part + 1 < ORDER.len() {
            self.turn = Some(Turn { leaf: Leaf::Out, t: 0.0, secs });
            self.hold_still();
        }
    }
    /// How much of the picture is gone because a page is being turned.
    pub fn turned(&self) -> f32 {
        match &self.turn {
            None => 0.0,
            Some(t) => match t.leaf {
                Leaf::Out if t.secs > 0.0 => (t.t / t.secs).min(1.0),
                Leaf::Out | Leaf::Record => 1.0,
                Leaf::Page => 0.0,
                Leaf::In => (1.0 - t.t / COMES).max(0.0),
            },
        }
    }

    pub(super) fn step_turn(&mut self, real: f32) {
        let Some(t) = &mut self.turn else { return };
        t.t += real;
        let (leaf, at) = (t.leaf, t.t);
        let part = ORDER[self.week.part];
        match leaf {
            Leaf::Out if at >= t.secs => {
                if part.record {
                    self.leaf(Leaf::Record);
                    self.open("record", part.day.key());
                } else {
                    self.next_part();
                }
            }
            Leaf::Record if self.up.is_none() => self.next_part(),
            Leaf::Page if self.up.is_none() => {
                self.turn = None;
                self.new_day();
            }
            Leaf::In if at >= COMES => self.turn = None,
            _ => {}
        }
    }
    fn leaf(&mut self, leaf: Leaf) {
        if let Some(t) = &mut self.turn {
            (t.leaf, t.t) = (leaf, 0.0);
        }
    }
    fn next_part(&mut self) {
        let (old, new) = (ORDER[self.week.part], ORDER[self.week.part + 1]);
        // The clip on the phone ends with the bell of a tram, and there is no night before Monday.
        let page = new.day != old.day;
        let i = self.week.part + 1;
        self.begin_part(i, "");
        if page {
            self.leaf(Leaf::Page);
            self.open("page", new.day.key());
        } else if self.turn.as_ref().is_some_and(|t| t.secs > 0.0) {
            self.leaf(Leaf::In);
        } else {
            // A cut is a cut on both sides.
            self.turn = None;
        }
    }
    /// The page has been turned: the day is stamped onto the living picture, and for a moment there
    /// is nothing else in it.
    fn new_day(&mut self) {
        let day = self.week.day.name().to_uppercase();
        self.emit(|j| {
            j.str("e", "day").str("t", &day);
        });
        self.fx.ui("stamp");
        self.hush = self.hush.max(HUSH);
    }

    /// Begins stretch `i` of the week at one of its steps, or at the beginning.
    pub fn begin_part(&mut self, i: usize, at: &str) {
        let part = ORDER[i];
        self.week.part = i;
        self.week.day = part.day;
        self.clear_stage();
        let mut s = (part.make)();
        if !at.is_empty() {
            s.recall(at);
        }
        self.emit(|j| {
            j.str("e", "part").str("k", part.key).str("t", part.title).str("x", part.under);
        });
        s.begin(self);
        self.stretch = Some(s);
        self.look_up();
        self.kept.clear();
        self.dress();
        self.hero.body.settle(&self.stage);
        self.cam.jump(self.hero.pos, self.hero.yaw);
        self.fx.clear();
    }

    /// Calls the present stretch, which lies outside of the game for so long.
    pub(super) fn with_stretch<R>(&mut self, f: impl FnOnce(&mut dyn Stretch, &mut Game) -> R) -> Option<R> {
        let mut s = self.stretch.take()?;
        let r = f(&mut *s, self);
        // It may have begun another one in the meantime.
        self.stretch.get_or_insert(s);
        Some(r)
    }

    /// Notes, cues and time for the stretch, and what it wants now.
    pub(super) fn step_stretch(&mut self, dt: f32, real: f32) {
        for n in std::mem::take(&mut self.notes) {
            self.with_stretch(|s, g| s.note(g, n));
        }
        for c in std::mem::take(&mut self.cues) {
            let meant = self.with_stretch(|s, g| s.cue(g, &c)).unwrap_or(false);
            // Whatever nobody waits for has only one meaning: go on.
            debug_assert!(meant || c.starts_with("done ") || self.title_on, "{}: nobody waits for {c}", ORDER[self.week.part].key);
        }
        self.with_stretch(|s, g| s.step(g, dt, real));
        self.look_up();
        // Whatever has been reached is kept.
        let keep = self.stretch.as_ref().map_or(String::new(), |s| s.keep());
        if keep != self.kept && self.hero.act != super::hero::Act::Dead {
            self.kept = keep;
            self.save();
        }
    }
    /// Asks the stretch what there is to do, and what there is to press E for.
    pub(super) fn look_up(&mut self) {
        let Some(s) = self.stretch.take() else { return };
        self.goal = s.goal(self);
        let mut o = Offers::default();
        s.offers(self, &mut o);
        self.offers = o.0;
        self.stretch = Some(s);
    }

    /// The name of the present stretch, and of the step it is in.
    pub fn part(&self) -> &'static Part {
        ORDER[self.week.part]
    }
    pub fn step_key(&self) -> String {
        self.stretch.as_ref().map_or(String::new(), |s| s.keep().split_whitespace().next().unwrap_or("").to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn the_week_is_in_order() {
        let mut keys = HashSet::new();
        for (i, p) in ORDER.iter().enumerate() {
            assert!(keys.insert(p.key), "{} twice", p.key);
            assert_eq!(part(p.key), Some(i));
            assert!(!p.steps.is_empty(), "{} has no steps", p.key);
            let steps: HashSet<_> = p.steps.iter().collect();
            assert_eq!(steps.len(), p.steps.len(), "{}: a step twice", p.key);
            if i > 0 {
                assert!(ORDER[i - 1].day <= p.day, "{} goes back in time", p.key);
                assert!(ORDER[i - 1].lvl <= p.lvl, "{} makes one weaker", p.key);
            }
        }
    }
}
