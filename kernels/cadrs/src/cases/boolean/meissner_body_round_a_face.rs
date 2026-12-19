//! A Meissner body of width 10: the Reuleaux tetrahedron on A, B, C, D (as in
//! `boolean/meissner-body-round-a-corner`), the three edges of its face ABC (AB, BC, CA) rounded,
//! each as that case rounds one.
use crate::shared::boolean::meissner;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    meissner(k, &[(0, 1), (1, 2), (2, 0)])
}
