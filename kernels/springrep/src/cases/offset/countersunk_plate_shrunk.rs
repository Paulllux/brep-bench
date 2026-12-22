//! A plate with a countersunk hole, shrunk by 1.
use crate::shared::offset::shrunk;
use crate::shared::stock::countersunk;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    shrunk(&countersunk()?, 1.)
}
