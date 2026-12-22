//! A cylinder with its top rim rounded, up to a dome.
use crate::params::param;
use crate::shared::{at, e};
use springrep::blend::fillet;
use springrep::primitive::cylinder;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let radius = param("radius", 5.0);
    let height = param("height", 10.0);
    let round = param("round", 1.0);
    let b = cylinder(&at([0.; 3]), radius, height, "cyl").map_err(e)?;
    fillet(&b, &[("cyl.end", "cyl.side")], round, "round").map_err(e)
}
