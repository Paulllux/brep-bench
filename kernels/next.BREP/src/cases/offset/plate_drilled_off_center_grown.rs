//! The plate `length` × `width` × `thickness` from (−length/2, −width/2, 0), with a hole of radius
//! `radius` drilled through it along z about the line through (`x`, `y`, 0), grown by `growth` to
//! its parallel body. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`offset/drilled-plate-grown`).
//!
//! The hole is cut by a cylinder running a thickness past both faces of the plate.
use crate::params::param;
use crate::solids::offset::{parallel, subtract};
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_box_brep, make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (length, width, thickness) = (param("length", 20.0), param("width", 20.0), param("thickness", 4.0));
    let radius = param("radius", 3.0);
    let (x, y) = (param("x", 0.0), param("y", 0.0));
    let growth = param("growth", 1.0);
    let plate = make_box_brep(p(-length / 2.0, -width / 2.0, 0.0), length, width, thickness)?;
    let drill = make_cylinder_brep(p(x, y, -thickness), p(0.0, 0.0, 1.0), radius, 3.0 * thickness)?;
    let drilled = subtract(&plate, &drill)?;
    Ok(parallel(&drilled, growth)?)
}
