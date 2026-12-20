//! The block `length` × `width` × `height` from the origin, drilled through along z by `count`
//! holes of radius `radius` in a row along x, `pitch` apart, centred on the block's middle; then
//! the walls of the first `deleted` of them (lowest x) deleted, the top and the bottom closing over
//! their ends. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`edit/hole-deleted`).
//!
//! The holes are cut one after another, each by its own cylinder from a `height` below the block to
//! a `height` above it; then the kernel's `delete_faces_and_heal` deletes the walls, each found by
//! its point at mid-height on the side of +x.
use crate::params::param;
use crate::solids::boolean::cut;
use crate::solids::p;
use crate::solids::shell::face_at;
use crate::Refusal;
use brep_kernel::{delete_faces_and_heal, make_box_brep, make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (length, width, height) = (param("length", 20.0), param("width", 10.0), param("height", 10.0));
    let count = param("count", 1.0).round() as usize;
    let deleted = param("deleted", 1.0).round() as usize;
    let (radius, pitch) = (param("radius", 3.0), param("pitch", 8.0));
    let centre = |k: usize| length / 2.0 + (k as f64 - (count as f64 - 1.0) / 2.0) * pitch;
    let mut block = make_box_brep(p(0.0, 0.0, 0.0), length, width, height)?;
    for k in 0..count {
        let drill =
            make_cylinder_brep(p(centre(k), width / 2.0, -height), p(0.0, 0.0, 1.0), radius, 3.0 * height)?;
        block = cut(&block, &drill)?;
    }
    let walls = (0..deleted)
        .map(|k| face_at(&block, p(centre(k) + radius, width / 2.0, height / 2.0)))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(delete_faces_and_heal(&block, &walls)?)
}
