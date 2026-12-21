//! Two cylinders of radius `radius` and length `length` crossed at their middles at the origin,
//! the first along x, the second along (cos `angle`, sin `angle`, 0): their common part. Its
//! numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`boolean/steinmetz-common`).
use crate::params::param;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (radius, length) = (param("radius", 5.0), param("length", 30.0));
    let angle = param("angle", 90.0).to_radians();
    let u = v3(angle.cos(), angle.sin(), 0.0);
    let a = solidcraft_kernel::cylinder(Vec3::X * (-length / 2.0), Vec3::X, radius, length)?;
    let b = solidcraft_kernel::cylinder(u * (-length / 2.0), u, radius, length)?;
    common(&a, &b)
}
