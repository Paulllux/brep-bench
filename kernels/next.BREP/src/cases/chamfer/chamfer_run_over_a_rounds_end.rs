//! The box from the origin to (30, 20, 12), its edge along x at y = 0, z = 12 rounded to 4; then
//! the rim of its end at x = 30 where it meets the top, the round and the front (one chain tangent
//! throughout) chamfered by 3/2, each of the rim's three edges selected by its middle.
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{fillet_edges, make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let block = make_box_brep(p(0.0, 0.0, 0.0), 30.0, 20.0, 12.0)?;
    let rounded = fillet_edges(&block, &[p(15.0, 0.0, 12.0)], None, 4.0, false, None)?;
    // the quarter circle's middle, at 45° about the round's axis
    let h = 4.0 - 4.0 * std::f64::consts::FRAC_1_SQRT_2;
    let rim = [p(30.0, 12.0, 12.0), p(30.0, h, 12.0 - h), p(30.0, 0.0, 4.0)];
    Ok(fillet_edges(&rounded, &rim, None, 1.5, true, None)?)
}
