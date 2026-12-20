//! A cylinder of radius `radius` on the z axis, from z = 0 to z = `height`, the circular edge around
//! its top face rounded to radius `round`. Its numbers from `BREP_BENCH_PARAMS`, the public
//! instance's where not given (`fillet/cylinder-rim`). The edge is selected by a point on it off
//! the seam.
use crate::params::param;
use crate::solids::fillet::on_circle;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{fillet_edges, make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (radius, height, round) = (param("radius", 5.0), param("height", 10.0), param("round", 1.0));
    let cylinder = make_cylinder_brep(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), radius, height)?;
    Ok(fillet_edges(&cylinder, &[on_circle(radius, height, 1.0)], None, round, false, None)?)
}
