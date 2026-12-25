//! Players: who the people of the day are at night, the best of them all, and strangers.

use crate::body::*;
use crate::cast::*;

/// Big Quiet: an enormous knight with a door for a shield.
pub(crate) fn quiet() -> Body {
    villager(0)
}
/// Kind Regards: a grey coat, gloves, perfect manners.
pub(crate) fn regards() -> Body {
    villager(2)
}
/// wickwatcher: small, robes, a rucksack of notes.
pub(crate) fn wick() -> Body {
    villager(1)
}
/// Vantage, level 99: everything money and time can get.
pub(crate) fn vantage() -> Body {
    villager(0)
}
/// A passer-by with too many belts.
pub(crate) fn passer0() -> Body {
    villager(0)
}
/// A passer-by in a robe that sweeps the street.
pub(crate) fn passer1() -> Body {
    villager(1)
}
/// A passer-by in full plate and flip-flops.
pub(crate) fn passer2() -> Body {
    villager(0)
}
/// A passer-by with a hat like a mushroom.
pub(crate) fn passer3() -> Body {
    villager(3)
}
/// A passer-by who has bought every dye there is.
pub(crate) fn passer4() -> Body {
    villager(1)
}
/// A passer-by who began this morning.
pub(crate) fn passer5() -> Body {
    villager(0)
}
