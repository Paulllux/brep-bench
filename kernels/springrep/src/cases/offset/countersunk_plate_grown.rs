//! A plate with a countersunk hole, grown by 1.
use crate::shared::offset::grown;
use crate::shared::stock::countersunk;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    grown(&countersunk()?, 1.)
}
