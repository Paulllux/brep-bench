//! The box from the origin to (40, 20, 12), its end at x = 40 cut aslant by the plane
//! x = 40 − y tan 20° − z tan 15°; the edge along x where its front y = 0 meets its top z = 12
//! rounded to 3, selected by its middle, the round running out on the slanted end.
//!
//! The slanted block is built here for its sibling, the edge chamfered.
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{fillet_edges, make_box_brep, split_solid_by_plane, BrepSolid};

/// The box with its end cut aslant: the part on the box's side of the plane.
pub fn slanted() -> Result<BrepSolid, Refusal> {
    let (tg, tb) = (20f64.to_radians().tan(), 15f64.to_radians().tan());
    let block = make_box_brep(p(0.0, 0.0, 0.0), 40.0, 20.0, 12.0)?;
    let (kept, _end) = split_solid_by_plane(&block, p(40.0, 0.0, 0.0), p(1.0, tg, tb))?;
    Ok(kept)
}

pub fn build() -> Result<BrepSolid, Refusal> {
    Ok(fillet_edges(&slanted()?, &[p(15.0, 0.0, 12.0)], None, 3.0, false, None)?)
}
