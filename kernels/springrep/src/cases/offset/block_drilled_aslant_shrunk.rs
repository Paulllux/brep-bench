//! A block drilled through aslant, shrunk.
use crate::shared::offset::shrunk;
use crate::shared::stock::drilled_block;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    shrunk(
        &drilled_block([40., 30., 20.], [20., 15.], 4., 30., 0.)?,
        1.5,
    )
}
