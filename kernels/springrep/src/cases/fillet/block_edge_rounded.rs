//! A block with one edge rounded, up to a whole face.
use crate::params::param;
use crate::shared::boolean::between;
use crate::shared::e;
use springrep::blend::fillet;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let length = param("length", 10.0);
    let width = param("width", 10.0);
    let height = param("height", 10.0);
    let round = param("round", 2.0);
    let b = between([0.; 3], [length, width, height], "box")?;
    fillet(&b, &[("box.u_max", "box.v_max")], round, "round").map_err(e)
}
