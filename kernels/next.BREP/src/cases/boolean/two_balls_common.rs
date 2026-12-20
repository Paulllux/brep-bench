//! Balls of radius `radius` about the origin and `other` about (`x`, `y`, `z`): the solid common to
//! both. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`boolean/unequal-lens-aslant`).
use crate::params::param;
use crate::solids::boolean::common;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_sphere_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (radius, other) = (param("radius", 5.511), param("other", 3.317));
    let center = p(param("x", 4.231), param("y", 3.467), param("z", 2.653));
    let first = make_sphere_brep(p(0.0, 0.0, 0.0), radius, p(0.0, 0.0, 1.0))?;
    let second = make_sphere_brep(center, other, p(0.0, 0.0, 1.0))?;
    Ok(common(&first, &second)?)
}
