//! What one has learned: skills that work by themselves, arts on the keys 1 to 4, and what two of
//! them become when Oona binds them.
//!
//! Still thin: arts are shapes from the engine (`spell.rs`), and nothing that works by itself works
//! yet. `Game::skill("slipstream")` tells the fighting which level it has; 0 is none.

use super::spell::{Form, Spell};
use super::Game;
use crate::fx::Elem;

/// What the game counts all night.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Habit {
    Parry,
    Dodge,
    Counter,
    Sprint,
    Height,
    Heavy,
    Behind,
    Patience,
    Reading,
    Friends,
    Light,
    Greed,
}

/// Each with its name in the record and what one is told about it.
pub const HABITS: [(Habit, &str, &str); 12] = [
    (Habit::Parry, "Parries", "You met {n} blows with steel."),
    (Habit::Dodge, "Late dodges", "You dodged late {n} times."),
    (Habit::Counter, "Counters", "You had the last word {n} times."),
    (Habit::Sprint, "Running", "You were in a hurry for {n} seconds."),
    (Habit::Height, "From above", "You came from above {n} times."),
    (Habit::Heavy, "Heavy blows", "You meant it {n} times."),
    (Habit::Behind, "From behind", "You found {n} backs."),
    (Habit::Patience, "Patience", "You waited {n} times, and it paid."),
    (Habit::Reading, "Reading", "You read {n} clauses to the end."),
    (Habit::Friends, "Standing by", "You stood by somebody {n} times."),
    (Habit::Light, "Light", "You looked after {n} lamps."),
    (Habit::Greed, "Greed", "You went back for {n} coins."),
];

/// An art: its shape, and how long until it is there again.
pub struct Art {
    pub shape: Spell,
    pub wait: f32,
}

pub struct Entry {
    pub key: &'static str,
    pub name: &'static str,
    pub text: &'static str,
    /// The habit it comes from. Bound ones come from two skills instead.
    pub habit: Option<Habit>,
    pub art: Option<Art>,
}

const fn own(key: &'static str, name: &'static str, habit: Habit, text: &'static str) -> Entry {
    Entry { key, name, text, habit: Some(habit), art: None }
}
const fn art_of(key: &'static str, name: &'static str, habit: Habit, wait: f32, shape: Spell, text: &'static str) -> Entry {
    Entry { key, name, text, habit: Some(habit), art: Some(Art { shape, wait }) }
}
const fn bound(key: &'static str, name: &'static str, text: &'static str) -> Entry {
    Entry { key, name, text, habit: None, art: None }
}

pub static ENTRIES: [Entry; 20] = [
    own("slipstream", "Slipstream", Habit::Dodge, "A late dodge makes you faster for a while."),
    own("countersign", "Countersign", Habit::Parry, "A late parry answers by itself."),
    own("redpen", "Red Pen", Habit::Behind, "A blow into the back marks where the next one hurts more."),
    own("longstride", "Long Stride", Habit::Sprint, "Running costs less breath, and nothing at all outside of a fight."),
    own("backspace", "Backspace", Habit::Patience, "The first blow you take is undone if you answer it at once."),
    own("secondwind", "Second Wind", Habit::Friends, "Out of breath once, you get half of it back at once."),
    own("smallprint", "Small Print", Habit::Reading, "Every oath shows one clause more."),
    own("quickdraught", "Quick Draught", Habit::Greed, "A draught is drunk in half the time."),
    art_of("dashcut", "Dash Cut", Habit::Sprint, 14.0, Spell::new(Elem::Wind, Form::Step, 1, 1.0), "Through them, and out on the other side."),
    art_of("crescent", "Crescent", Habit::Counter, 18.0, Spell::new(Elem::Wind, Form::Rift, 2, 1.0), "A cut that goes on without you."),
    art_of("fullstop", "Full Stop", Habit::Heavy, 24.0, Spell::new(Elem::Earth, Form::Nova, 1, 1.2), "Everything within reach has heard you."),
    art_of("wickfire", "Wickfire", Habit::Light, 30.0, Spell::new(Elem::Fire, Form::Edge, 1, 1.0), "Your weapon carries a flame. Not everybody is allowed to hit it."),
    art_of("afterimage", "Afterimage", Habit::Dodge, 30.0, Spell::new(Elem::Shade, Form::Ward, 1, 1.0), "Somebody who looks like you takes the next blow."),
    art_of("paperstorm", "Paper Storm", Habit::Height, 40.0, Spell::new(Elem::Light, Form::Rain, 3, 1.0), "Two hundred pages, all at once."),
    bound("replyall", "Reply All", "A parry answers everybody around you."),
    bound("permylast", "Per My Last Email", "The same cut again, harder."),
    bound("outofoffice", "Out of Office", "Gone for two seconds. They look for you."),
    bound("carboncopy", "Carbon Copy", "The wave repeats itself."),
    bound("harddeadline", "Hard Deadline", "The next breach goes off like a bomb."),
    bound("longweekend", "Long Weekend", "You heal, slowly, for longer than anybody expected."),
];

pub fn entry(key: &str) -> Option<&'static Entry> {
    ENTRIES.iter().find(|e| e.key == key)
}
pub fn art(key: &str) -> Option<&'static Art> {
    entry(key).and_then(|e| e.art.as_ref())
}

/// One that has been learned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skill {
    pub key: &'static str,
    pub lvl: u32,
    /// How often it was put to good use, and how often at all.
    pub good: u32,
    pub uses: u32,
}
/// Good uses it takes to get to level two and three.
pub const GROWS: [u32; 2] = [10, 25];

impl Game {
    /// The level of a skill, 0 if one does not have it.
    pub fn skill(&self, key: &str) -> u32 {
        self.sheet.skill(key).map_or(0, |s| s.lvl)
    }
    /// One more use of an art: how many there have been.
    pub(super) fn used_art(&mut self, key: &str) -> u32 {
        let Some(s) = self.sheet.skills.iter_mut().find(|s| s.key == key) else { return 1 };
        s.uses += 1;
        s.uses
    }
    /// Learns one, and puts an art on the first key that is free. False if it is known already.
    pub fn gain_skill(&mut self, key: &str) -> bool {
        let Some(e) = entry(key).filter(|_| self.skill(key) == 0) else { return false };
        self.sheet.skills.push(Skill { key: e.key, lvl: 1, good: 0, uses: 0 });
        if let (Some(_), Some(free)) = (&e.art, self.sheet.arts.iter().position(|a| a.is_none())) {
            self.sheet.arts[free] = Some(e.key);
        }
        self.emit(|j| {
            j.str("e", "skill").str("k", e.key).str("n", e.name).int("lvl", 1).str("how", "kept");
        });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_habit_leads_to_something() {
        let mut keys = HashSet::new();
        for e in &ENTRIES {
            assert!(keys.insert(e.key), "{} twice", e.key);
            assert!(e.name.len() <= 20, "{} is no name to call out", e.name);
        }
        for (i, h) in HABITS.iter().enumerate() {
            assert_eq!(h.0 as usize, i);
            assert!(ENTRIES.iter().any(|e| e.habit == Some(h.0)), "nothing comes of {:?}", h.0);
        }
    }
}
