//! The people of the fourteenth floor, as they come in at nine.

use crate::body::*;
use crate::cast::*;

/// Next desk: headphones, a cardigan two sizes too big, sticky notes.
pub(crate) fn nell() -> Body {
    villager(3)
}
/// Team lead: rolled sleeves, a tie that gave up at ten, a mug.
pub(crate) fn dom() -> Body {
    villager(0)
}
/// The intern: dyed hair, a lanyard full of pins, a cardigan of many colours.
pub(crate) fn tam() -> Body {
    villager(1)
}
/// The caretaker of the evening: overall, white beard, a torch on his belt.
pub(crate) fn halvard() -> Body {
    villager(2)
}
/// From Accounts.
pub(crate) fn gwen() -> Body {
    villager(1)
}
/// From Claims.
pub(crate) fn osman() -> Body {
    villager(0)
}
/// From Legal.
pub(crate) fn bea() -> Body {
    villager(3)
}
/// Behind the counter of the noodle bar.
pub(crate) fn sol() -> Body {
    villager(2)
}
