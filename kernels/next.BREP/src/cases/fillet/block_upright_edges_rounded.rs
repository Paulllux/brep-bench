//! A block `length` × `width` × `height` between the origin and (`length`, `width`, `height`), the
//! first `count` of its upright edges, in the order (x, y) = (`length`, `width`), (0, `width`),
//! (0, 0), (`length`, 0), rounded to radius `round` in one fillet. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's where not given (`fillet/box-one-edge`). Each edge is
//! selected by its middle.
use crate::params::param;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{fillet_edges, make_box_brep, BrepSolid, Vec3};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (length, width, height) = (param("length", 10.0), param("width", 10.0), param("height", 10.0));
    let count = param("count", 1.0).round() as usize;
    let round = param("round", 2.0);
    let block = make_box_brep(p(0.0, 0.0, 0.0), length, width, height)?;
    let z = height / 2.0;
    let edges: Vec<Vec3> = [p(length, width, z), p(0.0, width, z), p(0.0, 0.0, z), p(length, 0.0, z)]
        .into_iter()
        .take(count)
        .collect();
    Ok(fillet_edges(&block, &edges, None, round, false, None)?)
}
