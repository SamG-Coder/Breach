//! What the Marches have against visitors.

pub mod blots;
pub mod creases;
pub mod dogear;
pub mod folk;
pub mod giants;
pub mod moves;
pub mod paper;
pub mod pieces;
pub mod ushers;

use crate::cast::Gear;
use crate::mesh::Builder;

/// What the hands of creatures hold. False if it is not one of theirs.
pub(crate) fn gear(g: Gear, b: &mut Builder) -> bool {
    match g {
        Gear::Snuff => folk::snuff(b),
        Gear::Halberd => ushers::halberd(b),
        _ => return false,
    }
    true
}
