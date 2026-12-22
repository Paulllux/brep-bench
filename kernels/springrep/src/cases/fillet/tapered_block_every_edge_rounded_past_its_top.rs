//! A tapered block with every edge rounded past its top.
use crate::shared::stock::{drafted, every_edge};
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    every_edge(&drafted([12., 8.], 0., 20., 15., false)?, 4.)
}
