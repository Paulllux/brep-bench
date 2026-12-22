//! A plate from (−30, −25, 0) to (30, 25, 5), and on it a boss on the rectangle from (−15, −10) to
//! (15, 10) with its corners rounded to 5, 12 tall, its sides drafted 5° in as they rise; the rim of
//! its top, four straight edges and four arcs, one tangent chain, chamfered 3/2 on both faces, each
//! edge selected by its middle.
use crate::cases::fillet::drafted_boss_root_rounded::{boss, rim, top_inset};
use crate::Refusal;
use brep_kernel::{chamfer_edges_with_options, BrepSolid, ChamferOptions};

pub fn build() -> Result<BrepSolid, Refusal> {
    // 3/2 is the setback along each face, not the radius of the ball touching both: the drafted
    // sides meet the top at 95 degrees, where the two differ.
    Ok(chamfer_edges_with_options(&boss()?, &rim(17.0, top_inset()), None, 1.5, ChamferOptions::default(), None)?)
}
