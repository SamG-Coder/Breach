//! Two that are more of a building than a body: the Toll Keeper and the Registrar.

use crate::beast;
use crate::body::Body;

pub const TOLL: u8 = 0;
pub const REGISTRAR: u8 = 1;
/// How many there are.
pub const COUNT: u8 = 2;

pub fn giant(i: u8) -> Body {
    match i {
        TOLL => toll_keeper(),
        _ => registrar(),
    }
}
/// A tollhouse of stone that turns out to be somebody: a bell in its chest, a barrier for an arm.
fn toll_keeper() -> Body {
    beast::golem()
}
/// Drawers, drawers, drawers, and a very small lamp to read by.
fn registrar() -> Body {
    beast::golem()
}
