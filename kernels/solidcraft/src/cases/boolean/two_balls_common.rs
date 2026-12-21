//! A ball of radius `radius` about the origin and one of radius `other` about (`x`, `y`, `z`):
//! their common part. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`boolean/unequal-lens-aslant`).
use crate::params::param;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (radius, other) = (param("radius", 5.511), param("other", 3.317));
    let centre = v3(param("x", 4.231), param("y", 3.467), param("z", 2.653));
    let a = solidcraft_kernel::sphere(Vec3::ZERO, radius)?;
    let b = solidcraft_kernel::sphere(centre, other)?;
    common(&a, &b)
}
