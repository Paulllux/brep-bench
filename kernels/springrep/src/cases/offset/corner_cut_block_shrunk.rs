//! A block with a corner cut off aslant, shrunk by 3.
use crate::shared::offset::shrunk;
use crate::shared::stock::corner_cut;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    shrunk(&corner_cut([30., 20., 12.], 12.)?, 3.)
}
