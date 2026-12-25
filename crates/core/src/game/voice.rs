//! What is said in passing: over the game and not in a box, one line at a time.

use super::talk::{self, Line};
use super::{Btn, Game};
use std::collections::VecDeque;

struct Said {
    who: &'static str,
    text: String,
    /// Called out in a fight: short, and replaced at once by the next.
    call: bool,
    left: f32,
    /// How long it has been waiting for its turn. Old news is not worth saying.
    age: f32,
}

#[derive(Default)]
pub struct Voice {
    now: Option<Said>,
    queue: VecDeque<Said>,
    /// Counts lines, so that the page notices a new one.
    pub n: u32,
}

impl Voice {
    /// Whoever is speaking stops in mid-sentence, because something else begins.
    pub fn hush(&mut self) {
        self.now = None;
        self.queue.clear();
    }
    /// Who is saying what, and whether it is called out.
    pub fn now(&self) -> Option<(&'static str, &str, bool)> {
        self.now.as_ref().map(|s| (s.who, s.text.as_str(), s.call))
    }
    /// Something is being said, or about to be.
    pub fn busy(&self) -> bool {
        self.now.is_some() || !self.queue.is_empty()
    }
}

/// How long a line stays: long enough for somebody who is also doing something else.
fn stays(text: &str) -> f32 {
    1.1 + text.split_whitespace().count() as f32 / 2.8
}

impl Game {
    /// Addie says something, after whatever is being said already.
    pub fn say(&mut self, text: &str) {
        self.say_as("addie", text);
    }
    /// Somebody else does: a key of the cast, `tallowgate`, `phone`.
    pub fn say_as(&mut self, who: &'static str, text: &str) {
        let text = self.fill(text);
        self.voice.queue.push_back(Said { who, left: stays(&text) * self.patience, text, call: false, age: 0.0 });
    }
    /// The same, but not again before `every` seconds have passed.
    pub fn say_once(&mut self, key: &str, every: f32, text: &str) {
        let now = self.real;
        if self.said.get(key).is_none_or(|t| now - t >= every) {
            self.said.insert(key.to_string(), now);
            self.say(text);
        }
    }
    /// Called out in a fight, at once, whatever else is being said.
    pub fn call_out(&mut self, who: &'static str, text: &str) {
        if !text.is_empty() {
            let text = self.fill(text);
            self.voice.now = Some(Said { who, left: 1.8 * self.patience, text, call: true, age: 0.0 });
            self.voice.n += 1;
        }
    }
    /// The lines under a label of the script, one after the other, each by whoever has it there.
    /// Answers and effects in between are for conversations, not for this.
    pub fn say_lines(&mut self, label: &str) {
        for step in talk::block(label) {
            if let (Line::Say(who, _, text), true) = (&step.line, step.cond.iter().all(|c| self.is_so(c))) {
                self.say_as(who, text);
            }
        }
    }
    /// One of these labels, and not the same one twice running.
    pub fn say_any(&mut self, labels: &[&str]) {
        let i = self.rng.below(labels.len().max(1));
        if let Some(l) = labels.get(i) {
            self.say_lines(l);
        }
    }

    pub(super) fn step_voice(&mut self, real: f32) {
        if self.talk.is_some() || self.title_on {
            return;
        }
        for s in &mut self.voice.queue {
            s.age += real;
        }
        self.voice.queue.retain(|s| s.age < 24.0);
        if let Some(s) = &mut self.voice.now {
            s.left -= real;
            if s.left <= 0.0 {
                self.voice.now = None;
            }
        }
        if self.voice.now.is_none() {
            if let Some(s) = self.voice.queue.pop_front() {
                self.fx.ui(sound_of(s.who));
                if s.who == "addie" {
                    self.addie.glow = 1.0;
                }
                self.voice.now = Some(s);
                self.voice.n += 1;
            }
        }
    }
}

/// The sound a voice makes while its letters appear.
pub fn sound_of(who: &str) -> &'static str {
    match who {
        "addie" => "talk_addie",
        "hal" | "halvard" | "dom" | "regards" | "toll" => "talk_low",
        "tam" | "wick" | "sol" | "passer1" => "talk_high",
        "tallowgate" | "phone" | "terms" | "bartleby" => "talk_machine",
        "memo" => "talk_cat",
        _ => "talk_mid",
    }
}

/// Used up by whoever wants to know whether a button is meant for a conversation.
pub(super) const GO_ON: [Btn; 3] = [Btn::Use, Btn::Attack, Btn::Jump];
