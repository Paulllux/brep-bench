//! Two tori of major radius 10 and minor radius 2 in the plane z = 0, their axes upright, centred
//! on the origin and on (6, 0, 0): the solid common to both. Both touch the planes z = ±2 along circles that
//! cross at (3, ±√91, ±2), where the two surfaces are tangent.
use crate::solids::boolean::common;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_torus_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let up = p(0.0, 0.0, 1.0);
    let first = make_torus_brep(p(0.0, 0.0, 0.0), up, 10.0, 2.0)?;
    let second = make_torus_brep(p(6.0, 0.0, 0.0), up, 10.0, 2.0)?;
    Ok(common(&first, &second)?)
}
