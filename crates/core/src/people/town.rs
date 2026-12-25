//! The people of Threshold.

use crate::body::*;
use crate::cast::*;

/// The binder: old, a lens over one eye, fingers full of glue.
pub(crate) fn oona() -> Body {
    villager(2)
}
/// The smith: a huge woman with a very small hammer.
pub(crate) fn joss() -> Body {
    villager(3)
}
/// Mother Quince, who keeps the inn and remembers every bed.
pub(crate) fn quince() -> Body {
    villager(1)
}
/// Corporal Pym, who keeps the notice board and counts things.
pub(crate) fn pym() -> Body {
    villager(0)
}
