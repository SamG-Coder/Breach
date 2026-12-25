//! Blots: drops of living ink. They hop like jelly and sulk like clerks.

use crate::beast;
use crate::mesh::SkinMesh;

/// Body and core of each kind: common, red, gold. The numbers follow on those of [`beast::GELS`].
pub const INKS: [(u32, u32); 3] = [(0x23283c, 0x5f7dff), (0xb3261e, 0xff7a52), (0xffcf3a, 0xd98a12)];

/// The mesh of one of them, on the joints of [`beast::Jelly`].
pub fn blot(i: usize) -> SkinMesh {
    beast::slime(INKS[i].0, INKS[i].1)
}
