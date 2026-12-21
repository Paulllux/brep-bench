//! A block `length` × `width` × `height` from the origin, drilled right through along z by `count`
//! holes of radius `radius` in a row along x, `pitch` apart, centered on the block's middle, each
//! its own cut; then the walls of the first `deleted` holes, those of lowest x, deleted, the top
//! and the bottom closing over them. Its numbers from `BREP_BENCH_PARAMS`, the public instance's
//! where not given (`edit/hole-deleted`).
use crate::params::param;
use crate::shared::edit::faces_nearest;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (length, width, height) = (param("length", 20.0), param("width", 10.0), param("height", 10.0));
    let (count, deleted) = (param("count", 1.0).round() as usize, param("deleted", 1.0).round() as usize);
    let (radius, pitch) = (param("radius", 3.0), param("pitch", 8.0));
    let at = |k: usize| length / 2.0 + (k as f64 - (count as f64 - 1.0) / 2.0) * pitch;
    let mut drilled = block((0.0, 0.0, 0.0), (length, width, height))?;
    for k in 0..count {
        drilled = cut(&drilled, &zcyl(at(k), width / 2.0, radius, -1.0, height + 1.0)?)?;
    }
    // each deleted hole's wall, by a point on it at mid-height
    let walls: Vec<Vec3> = (0..deleted).map(|k| v3(at(k), width / 2.0 + radius, height / 2.0)).collect();
    solidcraft_kernel::delete_faces(&drilled, &faces_nearest(&drilled, &walls)?)
}
