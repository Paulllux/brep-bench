//! A block `length` × `width` × `height` between the origin and (`length`, `width`, `height`), the
//! edge where its faces x = `length` and y = `width` meet rounded to radius `round`. Its numbers
//! from `BREP_BENCH_PARAMS`, the public instance's where not given (`fillet/box-one-edge`). The
//! edge is selected by its middle.
use crate::params::param;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{fillet_edges, make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (length, width, height) = (param("length", 10.0), param("width", 10.0), param("height", 10.0));
    let round = param("round", 2.0);
    let block = make_box_brep(p(0.0, 0.0, 0.0), length, width, height)?;
    Ok(fillet_edges(&block, &[p(length, width, height / 2.0)], None, round, false, None)?)
}
