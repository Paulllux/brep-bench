//! A block with a corner cut off aslant, every edge rounded past its cut.
use crate::shared::stock::{corner_cut, every_edge};
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    every_edge(&corner_cut([20., 14., 10.], 6.)?, 4.0)
}
