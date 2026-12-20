//! Round AB, BC and CA, the boundary of the face opposite D.
use crate::{solids::meissner::rounded, Refusal};
use brep_kernel::BrepSolid;

pub fn build() -> Result<BrepSolid, Refusal> {
    rounded([[0, 1, 2, 3], [1, 2, 0, 3], [2, 0, 1, 3]])
}
