//! Things people carry: weapons, tools, a door, and a crane out of paper.
//!
//! Everything is modelled point up around the grip, which is the origin; a mask or a visor around the
//! middle of a head of size one.

use super::office_things as office;
use crate::cast::Gear;
use crate::mesh::Builder;

/// Builds one of them. False if it is not one of ours.
pub(crate) fn build(g: Gear, b: &mut Builder) -> bool {
    match g {
        Gear::Long0 => stand_in(Gear::Rusty, b),
        Gear::Long1 => stand_in(Gear::Guild, b),
        Gear::Long2 => stand_in(Gear::Starfall, b),
        Gear::Twin0 => stand_in(Gear::Rusty, b),
        Gear::Twin1 => stand_in(Gear::Guild, b),
        Gear::Twin2 => stand_in(Gear::Starfall, b),
        Gear::Gavel0 => stand_in(Gear::Hammer, b),
        Gear::Gavel1 => stand_in(Gear::Hammer, b),
        Gear::Gavel2 => stand_in(Gear::Stamp, b),
        Gear::Pike0 => stand_in(Gear::Spear, b),
        Gear::Pike1 => stand_in(Gear::Spear, b),
        Gear::Pike2 => stand_in(Gear::Spear, b),
        Gear::Vantage => stand_in(Gear::Holy, b),
        Gear::Pen => stand_in(Gear::Opener, b),
        Gear::Door => stand_in(Gear::Clipboard, b),
        Gear::Knocker => stand_in(Gear::Club, b),
        Gear::Candlestaff => stand_in(Gear::Staff, b),
        Gear::Lamppole => stand_in(Gear::Spear, b),
        Gear::Snuff => stand_in(Gear::Spear, b),
        Gear::Halberd => stand_in(Gear::Spear, b),
        Gear::Lantern => made(office::lantern, b),
        Gear::Torch => made(|b| office::torch(b, true), b),
        Gear::Mug => made(office::mug, b),
        Gear::Tray => made(office::tray, b),
        Gear::Broom => made(office::broom, b),
        Gear::OfficeStamp => made(office::stamp, b),
        Gear::Note => made(office::note, b),
        Gear::Chopsticks => made(office::chopsticks, b),
        Gear::Visor => made(office::visor, b),
        Gear::Headphones => made(office::headphones, b),
        Gear::Crutch => made(office::crutch, b),
        Gear::Keyring => made(office::keyring, b),
        Gear::Coat => made(office::coat, b),
        Gear::Ladder => made(office::ladder, b),
        Gear::Card => stand_in(Gear::Phone, b),
        Gear::CraneBody => stand_in(Gear::Phone, b),
        Gear::CraneWing => stand_in(Gear::Phone, b),
        Gear::CraneNeck => stand_in(Gear::Phone, b),
        Gear::CraneTail => stand_in(Gear::Phone, b),
        Gear::Sheet => stand_in(Gear::Clipboard, b),
        _ => false,
    }
}

fn made(f: impl FnOnce(&mut Builder), b: &mut Builder) -> bool {
    f(b);
    true
}
/// Until the real one is made.
fn stand_in(g: Gear, b: &mut Builder) -> bool {
    crate::cast::arm(g, b);
    true
}
