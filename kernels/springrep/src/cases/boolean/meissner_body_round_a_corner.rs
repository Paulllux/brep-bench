//! A Meissner body: the Reuleaux tetrahedron with the three edges at a corner rounded.
use crate::shared::reuleaux::meissner;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    meissner(&[(0, 1), (0, 2), (0, 3)])
}
