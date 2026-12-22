//! A tapered block shrunk until its top closes to a ridge.
use crate::shared::offset::shrunk;
use crate::shared::stock::drafted;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    shrunk(&drafted([12., 8.], 0., 20., 15., false)?, 4.0)
}
