//! Two cylinders of radius `radius` and length `length` whose axes cross at the origin, the middle
//! of each, at `angle` degrees: the first along x, the second along (cos `angle`, sin `angle`, 0);
//! the solid common to both. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not
//! given (`boolean/steinmetz-common`).
use crate::params::param;
use crate::solids::boolean::common;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (radius, length) = (param("radius", 5.0), param("length", 30.0));
    let (s, c) = param("angle", 90.0).to_radians().sin_cos();
    let half = length / 2.0;
    let first = make_cylinder_brep(p(-half, 0.0, 0.0), p(1.0, 0.0, 0.0), radius, length)?;
    let second = make_cylinder_brep(p(-half * c, -half * s, 0.0), p(c, s, 0.0), radius, length)?;
    Ok(common(&first, &second)?)
}
