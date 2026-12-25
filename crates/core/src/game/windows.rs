//! Windows the game wants open: a letter, a phone, three offers for lunch, and everything bigger that
//! has a file of its own. While one is up nobody walks and nobody fights.
//!
//! A stretch opens one with [`Game::open`] (or [`Game::read_label`], [`Game::phone_label`],
//! [`Game::offer`]) and hears of its end in `cue()`: `done read`, `done phone`, `slots nell`.
//! The page asks for the data with the name of the window and acts with the same word first; see
//! `docs/PROTOCOL.md`.

use super::data::STATS;
use super::json::{object, quote};
use super::talk::{self, Line};
use super::Game;

/// The window on top, and a word it may need to know what it is about.
pub struct Up {
    pub name: &'static str,
    pub arg: String,
}

/// What is in the windows that have no file of their own.
#[derive(Default)]
pub struct Windows {
    pub paper: Option<Paper>,
    pub phone: Option<Phone>,
    pub lunch: Option<Lunch>,
    /// Points spent since the book was opened. They can be taken back.
    pub fresh: [u32; STATS.len()],
}

/// Something to read.
pub struct Paper {
    pub skin: &'static str,
    pub title: String,
    pub body: Vec<String>,
    pub sign: String,
    /// A box to tick, and whether it is.
    pub tick: Option<(String, bool)>,
}

/// A phone, or what somebody else holds up.
pub struct Phone {
    pub app: &'static str,
    pub title: String,
    pub at: String,
    pub rows: Vec<Row>,
    /// How many of them have arrived.
    pub shown: usize,
    /// What one may answer once all have.
    pub answers: Vec<(String, &'static str)>,
}
/// One message, or one post.
pub struct Row {
    pub who: String,
    pub name: String,
    pub text: String,
    /// How many people liked it.
    pub likes: Option<u32>,
}

/// Half an hour, and more than one way to spend it.
pub struct Lunch {
    pub title: String,
    pub text: String,
    pub rows: Vec<Offer>,
}
#[derive(Clone)]
pub struct Offer {
    pub who: &'static str,
    /// What they say, and what it does tonight.
    pub text: String,
    pub tonight: &'static str,
}
impl Offer {
    pub fn new(who: &'static str, tonight: &'static str, text: impl Into<String>) -> Offer {
        Offer { who, text: text.into(), tonight }
    }
}

/// What one can bring along for a night: key, name, and what it does.
pub const PERKS: [(&str, &str, &str); 11] = [
    ("clause", "A bridge on a napkin", "The first clause of tonight's oath is known."),
    ("draught", "Snack trolley", "Two more draughts."),
    ("steady", "Steady hands", "So many parries may come a little early."),
    ("coin", "A small bet", "You land with 30 crowns."),
    ("wiki", "Tam's notes", "New enemies show their weak side once."),
    ("beat", "Nell's pencil", "Great enemies strike on a beat you can hear."),
    ("coffee", "Terrible coffee", "You get your breath back a fifth faster."),
    ("lamp", "Halvard's torch", "Blots keep their distance after dark."),
    ("list", "Gwen's list", "Addie can help again sooner."),
    ("edge", "Bea's letter opener", "Your weapon is one step better in the first fight."),
    ("nap", "Ten minutes' sleep", "The first time you fall, you get up at once."),
];
pub fn perk_known(k: &str) -> bool {
    PERKS.iter().any(|p| p.0 == k)
}
pub fn perk_text(k: &str) -> &'static str {
    PERKS.iter().find(|p| p.0 == k).map_or("", |p| p.2)
}
pub fn perk_name(k: &str) -> &'static str {
    PERKS.iter().find(|p| p.0 == k).map_or("", |p| p.1)
}

pub(super) fn yes(b: bool) -> String {
    if b { "true" } else { "false" }.into()
}

impl Game {
    // ------------------------------------------------------------ Opening and closing

    /// The game wants this window open. `arg` is a word it needs to know what it is about.
    pub fn open(&mut self, name: &'static str, arg: &str) {
        self.hold_still();
        self.up = Some(Up { name, arg: arg.into() });
        self.upn += 1;
    }
    pub fn is_up(&self, name: &str) -> bool {
        self.up.as_ref().is_some_and(|u| u.name == name)
    }
    /// It is put away, and the stretch hears `done <name>`.
    pub fn close(&mut self) {
        if let Some(u) = self.up.take() {
            self.cues.push(format!("done {}", u.name));
        }
    }

    /// What lies under a label of the script, to be read: each line a paragraph. The first line by
    /// `terms` is the title, the last by `phone` the signature.
    pub fn read_label(&mut self, skin: &'static str, label: &str) {
        let (mut title, mut sign, mut body) = (String::new(), String::new(), vec![]);
        for step in talk::block(label) {
            if let (Line::Say(who, _, text), true) = (&step.line, step.cond.iter().all(|c| self.is_so(c))) {
                let text = self.fill(text);
                match *who {
                    "terms" if title.is_empty() => title = text,
                    "phone" => sign = text,
                    _ => body.push(text),
                }
            }
        }
        self.read(Paper { skin, title, body, sign, tick: None });
    }
    pub fn read(&mut self, p: Paper) {
        self.win.paper = Some(p);
        self.open("read", "");
    }
    /// The same on a phone: `you` writes, everybody else is written to. The first line by `phone` is
    /// the title; on `boards` a line is "name, likes: text". Answers follow the last line.
    pub fn phone_label(&mut self, app: &'static str, label: &str) {
        let mut p = Phone { app, title: String::new(), at: self.clock_face(), rows: vec![], shown: 1, answers: vec![] };
        for step in talk::block(label) {
            if !step.cond.iter().all(|c| self.is_so(c)) {
                continue;
            }
            match &step.line {
                Line::Say("phone", _, text) if p.title.is_empty() => p.title = self.fill(text),
                Line::Say("boards", _, text) => {
                    let (head, text) = text.split_once(": ").unwrap_or(("somebody", text));
                    let (by, n) = head.split_once(", ").unwrap_or((head, "0"));
                    p.rows.push(Row { who: by.into(), name: by.into(), text: self.fill(text), likes: n.parse().ok() });
                }
                Line::Say(who, _, text) => p.rows.push(Row { who: who.to_string(), name: self.name_of(who), text: self.fill(text), likes: None }),
                Line::Pick(text, to) => p.answers.push((self.fill(text), to)),
                _ => {}
            }
        }
        // Boards and news are there all at once.
        if app != "chat" {
            p.shown = p.rows.len();
        }
        self.win.phone = Some(p);
        self.open("phone", "");
    }
    /// Offers, one of which can be taken. The stretch hears `slots <who>`, or `slots nobody`.
    pub fn offer(&mut self, title: &str, text: &str, rows: Vec<Offer>) {
        self.win.lunch = Some(Lunch { title: title.into(), text: text.into(), rows });
        self.open("slots", "");
    }

    pub(super) fn step_windows(&mut self, _real: f32) {}

    /// The hour as a clock shows it.
    pub fn clock_face(&self) -> String {
        let m = (self.hour * 60.0) as u32 % 1440;
        format!("{}:{:02}", m / 60, m % 60)
    }

    // ------------------------------------------------------------ What the page says

    /// One line from a window. `None` if there is no such window.
    pub(super) fn window(&mut self, name: &str, rest: &str) -> Option<String> {
        let (word, arg) = rest.split_once(' ').unwrap_or((rest, ""));
        // Everything can be put away with the same word, and only if it is there.
        let done = |g: &mut Game| {
            let up = g.is_up(name);
            if up {
                g.close();
            }
            yes(up)
        };
        Some(match name {
            "read" => match word {
                "tick" => {
                    let t = self.win.paper.as_mut().and_then(|p| p.tick.as_mut());
                    yes(t.map(|t| t.1 = arg == "1").is_some())
                }
                "done" => done(self),
                _ => self.paper_json(),
            },
            "phone" => match word {
                "next" => {
                    let more = self.win.phone.as_mut().is_some_and(|p| {
                        let more = p.shown < p.rows.len();
                        p.shown += more as usize;
                        more
                    });
                    if more {
                        self.fx.ui("message");
                    }
                    self.phone_json()
                }
                "answer" => {
                    let to = self.win.phone.as_ref().filter(|p| p.shown >= p.rows.len()).and_then(|p| p.answers.get(arg.parse::<usize>().unwrap_or(99))).cloned();
                    if let Some((text, to)) = to {
                        self.answered(text, to);
                    }
                    self.phone_json()
                }
                "done" => done(self),
                _ => self.phone_json(),
            },
            "slots" => match word {
                "pick" => {
                    let who = self.win.lunch.as_ref().and_then(|l| l.rows.iter().find(|r| r.who == arg)).map(|r| r.who);
                    if let (Some(who), true) = (who, self.is_up("slots")) {
                        self.up = None;
                        self.week.spend(who);
                        self.cues.push(format!("slots {who}"));
                    }
                    yes(who.is_some())
                }
                "done" => {
                    let up = self.is_up("slots");
                    if up {
                        self.up = None;
                        self.cues.push("slots nobody".into());
                    }
                    yes(up)
                }
                _ => self.lunch_json(),
            },
            "book" => self.book(rest),
            "map" => self.map_json(),
            // Those that nobody has built yet can at least be put away.
            "badge" | "make" | "desk" | "meet" | "oath" | "smith" | "bind" | "record" | "page" => match word {
                "done" => done(self),
                _ => object(|j| {
                    j.str("window", name);
                }),
            },
            _ => return None,
        })
    }

    /// We have written something, and somebody writes back.
    fn answered(&mut self, text: String, to: &'static str) {
        let mut rows = vec![Row { who: "you".into(), name: self.week.badge.clone(), text, likes: None }];
        let mut answers = vec![];
        for step in talk::block(to) {
            if !step.cond.iter().all(|c| self.is_so(c)) {
                continue;
            }
            match &step.line {
                Line::Say(who, _, text) => rows.push(Row { who: who.to_string(), name: self.name_of(who), text: self.fill(text), likes: None }),
                Line::Pick(text, to) => answers.push((self.fill(text), *to)),
                Line::Do(d) => self.does(d),
                _ => {}
            }
        }
        self.fx.ui("message");
        if let Some(p) = &mut self.win.phone {
            p.rows.extend(rows);
            p.shown += 1;
            p.answers = answers;
        }
    }

    fn paper_json(&self) -> String {
        let Some(p) = &self.win.paper else { return "null".into() };
        object(|j| {
            j.str("skin", p.skin).str("title", &p.title).strs("body", &p.body);
            if !p.sign.is_empty() {
                j.str("sign", &p.sign);
            }
            if let Some((t, on)) = &p.tick {
                j.obj("tick", |j| {
                    j.str("t", t).yes("on", *on);
                });
            }
            j.yes("more", false);
        })
    }
    fn phone_json(&self) -> String {
        let Some(p) = &self.win.phone else { return "null".into() };
        let all = p.shown >= p.rows.len();
        let rows: Vec<String> = p
            .rows
            .iter()
            .take(p.shown)
            .map(|r| {
                object(|j| {
                    j.str("k", &r.who).str("w", &r.name).yes("me", r.who == "you").str("t", &r.text);
                    if let Some(n) = r.likes {
                        j.int("n", n);
                    }
                })
            })
            .collect();
        object(|j| {
            j.str("app", p.app).str("title", &p.title).str("at", &p.at).list("rows", &rows);
            let answers: Vec<String> = if all { p.answers.iter().map(|a| quote(&a.0)).collect() } else { vec![] };
            j.list("answers", &answers).yes("more", !all);
        })
    }
    fn lunch_json(&self) -> String {
        let Some(l) = &self.win.lunch else { return "null".into() };
        let rows: Vec<String> = l
            .rows
            .iter()
            .map(|r| {
                object(|j| {
                    j.str("k", r.who).str("who", r.who).str("n", &self.name_of(r.who)).str("t", &self.fill(&r.text)).str("tonight", r.tonight);
                })
            })
            .collect();
        object(|j| {
            j.str("title", &l.title).str("x", &l.text).list("rows", &rows);
        })
    }
}
