//! What one arrives in.

use super::person::Person;
use super::work;
use crate::body::*;

/// Where one comes from, and the dyes that go with it.
pub static ORIGINS: [(&str, [u8; 3]); 6] = [("courier", [11, 8, 5]), ("debtor", [15, 2, 9]), ("gambler", [14, 3, 7]), ("clerk", [1, 3, 13]), ("warden", [0, 1, 7]), ("nobody", [12, 1, 0])];

pub fn dress(b: &mut Body, p: &Person, _outfit: u8, dyes: [u32; 3]) {
    work::nobody(b, p, cloth(dyes[0]), cloth(dyes[1]), cloth(dyes[2]));
}
