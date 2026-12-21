//! A cylinder of radius `radius` on the z axis from z = 0 to `height`, its top rim rounded to
//! `round`. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`fillet/cylinder-rim`).
use crate::params::param;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (radius, height, round) = (param("radius", 5.0), param("height", 10.0), param("round", 1.0));
    let c = zcyl(0.0, 0.0, radius, 0.0, height)?;
    solidcraft_kernel::fillet(&c, &[v3(0.0, radius, height)], round)
}
