//! Conversations: reads the scripts of the stretches, performs them, and films them.
//!
//! Every stretch has a script beside it (`stretch/<name>.txt`), in this format:
//!
//! ```text
//! # A comment.
//! = mon_day dom              a label; it begins with the name of the stretch. Pressing E on Dom starts
//!                            "mon_day dom <step>" if there is one, otherwise "mon_day dom"
//! dom: Morning.              who, and what they say: a key of the cast, or `you addie tallowgate phone
//!                            terms memo bartleby boards`. At most 20 words
//! dom (tired): Morning.      the same with a face, see `Mood::named`
//! [met dom] dom: You again.  only if all of these hold, separated by commas; `!` is not
//! ? It's a folder. -> mon_day dom folder      an answer, and where it leads. They follow a line
//! -> mon_day dom done        goes on there
//! ~ mon_day a | mon_day b    goes on at one of these, and not at the same one twice running
//! ! flag met dom             does something, see `Do`
//! ```
//!
//! Texts may contain `{name}` (the badge), `{handle}`, `{they} {them} {their} {They} {Their}`.

use super::cam::Stand;
use super::data::Thing;
use super::flow::ORDER;
use super::foe::Body;
use super::hero::Act;
use super::voice::{sound_of, GO_ON};
use super::week::{Disc, Origin, Word, PROMISES, THREADS};
use super::{Day, Game, ARTS};
use crate::anim::{Move, MOVES};
use crate::cast::{Gear, Who, HELD};
use crate::doll::Mood;
use crate::gesture::{Gesture, Say};
use crate::math::*;
use crate::rig::bone;
use glam::{Vec3, Vec4};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug)]
pub enum Line {
    /// Who, with what face (if not the one the words suggest), and the words.
    Say(&'static str, Option<&'static str>, &'static str),
    Pick(&'static str, &'static str),
    Goto(&'static str),
    Any(Vec<&'static str>),
    Do(Do),
}

#[derive(Debug)]
pub struct Step {
    pub cond: Vec<&'static str>,
    pub line: Line,
}

/// What a script can make happen. The words are those behind the `!`.
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// `flag met dom`, `unflag met dom`
    Flag(&'static str),
    Unflag(&'static str),
    /// `perk steady 2`: brought along for tonight
    Perk(&'static str, u32),
    /// `pay 5`, `coin 20`
    Pay(u32),
    Coin(u32),
    /// `slot nell`: half an hour of one's day has gone to somebody
    Slot(&'static str),
    /// `cue anything at all`: for the stretch, which has it in `cue()`
    Cue(&'static str),
    /// `give draught 2`, `take key`
    Give(Thing, u32),
    Take(Thing),
    /// `show nell kitchen`, `hide nell`
    Show(Who, &'static str),
    Hide(Who),
    /// `send nell kitchen`, `seat nell desk nell`
    Send(Who, &'static str),
    Seat(Who, &'static str),
    /// `act tam wave`, `holds dom mug`, `holds dom nothing`
    Act(Who, Move),
    Holds(Who, Option<Gear>),
    /// `look calendar`, `look nothing`: what we look at
    Look(Option<&'static str>),
    /// `open desk mon`: a window, and a word for it. `read letter mon_day letter`, `phone chat tue_day tam`
    Open(&'static str, &'static str),
    Read(&'static str, &'static str),
    Phone(&'static str, &'static str),
    /// `turn`: this stretch is over
    Turn,
    /// `promise quince`, `keep quince`, `break quince`
    Promise(&'static str),
    Keep(&'static str),
    Break(&'static str),
    /// `offer refuse`: somebody offered money for what he said
    Refuse,
    /// `helped`: a stranger
    Helped,
    /// `thread notch`: Friday will come back to it
    Thread(&'static str),
    /// `name Joss Ferrow`: one of the forty-five
    Name(&'static str),
    /// `weapon 1`: the one from Joss, 2 the one of Wicksteel
    Weapon(usize),
    /// `skill wickfire`, `title Fine Print`
    Skill(&'static str),
    Title(&'static str),
    /// `wait 1.5`: nobody says anything for so long. `sound kettle`
    Wait(f32),
    Sound(&'static str),
}

impl Do {
    pub fn read(s: &'static str) -> Option<Do> {
        let (k, rest) = s.split_once(' ').unwrap_or((s, ""));
        let rest = rest.trim();
        let (a, b) = rest.split_once(' ').unwrap_or((rest, ""));
        let b = b.trim();
        let some = |s: &'static str| (!s.is_empty()).then_some(s);
        let count = |s: &'static str| if s.is_empty() { Some(1) } else { s.parse().ok() };
        let word = |s: &'static str| PROMISES.iter().find(|p| p.0 == s).map(|p| p.0);
        let who = || Who::from_key(a);
        Some(match k {
            "flag" => Do::Flag(some(rest)?),
            "unflag" => Do::Unflag(some(rest)?),
            "perk" => Do::Perk(some(a).filter(|a| super::windows::perk_known(a))?, count(b)?),
            "pay" => Do::Pay(rest.parse().ok()?),
            "coin" => Do::Coin(rest.parse().ok()?),
            "slot" => Do::Slot(some(rest)?),
            "cue" => Do::Cue(some(rest)?),
            "give" => Do::Give(Thing::from_key(a)?, count(b)?),
            "take" => Do::Take(Thing::from_key(a)?),
            "show" => Do::Show(who()?, some(b)?),
            "hide" => Do::Hide(who()?),
            "send" => Do::Send(who()?, some(b)?),
            "seat" => Do::Seat(who()?, some(b)?),
            "act" => Do::Act(who()?, MOVES.iter().find(|m| m.1 == b)?.0),
            "holds" => Do::Holds(who()?, if b == "nothing" { None } else { Some(HELD.iter().find(|h| h.1 == b)?.0) }),
            "look" => Do::Look(if rest == "nothing" { None } else { Some(some(rest)?) }),
            "open" => Do::Open(some(a)?, b),
            "read" => Do::Read(some(a)?, some(b)?),
            "phone" => Do::Phone(some(a)?, some(b)?),
            "turn" => Do::Turn,
            "promise" => Do::Promise(word(rest)?),
            "keep" => Do::Keep(word(rest)?),
            "break" => Do::Break(word(rest)?),
            "offer" if rest == "refuse" => Do::Refuse,
            "helped" => Do::Helped,
            "thread" => Do::Thread(THREADS.iter().find(|t| **t == rest)?),
            "name" => Do::Name(some(rest)?),
            "weapon" => Do::Weapon(rest.parse().ok().filter(|n| *n < 3)?),
            "skill" => Do::Skill(super::skills::entry(rest)?.key),
            "title" => Do::Title(some(rest)?),
            "wait" => Do::Wait(rest.parse().ok()?),
            "sound" => Do::Sound(some(rest)?),
            _ => return None,
        })
    }
}

pub struct Script {
    pub blocks: HashMap<&'static str, Vec<Step>>,
}

/// Letters per second while a line is being said.
const SPEED: f32 = 52.0;

fn parse(text: &'static str, blocks: &mut HashMap<&'static str, Vec<Step>>) -> Result<(), String> {
    let mut now = "";
    for (n, raw) in text.lines().enumerate() {
        let mut s = raw.trim();
        let bad = |why: &str| Err(format!("line {}: {why}: {raw}", n + 1));
        if s.is_empty() || s.starts_with('#') {
            continue;
        }
        if let Some(l) = s.strip_prefix("= ") {
            now = l.trim();
            if blocks.insert(now, vec![]).is_some() {
                return bad("label used twice");
            }
            continue;
        }
        let mut cond = vec![];
        if let Some(rest) = s.strip_prefix('[') {
            let Some((c, rest)) = rest.split_once(']') else { return bad("no closing bracket") };
            cond = c.split(',').map(|x| x.trim()).collect();
            s = rest.trim();
        }
        let line = if let Some(l) = s.strip_prefix("? ") {
            let Some((t, to)) = l.rsplit_once("->") else { return bad("an answer leads nowhere") };
            Line::Pick(t.trim(), to.trim())
        } else if let Some(l) = s.strip_prefix("-> ") {
            Line::Goto(l.trim())
        } else if let Some(l) = s.strip_prefix("~ ") {
            Line::Any(l.split('|').map(|x| x.trim()).collect())
        } else if let Some(l) = s.strip_prefix("! ") {
            let Some(d) = Do::read(l.trim()) else { return bad("nobody knows how to do that") };
            Line::Do(d)
        } else if let Some((w, t)) = s.split_once(": ") {
            let w = w.trim();
            let (who, face) = match w.split_once(" (") {
                Some((who, f)) => {
                    let f = f.trim_end_matches(')');
                    if Mood::named(f).is_none() {
                        return bad("no such face");
                    }
                    (who, Some(f))
                }
                None => (w, None),
            };
            Line::Say(who, face, t.trim())
        } else {
            return bad("what is this");
        };
        match blocks.get_mut(now) {
            Some(b) => b.push(Step { cond, line }),
            None => return bad("before the first label"),
        }
    }
    Ok(())
}

/// The scripts of all stretches.
pub fn script() -> &'static Script {
    static S: OnceLock<Script> = OnceLock::new();
    S.get_or_init(|| {
        let mut blocks = HashMap::new();
        for p in ORDER {
            parse(p.script, &mut blocks).unwrap_or_else(|e| panic!("{}.txt, {e}", p.key));
        }
        Script { blocks }
    })
}
/// What stands under a label. Nothing if there is no such label, which is a mistake.
pub fn block(label: &str) -> &'static [Step] {
    let b = script().blocks.get(label);
    debug_assert!(b.is_some(), "no label {label}");
    b.map_or(&[], |b| b)
}

/// Voices without a body.
pub const VOICES: [(&str, &str); 8] = [
    ("addie", "Addie"),
    ("tallowgate", "Tallowgate"),
    ("phone", "Phone"),
    ("terms", "Terms of Service"),
    ("memo", "Memo"),
    ("bartleby", "Bartleby"),
    ("boards", "The Boards"),
    ("toll", "The Toll Keeper"),
];
/// Everybody else: their name, what one calls them before one knows it, and the flag that says so.
const NAMES: [(Who, &str, &str, &str); 27] = [
    (Who::Nell, "Nell", "", ""),
    (Who::Dom, "Dom", "", ""),
    (Who::Tam, "Tam", "", ""),
    (Who::Halvard, "Halvard", "The caretaker", "knows halvard"),
    (Who::Gwen, "Gwen", "", ""),
    (Who::Osman, "Osman", "", ""),
    (Who::Bea, "Bea", "", ""),
    (Who::Sol, "Sol", "", ""),
    (Who::Quiet, "Big Quiet", "", ""),
    (Who::Regards, "Kind Regards", "A man in a grey coat", "knows regards"),
    (Who::Wick, "wickwatcher", "", ""),
    (Who::Vantage, "Vantage", "", ""),
    (Who::Passer0, "A newcomer", "", ""),
    (Who::Passer1, "A newcomer", "", ""),
    (Who::Passer2, "A newcomer", "", ""),
    (Who::Passer3, "A newcomer", "", ""),
    (Who::Passer4, "A stranger", "", ""),
    (Who::Passer5, "A newcomer", "", ""),
    (Who::Oona, "Oona", "", ""),
    (Who::Joss, "Joss Ferrow", "", ""),
    (Who::Quince, "Mother Quince", "", ""),
    (Who::Pym, "Corporal Pym", "", ""),
    (Who::Hal, "The Last Lamplighter", "", ""),
    (Who::Wickling, "Wickling", "", ""),
    (Who::Snuffer, "Snuffer", "", ""),
    (Who::Usher, "Usher", "", ""),
    (Who::HeadUsher, "Head Usher", "", ""),
];

/// How a line is filmed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    /// Both of them from the side: where we are and who is here.
    Two,
    /// Past our shoulder at whoever speaks.
    Over,
    /// Whoever speaks, down to the chest.
    Single,
    /// Nothing but the face, coming slowly closer.
    Close,
    /// Us: something has been asked.
    Hero,
    /// Us, with nobody opposite: a voice, a crane at the shoulder.
    Alone,
    /// The same from the other side and closer.
    Whisper,
    /// From below, for as long as it takes to be introduced.
    Intro,
}

pub struct Talk {
    pub block: &'static str,
    at: usize,
    pub who: &'static str,
    pub text: String,
    pub picks: Vec<(String, &'static str)>,
    /// Whom we face, as an index into `folk`; or one of the creatures, by its number.
    pub with: Option<usize>,
    foe: Option<u32>,
    /// Seconds into the present line.
    pub t: f32,
    /// Counts lines, so that the page notices a new one.
    pub n: u32,
    /// Something else happens before it goes on.
    pub wait: f32,
    /// Camera side: over the right (1) or left (-1) shoulder.
    side: f32,
    /// How the present line is said, and whether the script says so.
    pub mood: Mood,
    pub played: bool,
    pub shot: Shot,
    /// Seconds into it.
    since: f32,
    /// Counts them, so that the camera notices a new one.
    pub cuts: u32,
    /// The last one of whoever stands opposite.
    last: Shot,
    /// Our eyes and theirs, at rest: a camera does not nod along.
    eyes: [Vec3; 2],
    /// Where we step back to, and the time left for it.
    pub back: Option<(Vec3, f32)>,
    /// How big a face the other one has.
    big: f32,
}

/// Reads a face out of a line.
fn mood_of(text: &str) -> Mood {
    let t = text.to_lowercase();
    let any = |l: &[&str]| l.iter().any(|w| t.contains(w));
    let mut m = Mood::default();
    if any(&["sorry", "dead", "died", "lost", "gone", "afraid", "alone", "hurt", "scared", "worse", "worried", "late again"]) {
        m = m.plus(Mood::new(0.60, -0.45));
    } else if any(&["thank", "good", "welcome", "ha!", "glad", "well done", "friend", "lovely", "proud", "wonderful", "best", "luck"]) {
        m = m.plus(Mood { blush: 0.10, ..Mood::new(0.10, 0.45) });
    } else if any(&["damn", "don't you", "enough", "listen", "careful", "never"]) {
        m = m.plus(Mood::new(-0.45, -0.20));
    }
    if t.ends_with('?') {
        m = m.plus(Mood::new(0.30, 0.0));
    }
    m
}

impl Talk {
    /// How many letters have been said so far.
    pub fn shown(&self) -> usize {
        let n = self.text.chars().count();
        ((self.t * SPEED) as usize).min(n)
    }
    pub fn done(&self) -> bool {
        self.wait <= 0.0 && self.shown() >= self.text.chars().count()
    }
}

/// Is this something a script may ask for? For the test of all scripts: whether it holds is
/// [`Game::is_so`]'s business.
pub fn condition(c: &str, part: &super::flow::Part) -> Result<(), String> {
    let c = c.trim_start_matches('!');
    if let Some((k, v)) = c.split_once(':') {
        let ok = match k {
            "step" | "before" | "after" => part.steps.contains(&v),
            "day" => Day::from_key(v).is_some(),
            "slot" | "friend" => Who::from_key(v).is_some(),
            "perk" => super::windows::perk_known(v),
            "disc" => Disc::from_key(v).is_some(),
            "origin" => Origin::from_key(v).is_some(),
            "word" | "kept" | "broken" => PROMISES.iter().any(|p| p.0 == v),
            "thing" => Thing::from_key(v).is_some(),
            _ => false,
        };
        return if ok { Ok(()) } else { Err(format!("no such condition: {c}")) };
    }
    if let Some((k, v)) = c.split_once(">=") {
        return if matches!(k, "pay" | "coin" | "lastout" | "helped") && v.parse::<u32>().is_ok() { Ok(()) } else { Err(format!("no such condition: {c}")) };
    }
    if c.is_empty() { Err("an empty condition".into()) } else { Ok(()) }
}

impl Game {
    /// Does a condition from a script hold? Besides those with a colon every word is a flag.
    pub fn is_so(&self, c: &str) -> bool {
        if let Some(c) = c.strip_prefix('!') {
            return !self.is_so(c);
        }
        if let Some((k, v)) = c.split_once(':') {
            let steps = self.part().steps;
            let at = |k: &str| steps.iter().position(|s| *s == k);
            let now = self.step_key();
            return match k {
                "step" => now == v,
                "before" => at(&now) < at(v),
                "after" => at(&now) > at(v),
                "day" => self.week.day.key() == v,
                "slot" => self.week.friend(v) > 0,
                "friend" => self.week.friend(v) > 1,
                "perk" => self.week.perk(v) > 0,
                "disc" => self.week.disc.trade().key == v,
                "origin" => self.week.origin.trade().key == v,
                "word" => self.week.word(v).is_some(),
                "kept" => self.week.word(v) == Some(Word::Kept),
                "broken" => self.week.word(v) == Some(Word::Broken),
                "thing" => Thing::from_key(v).is_some_and(|t| self.sheet.has(t) > 0),
                _ => false,
            };
        }
        if let Some((k, v)) = c.split_once(">=") {
            let n = v.parse().unwrap_or(u32::MAX);
            return match k {
                "pay" => self.week.pay >= n,
                "coin" => self.sheet.coin >= n,
                "lastout" => self.week.lastout >= n,
                "helped" => self.week.helped >= n,
                _ => false,
            };
        }
        match c {
            "dark" => self.night() > 0.4,
            _ => self.week.flag(c),
        }
    }

    /// Fills in names and pronouns.
    pub fn fill(&self, text: &str) -> String {
        if !text.contains('{') {
            return text.to_string();
        }
        let [they, them, their, big, whose] = self.week.they.forms();
        [("{name}", self.week.badge.as_str()), ("{handle}", &self.week.over_head()), ("{they}", they), ("{them}", them), ("{their}", their), ("{They}", big), ("{Their}", whose)].iter().fold(text.to_string(), |t, (k, v)| t.replace(k, v))
    }
    /// What one may call a speaker at this moment.
    pub fn name_of(&self, who: &str) -> String {
        if who == "you" {
            return if self.calm() { self.week.badge.clone() } else { self.week.over_head() };
        }
        if let Some(v) = VOICES.iter().find(|v| v.0 == who) {
            return v.1.into();
        }
        let Some(n) = Who::from_key(who).and_then(|w| NAMES.iter().find(|n| n.0 == w)) else { return String::new() };
        if n.3.is_empty() || self.week.flag(n.3) { n.1.into() } else { n.2.into() }
    }
    pub fn name_here(&self, i: usize) -> String {
        self.name_of(self.folk[i].key())
    }

    // ------------------------------------------------------------ Beginning and going on

    /// What somebody has to say if one walks up to them, if anything.
    pub fn label_for(&self, who: &str) -> Option<&'static str> {
        let (part, step) = (self.part().key, self.step_key());
        let has = |l: String| script().blocks.get_key_value(l.as_str()).map(|b| *b.0);
        has(format!("{part} {who} {step}")).or_else(|| has(format!("{part} {who}")))
    }
    /// A conversation from the script, with whoever has the first line in it and is here.
    pub fn chat(&mut self, label: &str) {
        let first = block(label).iter().find_map(|s| match &s.line {
            Line::Say(w, ..) if *w != "you" => self.folk.iter().position(|f| f.key() == *w && !f.hidden),
            _ => None,
        });
        self.begin_talk(label, first);
    }
    pub fn begin_talk(&mut self, label: &str, with: Option<usize>) {
        let Some((label, _)) = script().blocks.get_key_value(label) else {
            debug_assert!(false, "no label {label}");
            return;
        };
        self.hold_still();
        self.hero.armed = 0.0;
        if let Some(i) = with {
            let f = &mut self.folk[i];
            f.turn_to = Some(self.hero.pos);
            if f.play.take().is_some() {
                f.body.cross(0.35);
            }
            if self.hero.act == Act::Free {
                self.hero.yaw = dir_yaw(flat(f.pos - self.hero.pos));
            }
        }
        let back = with.and_then(|i| self.give_room(i));
        let (n, cuts) = self.talk.as_ref().map_or((0, 0), |t| (t.n, t.cuts));
        self.talk = Some(Talk {
            block: label,
            at: 0,
            who: "",
            text: String::new(),
            picks: vec![],
            with,
            foe: None,
            t: 0.0,
            n,
            wait: 0.0,
            side: 1.0,
            mood: Mood::default(),
            played: false,
            shot: Shot::Two,
            since: 0.0,
            cuts,
            last: Shot::Two,
            eyes: [self.hero.pos + Vec3::Y * 1.62; 2],
            back,
            big: 1.0,
        });
        self.meet_eyes(1.0);
        self.take_side();
        self.talk_on();
    }

    /// Nobody talks nose to nose, and a lens behind us would see nothing but our back.
    fn give_room(&self, i: usize) -> Option<(Vec3, f32)> {
        let (p, q) = (self.hero.pos, self.folk[i].pos);
        let d = flat(p - q);
        if d.length() > 1.25 || self.hero.act != Act::Free {
            return None;
        }
        let to = p + d.normalize_or(-yaw_dir(self.hero.yaw)) * (1.40 - d.length());
        let to = p.lerp(to, self.world.arm(p + Vec3::Y, to + Vec3::Y, 0.34));
        let to = to.with_y(self.world.floor(to + Vec3::Y * 0.6));
        ((to.y - p.y).abs() < 0.4 && to.distance(p) > 0.08).then_some((to, 1.2))
    }

    /// On to the next thing someone says; effects happen on the way.
    fn talk_on(&mut self) {
        for _ in 0..64 {
            let Some(t) = &mut self.talk else { return };
            let label = t.block;
            let Some(step) = block(label).get(t.at) else {
                return self.end_talk();
            };
            t.at += 1;
            if !step.cond.iter().all(|c| self.is_so(c)) {
                continue;
            }
            match &step.line {
                Line::Say(who, face, text) => {
                    let text = self.fill(text);
                    let picks = self.picks_here();
                    let Some(t) = self.talk.as_mut() else { return };
                    t.who = who;
                    t.mood = face.and_then(Mood::named).unwrap_or_else(|| mood_of(&text));
                    t.played = face.is_some();
                    t.text = text;
                    t.picks = picks;
                    t.t = 0.0;
                    t.n += 1;
                    if *who == "addie" {
                        self.addie.glow = 1.0;
                    }
                    self.turn_to_speaker();
                    self.film_line();
                    self.act_line(*face);
                    self.fx.ui(sound_of(who));
                    return;
                }
                // Reached without a line before it: nothing to choose from.
                Line::Pick(..) => {}
                Line::Goto(to) => self.talk_to(to),
                Line::Any(list) => {
                    // Not the same one twice running.
                    let last = self.said.get(label).map_or(usize::MAX, |k| *k as usize);
                    let mut k = self.rng.below(list.len());
                    if k == last {
                        k = (k + 1) % list.len();
                    }
                    self.said.insert(label.to_string(), k as f32);
                    self.talk_to(list[k]);
                }
                Line::Do(what) => {
                    self.does(what);
                    if self.up.is_some() || self.talk.as_ref().is_some_and(|t| t.wait > 0.0) {
                        return;
                    }
                }
            }
        }
    }

    /// Something a script asks for.
    pub fn does(&mut self, what: &Do) {
        let wait = |g: &mut Game, secs: f32| {
            if let Some(t) = &mut g.talk {
                t.wait = t.wait.max(secs);
            }
        };
        match *what {
            Do::Flag(f) => self.week.set(f),
            Do::Unflag(f) => self.week.unset(f),
            Do::Perk(k, n) => self.perk(k, n),
            Do::Pay(n) => self.gain_pay(n),
            Do::Coin(n) => self.gain_coin(n),
            Do::Slot(k) => self.week.spend(k),
            Do::Cue(c) => {
                self.cues.push(c.to_string());
                // The stretch hears of it before anybody says another word.
                wait(self, 0.02);
            }
            Do::Give(t, n) => self.gain(t, n),
            Do::Take(t) => self.sheet.things[t as usize] = self.sheet.has(t).saturating_sub(1),
            Do::Show(w, spot) => {
                self.stand(w, spot, super::folk::IDLE);
            }
            Do::Hide(w) => self.leave(w),
            Do::Send(w, spot) => self.send(w, spot, 1.4),
            Do::Seat(w, spot) => {
                self.seat(w, spot);
            }
            Do::Act(w, m) => self.act(w, m),
            Do::Holds(w, g) => self.holds(w, g),
            Do::Look(at) => self.gaze = at.map(|s| self.spot(s) + Vec3::Y * 1.3),
            Do::Open(w, arg) => self.open(w, arg),
            Do::Read(skin, label) => self.read_label(skin, label),
            Do::Phone(app, label) => self.phone_label(app, label),
            Do::Turn => self.turn_page(),
            Do::Promise(k) => self.promise(k),
            Do::Keep(k) => self.keep_word(k),
            Do::Break(k) => self.break_word(k),
            Do::Refuse => self.week.refused += 1,
            Do::Helped => self.week.helped += 1,
            Do::Thread(k) => self.week.thread(k),
            Do::Name(n) => {
                self.week.name(n);
            }
            Do::Weapon(n) => self.sheet.tier = n,
            Do::Skill(k) => {
                self.gain_skill(k);
            }
            Do::Title(t) => self.title(t),
            Do::Wait(secs) => wait(self, secs),
            Do::Sound(n) => self.fx.ui(n),
        }
    }

    fn talk_to(&mut self, label: &'static str) {
        if let Some(t) = &mut self.talk {
            (t.block, t.at) = (label, 0);
        }
    }

    /// The answers that directly follow the present line.
    fn picks_here(&mut self) -> Vec<(String, &'static str)> {
        let Some(t) = &self.talk else { return vec![] };
        let block = block(t.block);
        let mut out = vec![];
        let mut at = t.at;
        while let Some(Step { cond, line: Line::Pick(text, to) }) = block.get(at) {
            if cond.iter().all(|c| self.is_so(c)) {
                out.push((self.fill(text), *to));
            }
            at += 1;
        }
        if let Some(t) = &mut self.talk {
            t.at = at;
        }
        out
    }

    pub fn talk_pick(&mut self, i: usize) -> bool {
        let Some(t) = self.talk.as_ref().filter(|t| t.wait <= 0.0) else { return false };
        let Some((text, to)) = t.picks.get(i).cloned() else { return false };
        self.fx.ui("pick");
        self.talk_to(to);
        // It is said, and goes on by itself.
        let cut = self.opposite().is_some() && self.talk.as_ref().is_some_and(|t| t.shot != Shot::Hero);
        if let Some(t) = &mut self.talk {
            t.who = "you";
            t.mood = mood_of(&text);
            t.played = false;
            t.text = text;
            t.picks = vec![];
            t.t = 0.0;
            t.n += 1;
        }
        if cut {
            self.cut_to(Shot::Hero);
        }
        self.act_line(None);
        true
    }

    /// Whoever plays presses on.
    pub fn talk_next(&mut self) -> bool {
        let Some(t) = &mut self.talk else { return false };
        if t.wait > 0.0 || self.up.is_some() {
            return false;
        }
        if !t.done() {
            t.t = 99.0;
        } else if t.picks.len() == 1 {
            self.talk_pick(0);
        } else if t.picks.is_empty() {
            self.fx.ui("next");
            self.talk_on();
        }
        true
    }

    pub fn end_talk(&mut self) {
        if self.talk.take().is_some() {
            for f in &mut self.folk {
                (f.turn_to, f.say, f.body.speak) = (None, None, 0.0);
            }
            for f in &mut self.foes {
                f.face = None;
                if let Body::Man(h) = &mut f.body {
                    h.speak = 0.0;
                }
            }
            self.hero.body.speak = 0.0;
            self.hero.alone = self.hero.alone.max(5.0);
        }
    }

    pub(super) fn step_talk(&mut self, real: f32) {
        // Something lies on the table: nobody says anything until it is put away.
        if self.up.is_some() || self.turn.is_some() {
            return;
        }
        self.meet_eyes(1.0 - (-2.2 * real).exp());
        self.film(real);
        let Some(t) = &mut self.talk else { return };
        t.t += real;
        if let Some((to, left)) = &mut t.back {
            *left -= real;
            if *left <= 0.0 || flat(*to - self.hero.pos).length() < 0.07 {
                t.back = None;
            }
        }
        if t.wait > 0.0 {
            t.wait -= real;
            if t.wait <= 0.0 {
                self.talk_on();
            }
            return;
        }
        // A window was on top of it.
        if t.text.is_empty() {
            return self.talk_on();
        }
        let speaking = !t.done();
        let (who, foe) = (t.who, t.foe);
        self.hero.body.speak = damp(self.hero.body.speak, (speaking && who == "you") as u8 as f32, 14.0, real);
        if who == "you" && t.picks.is_empty() && t.t > t.text.chars().count() as f32 / SPEED + 0.60 {
            return self.talk_on();
        }
        if speaking && who == "addie" {
            self.addie.glow = 1.0;
        }
        for f in self.folk.iter_mut().filter(|f| f.turn_to.is_some() || f.body.speak > 0.0) {
            let mine = speaking && who == f.key();
            f.body.speak = damp(f.body.speak, mine as u8 as f32, 12.0, real);
        }
        let mood = t.mood;
        for f in self.foes.iter_mut().filter(|f| Some(f.id) == foe) {
            let mine = speaking && who == f.breed.key();
            f.face = Some(mood);
            if let Body::Man(h) = &mut f.body {
                h.speak = damp(h.speak, mine as u8 as f32, 12.0, real);
            }
        }
        for (i, b) in ARTS.into_iter().enumerate() {
            if self.input.take(b) {
                self.talk_pick(i);
                return;
            }
        }
        if GO_ON.into_iter().any(|b| self.input.take(b)) {
            self.talk_next();
        }
    }
}

// ---------------------------------------------------------------- Pressing E

/// What E would do right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    Talk(usize),
    Offer(&'static str),
}

impl Game {
    /// The best thing within reach: what it is, where, the verb and the name.
    pub fn reach(&self) -> Option<(Target, Vec3, &'static str, String)> {
        if self.quiet() || self.dead.is_some() || self.danger() || matches!(self.hero.act, Act::Led | Act::Lie | Act::Dead) {
            return None;
        }
        let (me, front) = (self.hero.pos, yaw_dir(self.cam.yaw));
        // Nearer is better, and so is what one looks at.
        let score = |p: Vec3, r: f32| {
            let d = flat(p - me);
            let l = d.length();
            (l < r && (p.y - me.y).abs() < 2.6).then(|| l + 0.7 * (1.0 - d.normalize_or(front).dot(front)))
        };
        let mut best: Option<(f32, (Target, Vec3, &'static str, String))> = None;
        let mut take = |s: Option<f32>, t: (Target, Vec3, &'static str, String)| {
            if let Some(s) = s.filter(|s| best.as_ref().is_none_or(|b| *s < b.0)) {
                best = Some((s, t));
            }
        };
        for o in &self.offers {
            take(score(o.at, o.reach), (Target::Offer(o.what), o.at, o.verb, o.name.clone()));
        }
        for (i, f) in self.folk.iter().enumerate() {
            if !f.hidden && !f.aloof && self.label_for(f.key()).is_some() {
                // Somebody across a desk is near enough.
                take(score(f.pos, 2.3), (Target::Talk(i), self.folk_head(i) - Vec3::Y * 0.5, "Talk to", self.name_here(i)));
            }
        }
        best.map(|b| b.1)
    }
    /// E.
    pub(super) fn use_it(&mut self) {
        match self.reach().map(|r| r.0) {
            Some(Target::Talk(i)) => {
                if let Some(l) = self.label_for(self.folk[i].key()) {
                    self.begin_talk(l, Some(i));
                }
            }
            Some(Target::Offer(what)) => {
                self.with_stretch(|s, g| s.used(g, what));
            }
            None => {}
        }
    }
}

// ---------------------------------------------------------------- Camera and gestures

impl Game {
    /// Whoever stands opposite: feet, eyes, and how big a face.
    fn opposite(&self) -> Option<(Vec3, Vec3, f32)> {
        let t = self.talk.as_ref()?;
        let of = |pos: Vec3, h: &crate::doll::Human| {
            let k = h.scale(&self.stage) * self.stage.rig(h.kind).head;
            (pos, h.joint(bone::HEAD) + Vec3::Y * 0.125 * k, k)
        };
        if let Some(f) = t.with.and_then(|i| self.folk.get(i)) {
            return Some(of(f.pos, &f.body));
        }
        let f = self.foes.iter().find(|f| Some(f.id) == t.foe)?;
        match &f.body {
            Body::Man(h) => Some(of(f.pos, h)),
            _ => Some((f.pos, f.head(), 1.0)),
        }
    }

    /// Whom we look at while we listen: Addie for a moment, else whoever is there.
    pub fn partner(&self) -> Option<Vec3> {
        let t = self.talk.as_ref()?;
        let other = self.opposite().map(|o| o.1);
        if t.who == "addie" && !self.addie.gone && (t.t < 1.4 || other.is_none()) {
            return Some(self.addie.pos);
        }
        other
    }

    /// Follows the eyes of both, `k` of the way there.
    fn meet_eyes(&mut self, k: f32) {
        let Some(t) = &self.talk else { return };
        let at = t.back.map_or(self.hero.pos, |b| b.0);
        let hero = at.with_y(self.hero.body.joint(bone::HEAD).y + 0.125);
        let other = self.opposite();
        let Some(t) = &mut self.talk else { return };
        t.eyes[0] = t.eyes[0].lerp(hero, k);
        if let Some((pos, eyes, big)) = other {
            t.eyes[1] = t.eyes[1].lerp(pos.with_y(eyes.y), k);
            t.big = big;
        }
    }

    /// Whichever side has more room for a camera.
    fn take_side(&mut self) {
        let Some(t) = &self.talk else { return };
        if self.opposite().is_none() {
            return;
        }
        let room = |side: f32| [(Shot::Two, 1.0), (Shot::Over, 1.5), (Shot::Single, 1.5), (Shot::Hero, 1.0)].iter().map(|(s, w)| self.room(t, *s, side) * w).sum::<f32>();
        let side = if room(-1.0) > room(1.0) + 0.05 { -1.0 } else { 1.0 };
        if let Some(t) = &mut self.talk {
            t.side = side;
        }
    }

    /// Whoever speaks next is the one we look at, if there are more than two of us.
    fn turn_to_speaker(&mut self) {
        let Some(t) = &self.talk else { return };
        let who = t.who;
        if who == "you" || t.with.is_some_and(|i| self.folk[i].key() == who) {
            return;
        }
        let hero = self.hero.pos;
        let near = |p: Vec3| p.distance(hero) < 24.0;
        if let Some(i) = self.folk.iter().position(|f| f.key() == who && !f.hidden && near(f.pos)) {
            self.folk[i].turn_to = Some(hero);
            let to = self.folk[i].pos;
            if let Some(t) = &mut self.talk {
                (t.with, t.foe, t.last) = (Some(i), None, Shot::Two);
            }
            self.faces(to);
        } else if let Some((id, to)) = self.foes.iter().find(|f| f.breed.key() == who && near(f.pos)).map(|f| (f.id, f.pos)) {
            if let Some(t) = &mut self.talk {
                if t.foe == Some(id) {
                    return;
                }
                (t.with, t.foe, t.last) = (None, Some(id), Shot::Two);
            }
            self.faces(to);
        }
    }
    fn faces(&mut self, to: Vec3) {
        if self.hero.act == Act::Free {
            self.hero.yaw = dir_yaw(flat(to - self.hero.pos));
        }
        self.meet_eyes(1.0);
        self.take_side();
    }

    /// Somebody is introduced: the next few seconds belong to them.
    pub fn introduce(&mut self, secs: f32) {
        if let Some(t) = &mut self.talk {
            t.wait = secs;
        }
        self.cut_to(Shot::Intro);
    }

    /// How much of a shot's way from the face to the lens is free.
    fn room(&self, t: &Talk, shot: Shot, side: f32) -> f32 {
        let (face, s) = self.set_up(t, shot, side);
        let free = self.world.clear(face, s.eye, 0.16);
        // A pole before a face is as bad as a wall.
        let seen = match shot {
            Shot::Two => t.eyes.iter().all(|e| self.world.sees(*e, s.eye) && self.world.sees(*e - Vec3::Y * 0.5, s.eye)),
            Shot::Over => self.world.sees(t.eyes[1], s.eye),
            _ => self.world.sees(face, s.eye),
        };
        if seen { free } else { free * 0.5 }
    }

    /// A new line: from where do we watch it?
    fn film_line(&mut self) {
        let alone = self.opposite().is_none();
        let Some(t) = &self.talk else { return };
        let m = &t.mood;
        let strong = t.played && (m.brow.abs() > 0.78 || m.gloom > 0.6 || m.shrink > 0.3 || m.gape > 0.4);
        let shot = if alone {
            if t.shot == Shot::Alone { Shot::Whisper } else { Shot::Alone }
        } else if t.cuts == 0 && t.with.is_some_and(|i| self.folk[i].habit == super::folk::Habit::Kneel) {
            // Whoever is on the ground is what everybody is looking at.
            Shot::Intro
        } else if t.who == "you" || t.who == "addie" {
            Shot::Hero
        } else if t.cuts == 0 {
            Shot::Two
        } else if strong && t.last != Shot::Close {
            Shot::Close
        } else if t.last == Shot::Over {
            Shot::Single
        } else {
            Shot::Over
        };
        self.cut_to(shot);
    }

    fn cut_to(&mut self, shot: Shot) {
        let Some(t) = &self.talk else { return };
        // Without room for a wide one, a close one.
        let shot = match shot {
            Shot::Two if flat(t.eyes[1] - t.eyes[0]).length() > 4.6 || self.room(t, shot, t.side) < 0.80 => Shot::Over,
            Shot::Over if self.room(t, shot, t.side) < 0.60 => Shot::Single,
            s => s,
        };
        if let Some(t) = &mut self.talk {
            (t.shot, t.since) = (shot, 0.0);
            t.cuts += 1;
            if !matches!(shot, Shot::Hero | Shot::Alone | Shot::Whisper) {
                t.last = shot;
            }
        }
        self.meet_eyes(1.0);
    }

    /// Cuts within a line.
    fn film(&mut self, real: f32) {
        let Some(t) = &mut self.talk else { return };
        t.since += real;
        let opposite = !matches!(t.who, "addie" | "you" | "") && (t.with.is_some() || t.foe.is_some());
        if t.wait > 0.3 {
            // Something is being done: from further away.
            if !matches!(t.shot, Shot::Two | Shot::Intro) && t.with.is_some() {
                self.cut_to(Shot::Two);
            }
        } else if t.shot == Shot::Two && opposite && t.since > 1.5 {
            self.cut_to(Shot::Over);
        } else if opposite && !t.picks.is_empty() && t.done() && t.shot != Shot::Hero && t.since > 0.9 && t.t > t.text.chars().count() as f32 / SPEED + 0.7 {
            // A question has been put. What do we say?
            let n = t.n as usize;
            self.cut_to(Shot::Hero);
            if self.hero.act == Act::Free {
                self.hero.body.cross(0.3);
                self.hero.say = Some(Say::new([Gesture::Chin, Gesture::Tilt, Gesture::Neck][n % 3], 3.2));
            }
        }
    }

    /// Whose face a shot is about, and where the camera stands for it.
    fn set_up(&self, t: &Talk, shot: Shot, side: f32) -> (Vec3, Stand) {
        let [h, o] = t.eyes;
        let up = Vec3::Y;
        let stand = |eye: Vec3, look: Vec3, fov: f32| Stand { eye, look, fov, ease: if t.cuts <= 1 { 0.6 } else { 0.0 } };
        let k = t.big;
        let slow = smoothstep(0.0, 6.0, t.since);
        let gap = flat(o - h);
        if self.opposite().is_none() {
            // Nobody but us.
            let (f, r) = (yaw_dir(self.hero.yaw), yaw_dir(self.hero.yaw - PI * 0.5));
            return (h, match shot {
                Shot::Whisper => stand(h + f * 1.15 - r * (1.05 - 0.10 * slow) + up * 0.06, h - up * 0.03 - r * 0.16, 0.50),
                _ => stand(h + f * 1.75 + r * (0.80 - 0.25 * slow) - up * 0.08, h - up * 0.07 - r * 0.10, 0.60),
            });
        }
        let d = gap.normalize_or(Vec3::NEG_Z);
        let r = Vec3::new(-d.z, 0.0, d.x) * side;
        match shot {
            Shot::Two => {
                let mid = (h + o) * 0.5;
                let back = 2.45 + 0.30 * gap.length() - 0.16 * slow;
                (mid, stand(mid + r * back - d * 0.95 + up * 0.04, mid - up * 0.20, 0.52))
            }
            Shot::Over => {
                let short = (h.y - o.y).clamp(0.0, 0.6);
                let mut eye = h - d * 0.62 + r * (0.56 + 0.20 * short + 0.04 * slow) + up * 0.02;
                eye.y = eye.y.min(o.y + 0.52);
                let far = eye.distance(o);
                (h, stand(eye, o - r * 0.22 * k - up * 0.16 * k, (2.0 * (0.50 * k / far).atan()).clamp(0.30, 0.66)))
            }
            Shot::Close => (o, stand(o - d * 1.42 * k + r * 0.58 * k - up * 0.02, o - up * 0.055 * k + r * 0.02, 0.43 * (1.0 - 0.08 * smoothstep(0.0, 2.8, t.since)))),
            Shot::Hero | Shot::Alone => (h, stand(h + d * 1.36 + r * 0.66 - up * 0.02, h - up * 0.13, 0.58 - 0.02 * slow)),
            Shot::Whisper => (h, stand(h + d * 1.15 - r * 0.42 + up * 0.03, h - up * 0.08, 0.56 - 0.02 * slow)),
            Shot::Intro => (o, stand(o - d * (2.15 - 0.10 * slow) * k + r * 0.62 * k - up * 0.66 * k, o - up * 0.27 * k + r * 0.05, 0.62)),
            Shot::Single => {
                // Whoever has much to say is worth a long look.
                let long = smoothstep(90.0, 150.0, t.text.len() as f32) * smoothstep(0.0, 7.5, t.since);
                (o, stand(o - d * 1.32 * k + r * (0.70 - 0.05 * slow) * k - up * 0.02, o - up * lerp(0.135, 0.07, long) * k, 0.60 * (1.0 - 0.27 * long)))
            }
        }
    }

    pub(super) fn talk_stand(&self, t: &Talk) -> Stand {
        let (face, mut s) = self.set_up(t, t.shot, t.side);
        // Something in the way: closer, with a wider lens, so that the face stays as big as it was.
        let free = self.world.clear(face, s.eye, 0.16);
        if free < 1.0 {
            let k = (free - 0.04).max(0.30);
            s.eye = face.lerp(s.eye, k);
            s.fov = (2.0 * ((s.fov * 0.5).tan() / k).atan()).min(1.0);
        }
        s
    }

    /// Where the lens is sharp. See [`crate::scene::Env::lens`].
    pub(super) fn lens(&self, s: Option<&Stand>) -> Vec4 {
        if let (Some(c), Some(s)) = (&self.cine, s) {
            return self.eyes(c.on()).map_or(Vec4::ZERO, |e| Vec4::new(s.eye.distance(e), 0.0085, 0.30, 1.0));
        }
        let (Some(t), Some(s)) = (&self.talk, s) else { return Vec4::ZERO };
        if self.title_on {
            return Vec4::ZERO;
        }
        let (at, k) = match t.shot {
            Shot::Two => ((t.eyes[0] + t.eyes[1]) * 0.5, 0.0030),
            Shot::Over => (t.eyes[1], 0.0070),
            Shot::Single => (t.eyes[1], 0.0060),
            Shot::Close => (t.eyes[1], 0.0085),
            Shot::Hero => (t.eyes[0], 0.0060),
            Shot::Alone => (t.eyes[0], 0.0050),
            Shot::Whisper => (t.eyes[0], 0.0070),
            Shot::Intro => (t.eyes[1], 0.0045),
        };
        Vec4::new(s.eye.distance(at), k, 0.32, 1.0)
    }

    /// Hands for the words, and something for those who listen.
    fn act_line(&mut self, face: Option<&'static str>) {
        let Some(t) = &self.talk else { return };
        let (who, n, with) = (t.who, t.n, t.with);
        let letters = t.text.chars().count();
        let secs = letters as f32 / SPEED;
        let asks = t.text.ends_with('?');
        let over = t.shot == Shot::Over;
        let mut what = match face {
            Some(f) => Gesture::with(f, n),
            None if asks => [Gesture::Tilt, Gesture::Open][n as usize % 2],
            None => [Gesture::Open, Gesture::Nod, Gesture::Both][n as usize % 3],
        };
        if letters < 34 {
            what = what.brief();
        }
        if let Some(f) = with.map(|i| &mut self.folk[i]) {
            if who == f.key() {
                f.gesture(Say::new(what, secs + 0.9));
            } else if n.is_multiple_of(2) {
                f.gesture(Say::new(if asks { Gesture::Tilt } else { Gesture::Nod }, 1.2));
            }
        }
        // We listen with our whole face.
        if self.hero.act != Act::Free {
            return;
        }
        let mut own = if who == "you" {
            if asks { Gesture::Open } else { what }
        } else {
            match face {
                Some("shock" | "scared" | "angry") => Gesture::Recoil,
                Some("sad" | "gloom" | "touched") => Gesture::Droop,
                Some("puzzled" | "wary" | "flat") => Gesture::Neck,
                _ if asks => Gesture::Tilt,
                _ => Gesture::Nod,
            }
        };
        if over {
            // No hands before the lens.
            own = own.brief();
        }
        if n > 1 {
            self.hero.body.cross(0.25);
            self.hero.say = Some(Say::new(own, 1.6));
        }
    }
}

/// Everything a script may refer to exists: people, faces, spots, labels, things to do.
#[cfg(test)]
mod tests {
    use super::super::data::THINGS;
    use super::*;
    use crate::sets::spots;
    use std::collections::HashSet;

    fn speaks(who: &str) -> bool {
        who == "you" || VOICES.iter().any(|v| v.0 == who) || Who::from_key(who).is_some_and(|w| NAMES.iter().any(|n| n.0 == w))
    }
    fn spot(name: &str) -> bool {
        spots::promised().any(|s| s.1 == name)
    }

    #[test]
    fn every_road_leads_somewhere() {
        let s = script();
        let mut used: HashSet<&str> = HashSet::new();
        for (label, block) in &s.blocks {
            let part = ORDER.iter().find(|p| label.split(' ').next() == Some(p.key));
            let Some(part) = part else { panic!("{label} belongs to no stretch") };
            assert!(!block.is_empty(), "{label} is empty");
            let mut row = 0;
            for (i, step) in block.iter().enumerate() {
                for c in &step.cond {
                    if let Err(e) = condition(c, part) {
                        panic!("{label}: {e}");
                    }
                }
                match &step.line {
                    Line::Say(w, _, t) => {
                        assert!(speaks(w), "{label}: who is {w}?");
                        // The terms of service may go on for as long as they like.
                        assert!(*w == "terms" || t.split_whitespace().count() <= 20, "{label}: too long to be said: {t}");
                        assert!(!t.contains('\u{2014}'), "{label}: a dash too long: {t}");
                        for (i, _) in t.match_indices('{') {
                            let k = t[i..].split_inclusive('}').next().unwrap_or("");
                            assert!(["{name}", "{handle}", "{they}", "{them}", "{their}", "{They}", "{Their}"].contains(&k), "{label}: what is {k}?");
                        }
                        row = if matches!(*w, "you" | "terms" | "boards" | "phone") || !step.cond.is_empty() { 0 } else { row + 1 };
                        // What lies on a table is read, not listened to.
                        let read = ["letter", "paper", "phone", "boards", "board", "news", "post", "oath", "register"].iter().any(|k| label.contains(k));
                        assert!(row <= 4 || read, "{label}: nobody listens for that long");
                    }
                    Line::Pick(t, to) => {
                        row = 0;
                        let before = i.checked_sub(1).map(|k| &block[k].line);
                        assert!(matches!(before, Some(Line::Say(..) | Line::Pick(..))), "{label}: an answer has to come right after what it answers: {t}");
                        assert!(t.split_whitespace().count() <= 9, "{label}: too long an answer: {t}");
                        assert!(s.blocks.contains_key(to), "{label} leads to {to}");
                        used.insert(to);
                    }
                    Line::Goto(to) => {
                        assert!(s.blocks.contains_key(to), "{label} leads to {to}");
                        used.insert(to);
                    }
                    Line::Any(list) => {
                        assert!(list.len() > 1, "{label}: one of one");
                        for to in list {
                            assert!(s.blocks.contains_key(to), "{label} leads to {to}");
                            used.insert(to);
                        }
                    }
                    Line::Do(d) => match d {
                        Do::Show(_, s) | Do::Send(_, s) | Do::Seat(_, s) | Do::Look(Some(s)) => assert!(spot(s), "{label}: no spot called {s}"),
                        Do::Read(_, l) | Do::Phone(_, l) => {
                            assert!(s.blocks.contains_key(l), "{label} leads to {l}");
                            used.insert(l);
                        }
                        _ => {}
                    },
                }
            }
        }
        for t in THINGS {
            assert!(!t.name().is_empty());
        }
    }
}
