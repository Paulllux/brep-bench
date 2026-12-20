use crate::{
    solids::{meissner::corner_input, offset::parallel},
    Refusal,
};
use brep_kernel::BrepSolid;

pub fn build() -> Result<BrepSolid, Refusal> {
    Ok(parallel(&corner_input()?, 1.0)?)
}
