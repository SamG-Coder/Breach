//! What goes on two legs and is nobody.

use crate::body::*;
use crate::cast::*;

/// An imp with a candle for a head, which steals light.
pub(crate) fn wickling() -> Body {
    villager(0)
}
/// The one that shouts at the others and carries the snuffer.
pub(crate) fn snuffer() -> Body {
    villager(0)
}
/// Hollow armour in livery that shows people out of the Archive.
pub(crate) fn usher() -> Body {
    villager(0)
}
/// The same, with epaulettes.
pub(crate) fn headusher() -> Body {
    villager(0)
}
