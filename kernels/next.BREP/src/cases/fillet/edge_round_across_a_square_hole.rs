//! A block from the origin to (40, 30, 20) with a square hole right through it along z, from (16, 2) to
//! (24, 10); then the edge where its front, y = 0, meets its top rounded to radius 6, the round running
//! on across the hole's mouth.
use crate::solids::boolean::cut;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{fillet_edges, make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let block = make_box_brep(p(0.0, 0.0, 0.0), 40.0, 30.0, 20.0)?;
    let holed = cut(&block, &make_box_brep(p(16.0, 2.0, -1.0), 8.0, 8.0, 22.0)?)?;
    Ok(fillet_edges(&holed, &[p(20.0, 0.0, 20.0)], None, 6.0, false, None)?)
}
