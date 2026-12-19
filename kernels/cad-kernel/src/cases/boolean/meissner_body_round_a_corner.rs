//! A Meissner body: the Reuleaux tetrahedron of side 10 with the three edges that meet at the
//! corner A = (0, 0, 0) (AB, AC and AD) rounded, each by its lemon within its wedge.
use crate::meissner::meissner;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    meissner(&[[0, 1], [0, 2], [0, 3]])
}
