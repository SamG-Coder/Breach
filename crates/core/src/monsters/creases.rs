//! Creases: wolves folded out of paper. They lie flat as sheets until somebody walks by.

use crate::beast;
use crate::mesh::SkinMesh;

/// How many there are: two of the pack, and Dogear, who leads it.
pub const COUNT: usize = 3;

/// The mesh of one of them, on the joints of [`beast::Quad`].
pub fn crease(i: usize) -> SkinMesh {
    beast::wolf(i as u8)
}
