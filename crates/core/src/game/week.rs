//! What outlives a stretch of the week: who one is, what has been said and promised, what was done
//! well and what was not. It is written into the save file as plain lines, `key=value`.

use super::flow::Day;
use crate::looks::{Looks, Slot};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// How somebody is spoken of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum They {
    She,
    He,
    #[default]
    They,
}

pub const THEYS: [(They, &str, [&str; 5]); 3] = [
    (They::She, "she/her", ["she", "her", "her", "She", "Her"]),
    (They::He, "he/him", ["he", "him", "his", "He", "His"]),
    (They::They, "they/them", ["they", "them", "their", "They", "Their"]),
];

impl They {
    pub fn words(self) -> &'static str {
        THEYS[self as usize].1
    }
    pub fn from_words(s: &str) -> Option<They> {
        THEYS.iter().find(|t| t.1 == s).map(|t| t.0)
    }
    /// she, her, her, She, Her
    pub fn forms(self) -> [&'static str; 5] {
        THEYS[self as usize].2
    }
}

/// How one fights. Chosen in the antechamber, changed at Joss's from Tuesday on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Disc {
    #[default]
    Longblade,
    Twins,
    Gavel,
    Pike,
}

/// Where one comes from. What it gives, what it takes, and what comes of it on Friday.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Origin {
    Courier,
    Debtor,
    Gambler,
    Clerk,
    Warden,
    #[default]
    Nobody,
}

/// Something one can be: key, name, gain, price, and a word about it.
pub struct Trade {
    pub key: &'static str,
    pub name: &'static str,
    pub plus: &'static str,
    pub minus: &'static str,
    pub text: &'static str,
}

const fn trade(key: &'static str, name: &'static str, plus: &'static str, minus: &'static str, text: &'static str) -> Trade {
    Trade { key, name, plus, minus, text }
}

pub const DISCS: [Trade; 4] = [
    trade("longblade", "Longblade", "The widest parry", "Nothing special without it", "One edge, one answer."),
    trade("twins", "Twins", "The fastest hands", "Guard lets half through", "Two short blades and no patience."),
    trade("gavel", "Gavel", "Breaks composure, never stopped mid-swing", "Slow, hungry for breath", "It has the last word."),
    trade("pike", "Pike", "Reach", "Helpless up close", "Everything is somebody else's distance."),
];
pub const ORIGINS: [Trade; 6] = [
    trade("courier", "Courier", "Sprint a quarter longer, four draughts", "A tenth less health", "You know the short way."),
    trade("debtor", "Debtor", "A weapon one step better", "A fifth of all coin goes to the lender", "Until 1000 are paid."),
    trade("gambler", "Gambler", "Twice the luck", "A draught heals somewhere between a tenth and six", "Nobody knows which."),
    trade("clerk", "Clerk", "Every oath shows its first clause", "A tenth less attack", "You read the small print for a living. Again."),
    trade("warden", "Night Warden", "Stronger after dark", "Weaker by day", "You have never seen a noon you liked."),
    trade("nobody", "Nobody", "A fifth art at level ten", "Nothing at all until then", "It says nothing on the form, and nobody asks."),
];

impl Disc {
    pub const ALL: [Disc; 4] = [Disc::Longblade, Disc::Twins, Disc::Gavel, Disc::Pike];
    pub fn trade(self) -> &'static Trade {
        &DISCS[self as usize]
    }
    pub fn from_key(k: &str) -> Option<Disc> {
        Disc::ALL.into_iter().find(|d| d.trade().key == k)
    }
}
impl Origin {
    pub const ALL: [Origin; 6] = [Origin::Courier, Origin::Debtor, Origin::Gambler, Origin::Clerk, Origin::Warden, Origin::Nobody];
    pub fn trade(self) -> &'static Trade {
        &ORIGINS[self as usize]
    }
    pub fn from_key(k: &str) -> Option<Origin> {
        Origin::ALL.into_iter().find(|o| o.trade().key == k)
    }
}

/// A word that was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Given,
    Kept,
    Broken,
}

/// The five promises that end in the register, in the order one makes them: to whom, what stands
/// there in the end, and the words themselves.
pub const PROMISES: [(&str, &str, &str); 5] = [
    ("quince", "The key", "I'll bring it back."),
    ("quiet", "I'll be there", "I'll be there."),
    ("hal", "To the last one", "I'll see it to the last one."),
    ("regards", "I'll be early", "I'll be early."),
    ("addie", "I'll fold you again", "I'll fold you again."),
];

/// What has to be touched three times before Friday decides it. `pace.rs` counts.
pub const THREADS: [&str; 11] = ["notch", "folder", "pencil", "nod", "carter", "kerb", "number", "hold", "stay", "regards", "theory"];

/// How a case at the desk went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Right,
    /// Dom had to solve it aloud.
    Shown,
    /// Nell did it.
    Covered,
}

/// The number Corporal Pym gives out for the queue.
pub const NUMBER: u32 = 4113;

#[derive(Clone, Debug)]
pub struct Week {
    pub day: Day,
    /// Which stretch it is, counted along [`super::flow::ORDER`].
    pub part: usize,
    /// The name on the badge, and the one over one's head at night.
    pub badge: String,
    pub handle: String,
    pub they: They,
    /// The photo, and whoever one has become.
    pub you: Looks,
    pub avatar: Looks,
    pub disc: Disc,
    pub origin: Origin,
    flags: BTreeSet<String>,
    /// Free slots that were spent, and with whom.
    friends: BTreeMap<String, u32>,
    /// What was brought along for tonight: key, and how many are left of it.
    pub perks: Vec<(String, u32)>,
    pub pay: u32,
    /// Every case that has been on the desk: its number, how it ended, and how many seals.
    pub cases: Vec<(String, Verdict, u32)>,
    /// The five things for the flat that are there already.
    pub bought: BTreeSet<String>,
    promises: BTreeMap<String, Word>,
    threads: BTreeMap<String, u32>,
    /// Everything that has got a name on the screen, a card or an explanation, in that order.
    pub named: Vec<String>,
    /// How often somebody offered money for what he said, and was refused.
    pub refused: u32,
    /// Strangers one has helped.
    pub helped: u32,
    /// How often one was the last one out.
    pub lastout: u32,
    /// Which letter of the handle is gone, since Thursday.
    pub gap: Option<usize>,
    /// Something was borrowed from tomorrow.
    pub owes: bool,
    /// Blows one knows by heart, for good.
    pub heart: BTreeSet<String>,
    /// Slips of paper: a heading and what it says.
    pub notes: Vec<(String, String)>,
    /// Seconds of play.
    pub secs: f32,
}

impl Default for Week {
    fn default() -> Self {
        Week {
            day: Day::Mon,
            part: 0,
            badge: "Sam".into(),
            handle: "Newcomer".into(),
            they: They::They,
            you: Looks::new(Slot::You),
            avatar: Looks::new(Slot::Avatar),
            disc: Disc::Longblade,
            origin: Origin::Nobody,
            flags: BTreeSet::new(),
            friends: BTreeMap::new(),
            perks: vec![],
            pay: 0,
            cases: vec![],
            bought: BTreeSet::new(),
            promises: BTreeMap::new(),
            threads: BTreeMap::new(),
            named: vec![],
            refused: 0,
            helped: 0,
            lastout: 0,
            gap: None,
            owes: false,
            heart: BTreeSet::new(),
            notes: vec![],
            secs: 0.0,
        }
    }
}

/// The letter that stands where one is missing. The page draws a smudge for it.
pub const SMUDGE: char = '\u{e000}';

impl Week {
    /// Has this happened?
    pub fn flag(&self, f: &str) -> bool {
        self.flags.contains(f)
    }
    pub fn set(&mut self, f: &str) {
        self.flags.insert(clean(f));
    }
    pub fn unset(&mut self, f: &str) {
        self.flags.remove(f);
    }
    /// Slots spent with somebody.
    pub fn friend(&self, who: &str) -> u32 {
        self.friends.get(who).copied().unwrap_or(0)
    }
    pub fn spend(&mut self, who: &str) {
        *self.friends.entry(clean(who)).or_default() += 1;
    }
    pub fn friends(&self) -> impl Iterator<Item = (&str, u32)> {
        self.friends.iter().map(|f| (f.0.as_str(), *f.1))
    }
    pub fn perk(&self, k: &str) -> u32 {
        self.perks.iter().find(|p| p.0 == k).map_or(0, |p| p.1)
    }
    pub fn gain_perk(&mut self, k: &str, n: u32) {
        match self.perks.iter_mut().find(|p| p.0 == k) {
            Some(p) => p.1 += n,
            None => self.perks.push((clean(k), n)),
        }
    }
    /// Uses one up. False if there is none.
    pub fn use_perk(&mut self, k: &str) -> bool {
        let Some(i) = self.perks.iter().position(|p| p.0 == k && p.1 > 0) else { return false };
        self.perks[i].1 -= 1;
        if self.perks[i].1 == 0 {
            self.perks.remove(i);
        }
        true
    }

    /// One's word has been given. False if it was already.
    pub fn promise(&mut self, k: &str) -> bool {
        debug_assert!(PROMISES.iter().any(|p| p.0 == k), "nobody keeps a register of {k}");
        let new = !self.promises.contains_key(k);
        if new {
            self.promises.insert(k.into(), Word::Given);
        }
        new
    }
    pub fn keep(&mut self, k: &str) -> bool {
        self.settle(k, Word::Kept)
    }
    pub fn break_(&mut self, k: &str) -> bool {
        self.settle(k, Word::Broken)
    }
    /// What is settled stays settled, and nobody breaks a promise he never made.
    fn settle(&mut self, k: &str, how: Word) -> bool {
        match self.promises.get_mut(k) {
            Some(w) if *w == Word::Given => {
                *w = how;
                true
            }
            _ => false,
        }
    }
    pub fn word(&self, k: &str) -> Option<Word> {
        self.promises.get(k).copied()
    }

    /// Something that Friday will decide has been touched again.
    pub fn thread(&mut self, k: &str) {
        debug_assert!(THREADS.contains(&k), "no thread called {k}");
        *self.threads.entry(k.into()).or_default() += 1;
    }
    pub fn touched(&self, k: &str) -> u32 {
        self.threads.get(k).copied().unwrap_or(0)
    }
    /// Something gets a name on the screen. True the first time.
    pub fn name(&mut self, what: &str) -> bool {
        let what = clean(what);
        let new = !self.named.contains(&what);
        if new {
            self.named.push(what);
        }
        new
    }

    /// The name over one's head, with the gap that the Unmaker has left.
    pub fn over_head(&self) -> String {
        match self.gap {
            Some(i) => self.handle.chars().enumerate().map(|(k, c)| if k == i { SMUDGE } else { c }).collect(),
            None => self.handle.clone(),
        }
    }
    /// Rubs out one letter: never the first, never the only vowel.
    pub fn rub_out(&mut self) {
        let vowel = |c: char| "aeiouyAEIOUY".contains(c);
        let all: Vec<char> = self.handle.chars().collect();
        let vowels = all.iter().filter(|c| vowel(**c)).count();
        let fit = |i: usize| i > 0 && all[i].is_alphanumeric() && (!vowel(all[i]) || vowels > 1);
        // From the middle outwards, where one looks last.
        let mid = all.len() / 2;
        self.gap = (0..all.len()).filter(|i| fit(*i)).min_by_key(|i| i.abs_diff(mid));
    }

    pub fn store(&self) -> Vec<String> {
        let list = |l: &mut dyn Iterator<Item = String>| l.collect::<Vec<_>>().join("|");
        let word = |w: &Word| ["given", "kept", "broken"][*w as usize];
        let verdict = |v: &Verdict| ["right", "shown", "covered"][*v as usize];
        let mut o = vec![
            format!("name={}", clean(&self.badge)),
            format!("handle={}", clean(&self.handle)),
            // For the lanyards on the shelf: whoever only looks at a save sees this.
            format!("day={}", self.day.name()),
            format!("they={}", self.they.words()),
            format!("you={}", self.you.code()),
            format!("avatar={}", self.avatar.code()),
            format!("disc={}", self.disc.trade().key),
            format!("origin={}", self.origin.trade().key),
            format!("flags={}", list(&mut self.flags.iter().cloned())),
            format!("friends={}", list(&mut self.friends.iter().map(|f| format!("{}:{}", f.0, f.1)))),
            format!("perks={}", list(&mut self.perks.iter().map(|p| format!("{}:{}", p.0, p.1)))),
            format!("pay={}", self.pay),
            format!("cases={}", list(&mut self.cases.iter().map(|c| format!("{}:{}:{}", c.0, verdict(&c.1), c.2)))),
            format!("bought={}", list(&mut self.bought.iter().cloned())),
            format!("promises={}", list(&mut self.promises.iter().map(|p| format!("{}:{}", p.0, word(p.1))))),
            format!("threads={}", list(&mut self.threads.iter().map(|t| format!("{}:{}", t.0, t.1)))),
            format!("named={}", list(&mut self.named.iter().cloned())),
            format!("refused={}", self.refused),
            format!("helped={}", self.helped),
            format!("lastout={}", self.lastout),
            format!("owes={}", self.owes as u8),
            format!("heart={}", list(&mut self.heart.iter().cloned())),
            format!("notes={}", list(&mut self.notes.iter().map(|n| format!("{}~{}", clean(&n.0), clean(&n.1))))),
            format!("secs={:.0}", self.secs),
        ];
        if let Some(i) = self.gap {
            o.push(format!("gap={i}"));
        }
        o
    }

    /// Reads what [`Week::store`] has written. Whatever makes no sense is left as it was at the beginning.
    pub fn restore(map: &HashMap<&str, &str>) -> Week {
        let mut w = Week::default();
        let get = |k: &str| map.get(k).copied().filter(|v| !v.is_empty());
        let num = |k: &str| get(k).and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
        let list = |k: &str| -> Vec<&str> { get(k).map_or(vec![], |v| v.split('|').filter(|x| !x.is_empty()).collect()) };
        let pairs = |k: &str| -> Vec<(String, u32)> { list(k).into_iter().filter_map(|x| x.rsplit_once(':')).filter_map(|(a, b)| Some((a.to_string(), b.parse().ok()?))).collect() };
        if let Some(n) = get("name") {
            w.badge = name_of(n, "Sam");
        }
        if let Some(n) = get("handle") {
            w.handle = name_of(n, "Newcomer");
        }
        w.they = get("they").and_then(They::from_words).unwrap_or_default();
        w.you = get("you").and_then(|c| Looks::read(Slot::You, c)).unwrap_or(w.you);
        w.avatar = get("avatar").and_then(|c| Looks::read(Slot::Avatar, c)).unwrap_or(w.avatar);
        w.disc = get("disc").and_then(Disc::from_key).unwrap_or_default();
        w.origin = get("origin").and_then(Origin::from_key).unwrap_or_default();
        w.flags = list("flags").into_iter().map(String::from).collect();
        w.friends = pairs("friends").into_iter().collect();
        w.perks = pairs("perks");
        w.pay = num("pay");
        w.cases = list("cases")
            .into_iter()
            .filter_map(|c| {
                let mut it = c.split(':');
                let id = it.next()?.to_string();
                let v = match it.next()? {
                    "right" => Verdict::Right,
                    "shown" => Verdict::Shown,
                    _ => Verdict::Covered,
                };
                Some((id, v, it.next()?.parse().ok()?))
            })
            .collect();
        w.bought = list("bought").into_iter().map(String::from).collect();
        for p in list("promises") {
            let Some((k, how)) = p.split_once(':') else { continue };
            if PROMISES.iter().any(|q| q.0 == k) {
                w.promises.insert(k.into(), match how {
                    "kept" => Word::Kept,
                    "broken" => Word::Broken,
                    _ => Word::Given,
                });
            }
        }
        w.threads = pairs("threads").into_iter().filter(|t| THREADS.contains(&t.0.as_str())).collect();
        w.named = list("named").into_iter().map(String::from).collect();
        (w.refused, w.helped, w.lastout, w.owes) = (num("refused"), num("helped"), num("lastout"), num("owes") > 0);
        w.gap = get("gap").and_then(|v| v.parse().ok()).filter(|i| *i > 0 && *i < w.handle.chars().count());
        w.heart = list("heart").into_iter().map(String::from).collect();
        w.notes = list("notes").into_iter().filter_map(|n| n.split_once('~')).map(|(a, b)| (a.to_string(), b.to_string())).collect();
        w.secs = num("secs") as f32;
        w
    }
}

/// Without what would tear a line of the save file apart.
pub fn clean(s: &str) -> String {
    s.chars().filter(|c| !c.is_control() && !"|~=".contains(*c)).collect()
}

/// A name as it may be written down: letters, digits, blanks and `. _ -`, sixteen at most.
pub fn name_of(s: &str, or: &str) -> String {
    let s: String = s.chars().filter(|c| c.is_alphanumeric() || " ._-'".contains(*c)).take(16).collect();
    let s = s.trim();
    if s.is_empty() { or.into() } else { s.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_week_comes_back_as_it_was() {
        let mut w = Week { badge: "Ada".into(), handle: "OutOfOffice".into(), they: They::She, disc: Disc::Pike, origin: Origin::Clerk, pay: 31, ..Week::default() };
        w.set("fine print");
        w.spend("nell");
        w.spend("nell");
        w.gain_perk("steady", 2);
        w.cases.push(("4b".into(), Verdict::Right, 0));
        assert!(w.promise("quince") && !w.promise("quince"));
        w.promise("hal");
        w.keep("quince");
        w.thread("notch");
        w.name("Blots");
        w.notes.push(("Served".into(), "World's End. Friday, midnight.".into()));
        (w.refused, w.owes) = (2, true);
        w.rub_out();
        let text = w.store();
        let map: HashMap<&str, &str> = text.iter().filter_map(|l| l.split_once('=')).collect();
        let v = Week::restore(&map);
        assert_eq!(format!("{w:?}"), format!("{v:?}"));
        assert_eq!(v.word("quince"), Some(Word::Kept));
        assert!(v.over_head().contains(SMUDGE));
    }

    #[test]
    fn the_gap_leaves_a_name_that_can_be_read() {
        for n in ["OutOfOffice", "Bob", "Mrrk", "X", "aa", "7_of_9", "Zoe"] {
            let mut w = Week { handle: n.into(), ..Week::default() };
            w.rub_out();
            let Some(i) = w.gap else {
                assert!(n.chars().count() < 3, "{n} has lost nothing");
                continue;
            };
            assert!(i > 0, "{n} has lost its first letter");
            let vowels = |s: &str| s.chars().filter(|c| "aeiouyAEIOUY".contains(*c)).count();
            assert!(vowels(n) == 0 || vowels(&w.over_head()) > 0, "{n} has lost its only vowel");
        }
    }

    #[test]
    fn a_word_is_settled_once() {
        let mut w = Week::default();
        assert!(!w.keep("quiet"), "kept a promise nobody has made");
        w.promise("quiet");
        assert!(w.break_("quiet") && !w.keep("quiet"));
        assert_eq!(w.word("quiet"), Some(Word::Broken));
    }
}
