//! A Reuleaux tetrahedron grown by 1.
use crate::shared::offset::grown;
use crate::shared::reuleaux::tetrahedron;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    grown(&tetrahedron()?, 1.)
}
