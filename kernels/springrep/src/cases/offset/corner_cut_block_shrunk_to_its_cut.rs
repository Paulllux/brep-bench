//! A block with a corner cut off aslant, shrunk until the cut closes to a point.
use crate::shared::offset::shrunk;
use crate::shared::stock::corner_cut;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    shrunk(&corner_cut([30., 20., 16.], 12.)?, 6.)
}
