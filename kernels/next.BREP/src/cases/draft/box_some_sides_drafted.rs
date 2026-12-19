//! The box from the origin to (`length`, `width`, `height`), the first `count` of its sides, in the
//! order front (y = 0), right (x = `length`), back (y = `width`), left (x = 0), drafted for the pull
//! direction +z about the neutral plane z = `neutral`, each turned until it makes `slope` degrees
//! with the floor inside the solid: a draft angle of 90 − `slope`. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's where not given (`draft/box-four-sides`).
use crate::params::param;
use crate::solids::draft::faces_at;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{draft_faces, make_box_brep, BrepSolid, Vec3};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (length, width, height) = (param("length", 20.0), param("width", 12.0), param("height", 10.0));
    let count = param("count", 4.0).round() as usize;
    let (neutral, slope) = (param("neutral", 0.0), param("slope", 85.0));
    let solid = make_box_brep(p(0.0, 0.0, 0.0), length, width, height)?;
    // Each side by a point in its middle, in the case's order.
    let (x, y, z) = (length / 2.0, width / 2.0, height / 2.0);
    let middles: Vec<Vec3> = [p(x, 0.0, z), p(length, y, z), p(x, width, z), p(0.0, y, z)]
        .into_iter()
        .take(count)
        .collect();
    let sides = faces_at(&solid, &middles)?;
    let draft = (90.0 - slope).to_radians();
    Ok(draft_faces(&solid, &sides, p(0.0, 0.0, 1.0), p(0.0, 0.0, neutral), draft)?)
}
