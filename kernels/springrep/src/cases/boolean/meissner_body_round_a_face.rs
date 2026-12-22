//! A Meissner body: the Reuleaux tetrahedron with the three edges of a face rounded.
use crate::shared::reuleaux::meissner;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    meissner(&[(0, 1), (1, 2), (2, 0)])
}
