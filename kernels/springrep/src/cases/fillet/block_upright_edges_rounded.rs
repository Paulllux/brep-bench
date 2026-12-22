//! A block with any number of its upright edges rounded.
use crate::params::param;
use crate::shared::boolean::between;
use crate::shared::e;
use crate::shared::stock::UPRIGHT;
use springrep::blend::fillet;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let length = param("length", 10.0);
    let width = param("width", 10.0);
    let height = param("height", 10.0);
    let count = param("count", 1.0) as usize;
    let round = param("round", 2.0);
    let b = between([0.; 3], [length, width, height], "box")?;
    fillet(&b, &UPRIGHT[..count], round, "round").map_err(e)
}
