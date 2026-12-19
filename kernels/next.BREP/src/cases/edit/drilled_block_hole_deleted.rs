//! The block `length` × `width` × `height` from the origin, drilled through from its top to its
//! bottom by a round hole of radius `radius` whose axis passes through (`x`, `y`, `height`/2) and
//! leans `tilt` degrees from z toward the direction `turn` degrees from +x toward +y; then the
//! hole's wall deleted, the top and the bottom closing over its two ends: the block. Its numbers
//! from `BREP_BENCH_PARAMS`, the public instance's where not given (`edit/hole-deleted`).
//!
//! The hole is `boolean/block-drilled-through-aslant`'s; then the kernel's `delete_faces_and_heal`
//! deletes the wall: every face of the drilled block that is not one of the block's planes.
use crate::params::param;
use crate::solids::boolean::{drilled_aslant, leaning};
use crate::Refusal;
use brep_kernel::{delete_faces_and_heal, AnalyticSurface, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (length, width, height) = (param("length", 20.0), param("width", 10.0), param("height", 10.0));
    let axis = leaning(param("tilt", 0.0), param("turn", 0.0));
    let (radius, x, y) = (param("radius", 3.0), param("x", 10.0), param("y", 5.0));
    let drilled = drilled_aslant((length, width, height), (x, y), axis, radius)?;
    let wall: Vec<u64> = drilled
        .shells
        .iter()
        .flat_map(|shell| &shell.faces)
        .filter(|face| !matches!(face.surface.analytic(), Some(AnalyticSurface::Plane { .. })))
        .map(|face| face.id)
        .collect();
    Ok(delete_faces_and_heal(&drilled, &wall)?)
}
