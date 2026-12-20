//! Round AB, AC and AD, the three edges incident to A.
use crate::{
    solids::meissner::{rounded, CORNER},
    Refusal,
};
use brep_kernel::BrepSolid;

pub fn build() -> Result<BrepSolid, Refusal> {
    rounded(CORNER)
}
