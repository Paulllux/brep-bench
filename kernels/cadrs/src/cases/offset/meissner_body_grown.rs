//! The Meissner body of `boolean/meissner-body-round-a-corner` grown outward by 1, its edges and
//! corners rounded: cadrs's offset (`Kernel::offset`, not sharp: the body grown by a ball).
use crate::shared::boolean::meissner;
use crate::shared::offset::grown;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let m = meissner(k, &[(0, 1), (0, 2), (0, 3)])?;
    grown(k, m, 1.0)
}
