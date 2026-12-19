//! A Meissner body: the Reuleaux tetrahedron of side 10 with the three edges that bound the face
//! across from D (AB, BC and CA) rounded, each by its lemon within its wedge.
use crate::meissner::meissner;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    meissner(&[[0, 1], [1, 2], [2, 0]])
}
