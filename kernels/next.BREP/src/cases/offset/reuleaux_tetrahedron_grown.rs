use crate::{cases::boolean::reuleaux_tetrahedron, solids::offset::parallel, Refusal};
use brep_kernel::BrepSolid;

pub fn build() -> Result<BrepSolid, Refusal> {
    Ok(parallel(&reuleaux_tetrahedron::build()?, 1.0)?)
}
