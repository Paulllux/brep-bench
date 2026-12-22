//! A drafted block shrunk by a half.
use crate::shared::offset::shrunk;
use crate::shared::stock::drafted;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    shrunk(&drafted([20., 15.], 0., 20., 3., false)?, 0.5)
}
