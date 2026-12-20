//! A block `length` × `width` × `height` from the origin, drilled straight through from its top to
//! its bottom by a round hole of radius `radius` whose axis passes through (`x`, `y`, `height`/2)
//! and leans `tilt` degrees from z toward the direction `turn` degrees from +x toward +y. Its
//! numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`boolean/box-minus-through-cylinder`).
//!
//! The hole is cut by a cylinder about its axis that runs past both faces.
use crate::params::param;
use crate::solids::boolean::{drilled_aslant, leaning};
use crate::Refusal;
use brep_kernel::BrepSolid;

pub fn build() -> Result<BrepSolid, Refusal> {
    let (length, width, height) = (param("length", 10.0), param("width", 10.0), param("height", 10.0));
    let axis = leaning(param("tilt", 0.0), param("turn", 0.0));
    let (radius, x, y) = (param("radius", 3.0), param("x", 5.0), param("y", 5.0));
    drilled_aslant((length, width, height), (x, y), axis, radius)
}
