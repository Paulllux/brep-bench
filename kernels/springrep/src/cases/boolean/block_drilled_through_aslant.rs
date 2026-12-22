//! A block drilled through aslant.
use crate::params::param;
use crate::shared::stock::drilled_block;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let length = param("length", 10.0);
    let width = param("width", 10.0);
    let height = param("height", 10.0);
    let tilt = param("tilt", 0.0);
    let turn = param("turn", 0.0);
    let radius = param("radius", 3.0);
    let x = param("x", 5.0);
    let y = param("y", 5.0);
    let drilled = drilled_block([length, width, height], [x, y], radius, tilt, turn)?;
    Ok(drilled)
}
