//! A block with every edge rounded, shrunk to its rounds and past them.
use crate::params::param;
use crate::shared::boolean::between;
use crate::shared::offset::shrunk;
use crate::shared::stock::every_edge;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let length = param("length", 10.0);
    let width = param("width", 8.0);
    let height = param("height", 6.0);
    let round = param("round", 1.0);
    let shrink = param("shrink", 2.0);
    let b = between([0.; 3], [length, width, height], "box")?;
    let stock = if round == 0. {
        b
    } else {
        every_edge(&b, round)?
    };
    shrunk(&stock, shrink)
}
