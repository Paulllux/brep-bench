//! The Reuleaux tetrahedron (four balls of radius 10 in common) grown outward by 1, its edges and
//! corners rounded: cadrs's offset (`Kernel::offset`, not sharp: the body grown by a ball).
use crate::shared::boolean::reuleaux;
use crate::shared::offset::grown;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let r = reuleaux(k)?;
    grown(k, r, 1.0)
}
