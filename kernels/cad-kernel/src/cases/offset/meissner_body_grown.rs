//! The Meissner body of `boolean/meissner-body-round-a-corner` (the Reuleaux tetrahedron of side 10
//! with the three edges at the corner (0, 0, 0) rounded by lemons) grown by 1.
use crate::meissner::meissner_grown;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    meissner_grown(&[[0, 1], [0, 2], [0, 3]], 1.)
}
