//! What one looks like: everything the two mirrors of the game can change, as small numbers, as a
//! short code to pass on, and as a body.
//!
//! A look is a list of picks, one for every [`Row`]. The page draws the rows without knowing what
//! they mean, the dice throw them, the save file keeps their code, and [`make`] turns them into
//! somebody. Looks never change strength, reach or how easily one is hit.

use crate::body::Body;
use crate::math::Rng;

/// Which of the two mirrors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Slot {
    /// The photo on the badge: the real one, at nine in the morning.
    You,
    /// The antechamber: anybody at all.
    Avatar,
}

impl Slot {
    pub fn key(self) -> &'static str {
        ["you", "avatar"][self as usize]
    }
    pub fn from_key(k: &str) -> Option<Slot> {
        [Slot::You, Slot::Avatar].into_iter().find(|s| s.key() == k)
    }
}

/// How a row is shown and what its numbers mean.
#[derive(Clone, Copy, Debug)]
pub enum Pick {
    /// One of these, shown as a picture with a word under it.
    Tiles(&'static [&'static str]),
    /// One of these colours: what it is called, and its two tones.
    Swatch(&'static [(&'static str, [u32; 2])]),
    /// From one word to another in so many steps.
    Slide(&'static str, &'static str, u8),
}

impl Pick {
    pub fn count(self) -> u8 {
        match self {
            Pick::Tiles(l) => l.len() as u8,
            Pick::Swatch(l) => l.len() as u8,
            Pick::Slide(_, _, n) => n,
        }
    }
}

/// One thing that can be picked.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub key: &'static str,
    pub name: &'static str,
    /// The page it is on, with the name of the page: "Hair".
    pub page: &'static str,
    /// How the camera looks at it: "whole", "bust", "face", "eyes", "back".
    pub shot: &'static str,
    pub pick: Pick,
    /// What a good-looking default has here.
    pub start: u8,
    /// Changes the face only, which needs no new body.
    pub live: bool,
}

const SKINS: &[(&str, [u32; 2])] = &[("Sand", [0xf2c9a8, 0xd9a07c]), ("Umber", [0x8a5636, 0x5e3620])];
const HAIRS: &[(&str, [u32; 2])] = &[("Ink", [0x191d2a, 0x384056]), ("Chestnut", [0x4a2c18, 0x8a5a34])];

const YOU: &[Row] = &[
    Row { key: "skin", name: "Skin", page: "Badge", shot: "bust", pick: Pick::Swatch(SKINS), start: 0, live: false },
    Row { key: "hair.tint", name: "Hair", page: "Badge", shot: "bust", pick: Pick::Swatch(HAIRS), start: 0, live: false },
];
const AVATAR: &[Row] = &[
    Row { key: "skin", name: "Skin", page: "Skin", shot: "bust", pick: Pick::Swatch(SKINS), start: 0, live: false },
    Row { key: "hair.tint", name: "Colour", page: "Hair", shot: "bust", pick: Pick::Swatch(HAIRS), start: 0, live: false },
    Row { key: "build.height", name: "Height", page: "Frame", shot: "whole", pick: Pick::Slide("short", "tall", 9), start: 4, live: false },
];

pub fn rows(s: Slot) -> &'static [Row] {
    match s {
        Slot::You => YOU,
        Slot::Avatar => AVATAR,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Looks {
    pub slot: Slot,
    /// One for every row, in their order.
    pub picks: Vec<u8>,
}

impl Looks {
    pub fn new(slot: Slot) -> Looks {
        Looks { slot, picks: rows(slot).iter().map(|r| r.start).collect() }
    }
    pub fn get(&self, key: &str) -> u8 {
        rows(self.slot).iter().position(|r| r.key == key).map_or(0, |i| self.picks[i])
    }
    /// Picks something. False if there is no such row or no such pick.
    pub fn set(&mut self, key: &str, v: u8) -> bool {
        let Some(i) = rows(self.slot).iter().position(|r| r.key == key) else { return false };
        let ok = v < rows(self.slot)[i].pick.count();
        if ok {
            self.picks[i] = v;
        }
        ok
    }
    /// Throws the dice for all rows of a page, or for all there are, but not for what is `kept`.
    pub fn dice(&mut self, r: &mut Rng, page: Option<&str>, kept: &[String]) {
        for (i, row) in rows(self.slot).iter().enumerate() {
            if page.is_none_or(|p| p == row.page) && !kept.iter().any(|k| k == row.page) {
                self.picks[i] = r.below(row.pick.count() as usize) as u8;
            }
        }
    }
    /// The look as a word one can send to a friend.
    pub fn code(&self) -> String {
        self.picks.iter().map(|p| format!("{p:02x}")).collect()
    }
    pub fn read(slot: Slot, code: &str) -> Option<Looks> {
        let n = rows(slot).len();
        let picks: Option<Vec<u8>> = (0..n).map(|i| code.get(i * 2..i * 2 + 2).and_then(|h| u8::from_str_radix(h, 16).ok())).collect();
        picks.filter(|p| p.iter().zip(rows(slot)).all(|(p, r)| *p < r.pick.count())).map(|picks| Looks { slot, picks })
    }
}

/// Somebody who looks like that, dressed for the place.
pub fn make(l: &Looks) -> Body {
    crate::cast::villager(if l.get("skin") > 0 { 3 } else { 0 })
}
/// Somebody nobody has changed yet.
pub(crate) fn body(s: Slot) -> Body {
    make(&Looks::new(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_brings_back_the_same_look() {
        let mut r = Rng::new(7);
        for s in [Slot::You, Slot::Avatar] {
            for _ in 0..50 {
                let mut l = Looks::new(s);
                l.dice(&mut r, None, &[]);
                assert_eq!(Looks::read(s, &l.code()), Some(l));
            }
            assert_eq!(Looks::read(s, "nonsense!"), None);
        }
    }
}
