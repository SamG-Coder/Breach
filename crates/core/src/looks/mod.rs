//! What one looks like: everything the two mirrors of the game can change, as small numbers, as a
//! short code to pass on, and as a body.
//!
//! A look is a list of picks, one for every [`Row`]. The page draws the rows without knowing what
//! they mean, the dice throw them, the save file keeps their code, and [`make`] turns them into
//! somebody. Looks never change strength, reach or how easily one is hit.
//!
//! The badge offers few rows, but it is made of the same parts as the avatar: a photo is a choice
//! among them ([`Looks::from_badge`]), and so whoever keeps the scan can go on from there.

mod coils;
mod dice;
mod extras;
mod faces;
mod frames;
mod hairs;
mod hats;
mod outfits;
mod person;
mod rows;
mod skin;
mod wear;
mod work;

use crate::body::Body;
use crate::math::Rng;
use crate::mesh::Features;
use person::Person;
pub use rows::WICKSTEEL;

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
    pub const fn count(self) -> u8 {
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

pub fn rows(s: Slot) -> &'static [Row] {
    rows::of(s)
}

/// Finished people to begin with: what they are called, and the rows in which they differ from the
/// one everybody starts as.
pub fn presets(s: Slot) -> &'static [(&'static str, &'static [(&'static str, u8)])] {
    dice::presets(s)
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
    /// One of the finished people.
    pub fn preset(slot: Slot, i: usize) -> Looks {
        let mut l = Looks::new(slot);
        for (k, v) in presets(slot)[i].1 {
            assert!(l.set(k, *v), "{k} {v}");
        }
        l
    }
    pub fn get(&self, key: &str) -> u8 {
        rows(self.slot).iter().position(|r| r.key == key).map_or(0, |i| self.picks[i])
    }
    /// Picks something. False if there is no such row or no such pick.
    ///
    /// A whole face brings all its parts along: after it, every row on it can be changed by itself.
    pub fn set(&mut self, key: &str, v: u8) -> bool {
        let Some(i) = rows(self.slot).iter().position(|r| r.key == key) else { return false };
        let ok = v < rows::reach(self.slot, i);
        if ok {
            self.picks[i] = v;
            if key == "face" && self.slot == Slot::Avatar {
                let w = &faces::WHOLE[v as usize];
                self.parts(w);
                self.set("iris", if w.dark != w.iris && v < faces::NIGHT as u8 && self.deep() { w.dark } else { w.iris });
            }
        }
        ok
    }
    /// The rows a whole face consists of.
    fn parts(&mut self, w: &faces::Whole) {
        for (k, v) in [
            ("nose", w.nose), ("nose.size", w.big), ("mouth", w.mouth), ("jaw", w.jaw), ("long", w.long), ("cheeks", w.cheeks), ("lines", w.lines), ("age", w.age), ("blush", w.blush),
            ("eyes", w.eyes), ("eyes.size", w.trim[0]), ("eyes.tilt", w.trim[1]), ("eyes.soft", w.trim[2]), ("brows", w.brows), ("brows.weight", w.weight), ("lashes", w.lashes),
        ] {
            self.set(k, v);
        }
    }
    /// Skin that comes with dark eyes by nature.
    fn deep(&self) -> bool {
        (3..6).contains(&skin::TONES[self.get("skin") as usize].depth)
    }

    /// The avatar somebody is before anything has been changed: the one on the badge, dressed for
    /// another world.
    pub fn from_badge(you: &Looks) -> Looks {
        let mut l = Looks::new(Slot::Avatar);
        if you.slot != Slot::You {
            return l;
        }
        l.set("frame", frames::PLAIN[you.get("frame") as usize].1);
        l.set("build.curve", you.get("figure") * 2);
        l.set("skin", you.get("skin"));
        l.set("face", you.get("face"));
        l.set("beard", rows::OFFICE_BEARDS[you.get("beard") as usize]);
        l.set("wear.eyes", rows::OFFICE_GLASSES[you.get("glasses") as usize]);
        l.set("hair.cut", rows::OFFICE_HAIR[you.get("hair.cut") as usize]);
        l.set("hair.tint", you.get("hair.tint"));
        // Nobody has been to a tailor there yet.
        l.outfit("nobody");
        l
    }
    /// Puts on what somebody of this origin arrives in: `courier debtor gambler clerk warden nobody`.
    /// Everything can still be changed afterwards. False if nobody comes from there.
    pub fn outfit(&mut self, origin: &str) -> bool {
        let k = origin.trim().to_ascii_lowercase();
        let Some(o) = outfits::ORIGINS.iter().position(|o| k.contains(o.0)) else { return false };
        let dyes = outfits::ORIGINS[o].1;
        self.set("outfit", o as u8);
        for (row, d) in ["dye.a", "dye.b", "dye.c"].into_iter().zip(dyes) {
            self.set(row, d);
        }
        true
    }

    /// Throws the dice for all rows of a page, or for all there are, but not for what is `kept`.
    /// What stays has a say in what comes: nothing falls that does not go with it.
    pub fn dice(&mut self, r: &mut Rng, page: Option<&str>, kept: &[String]) {
        let wanted = |p: &str| page.is_none_or(|q| q == p) && !kept.iter().any(|k| k == p);
        dice::throw(self, r, &wanted);
    }
    /// A close relative: the same family, another nose. The same number always finds the same one.
    pub fn kin(&self, seed: u64) -> Looks {
        dice::kin(self, seed)
    }

    /// The look as a word one can send to a friend: which kind of code it is, all the picks as one
    /// long number, and a sign that tells whether it was copied down right.
    pub fn code(&self) -> String {
        let mut n = vec![0u8; digits(self.slot)];
        for (i, p) in self.picks.iter().enumerate().rev() {
            // Times the number of picks, plus this one.
            let mut carry = *p as u32;
            for d in n.iter_mut().rev() {
                let v = *d as u32 * rows::reach(self.slot, i) as u32 + carry;
                (*d, carry) = ((v & 31) as u8, v >> 5);
            }
        }
        let first = VERSION * 2 + self.slot as u8;
        let all: Vec<u8> = std::iter::once(first).chain(n).collect();
        all.iter().chain([&check(&all)]).map(|d| SIGNS[*d as usize] as char).collect()
    }
    /// Small letters, spaces and dashes do no harm, and whoever writes an O for a nought is right, too.
    pub fn read(slot: Slot, code: &str) -> Option<Looks> {
        let sign = |c: char| {
            let c = match c.to_ascii_uppercase() {
                'O' => '0',
                'I' | 'L' => '1',
                c => c,
            };
            SIGNS.iter().position(|s| *s as char == c).map(|i| i as u8)
        };
        let all: Vec<u8> = code.chars().filter(|c| !c.is_whitespace() && *c != '-').map(sign).collect::<Option<_>>()?;
        let (last, all) = all.split_last()?;
        if all.len() != digits(slot) + 1 || all[0] != VERSION * 2 + slot as u8 || *last != check(all) {
            return None;
        }
        let mut n = all[1..].to_vec();
        let picks = (0..rows(slot).len())
            .map(|i| {
                let by = rows::reach(slot, i) as u32;
                let mut rest = 0;
                for d in &mut n {
                    let v = rest << 5 | *d as u32;
                    (*d, rest) = ((v / by) as u8, v % by);
                }
                rest as u8
            })
            .collect();
        n.iter().all(|d| *d == 0).then_some(Looks { slot, picks })
    }

    /// Everything of a face that is drawn and not modelled. After a change of a row that is `live`
    /// this is all that has to be made anew.
    pub fn features(&self) -> Features {
        Person::of(self).features()
    }
    /// The same figure as a machine sees it: one pale grey stuff from head to foot, every feature in
    /// its place and no colour at all.
    pub fn scan(&self) -> Body {
        Person::of(self).scan()
    }
}

/// Digits and capitals without the four that are easily taken for others.
const SIGNS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// Goes up when rows are added or moved: an old code must not turn into a stranger.
const VERSION: u8 = 1;

/// How many signs the picks of a mirror take.
fn digits(s: Slot) -> usize {
    let bits: f32 = (0..rows(s).len()).map(|i| (rows::reach(s, i) as f32).log2()).sum();
    (bits / 5.0).ceil() as usize
}
fn check(all: &[u8]) -> u8 {
    (all.iter().enumerate().map(|(i, d)| *d as u32 * (2 * i as u32 + 3)).sum::<u32>() & 31) as u8
}

/// Somebody who looks like that, dressed for the place.
pub fn make(l: &Looks) -> Body {
    Person::of(l).body()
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
            for _ in 0..200 {
                let mut l = Looks::new(s);
                l.dice(&mut r, None, &[]);
                let code = l.code();
                assert!(code.len() <= 40, "{code}");
                assert_eq!(Looks::read(s, &code), Some(l.clone()));
                assert_eq!(Looks::read(s, &code.to_lowercase()), Some(l.clone()));
                // One wrong sign, or two in the wrong order, is nobody.
                let mut wrong: Vec<char> = code.chars().collect();
                let i = r.below(wrong.len());
                wrong[i] = if wrong[i] == '7' { '8' } else { '7' };
                assert_eq!(Looks::read(s, &wrong.into_iter().collect::<String>()), None);
            }
            assert_eq!(Looks::read(s, "nonsense!"), None);
            assert_eq!(Looks::read(s, ""), None);
            // All the way to the end of every row.
            let all = Looks { slot: s, picks: (0..rows(s).len()).map(|i| rows::reach(s, i) - 1).collect() };
            assert_eq!(Looks::read(s, &all.code()), Some(all));
        }
        assert_eq!(Looks::read(Slot::You, &Looks::new(Slot::Avatar).code()), None);
    }

    #[test]
    fn every_row_has_a_word_for_everything() {
        for s in [Slot::You, Slot::Avatar] {
            for (i, r) in rows(s).iter().enumerate() {
                assert!(r.start < r.pick.count(), "{}", r.key);
                assert!(rows(s).iter().filter(|q| q.key == r.key).count() == 1, "{} twice", r.key);
                assert!(["whole", "bust", "face", "eyes", "back"].contains(&r.shot));
                let words: Vec<&str> = match r.pick {
                    Pick::Tiles(t) => t.to_vec(),
                    Pick::Swatch(t) => t.iter().map(|t| t.0).collect(),
                    Pick::Slide(a, b, _) => vec![a, b],
                };
                for (k, w) in words.iter().enumerate() {
                    assert!(!w.is_empty() && !w.chars().any(|c| c.is_ascii_digit()), "{} has {w:?}", r.key);
                    assert!(!words[..k].contains(w), "{} has two of {w:?}", r.key);
                }
                assert!(rows::reach(s, i) >= r.pick.count());
            }
        }
    }

    /// What the page may change without a new body must not need one.
    #[test]
    fn live_rows_leave_the_body_alone() {
        let l = Looks::new(Slot::Avatar);
        let was = make(&l).mesh;
        for r in rows(Slot::Avatar).iter().filter(|r| r.live) {
            let mut k = l.clone();
            let v = if r.start == 0 { r.pick.count() - 1 } else { 0 };
            assert!(k.set(r.key, v));
            let now = make(&k).mesh;
            assert!(now.verts.len() == was.verts.len() && now.verts.iter().zip(&was.verts).all(|(a, b)| a == b), "{} changes the body", r.key);
            assert_eq!(now.face, Some(k.features()), "{}", r.key);
            assert!(k.features() != l.features() || r.key == "mark.tint" || r.key == "mark.more", "{} changes nothing", r.key);
        }
    }

    /// The photo and the avatar of whoever keeps the scan are the same person.
    #[test]
    fn the_scan_is_the_one_on_the_badge() {
        let mut r = Rng::new(3);
        for _ in 0..20 {
            let mut you = Looks::new(Slot::You);
            you.dice(&mut r, None, &[]);
            let (a, b) = (you.features(), Looks::from_badge(&you).features());
            assert_eq!(a, b);
        }
    }

    #[test]
    fn everybody_fits_the_budget() {
        let mut r = Rng::new(11);
        for i in 0..14 {
            let s = [Slot::You, Slot::Avatar][i % 2];
            let mut l = Looks::new(s);
            l.dice(&mut r, None, &[]);
            let b = make(&l);
            assert!(b.mesh.tris() < 140_000, "{} triangles: {}", b.mesh.tris(), l.code());
            assert!(b.rig.joint_count() < 256, "{} joints: {}", b.rig.joint_count(), l.code());
            assert!(b.mesh.verts.iter().all(|v| v.v.pos.iter().all(|x| x.is_finite())), "{}", l.code());
        }
    }
}
