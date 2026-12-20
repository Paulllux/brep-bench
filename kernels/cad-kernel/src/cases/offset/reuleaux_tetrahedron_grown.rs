//! The Reuleaux tetrahedron of side 10 (the common part of four balls of radius 10 centred on the
//! corners of a regular tetrahedron of side 10) grown by 1.
use crate::meissner::reuleaux_grown;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    reuleaux_grown(1.)
}
