//! A plate from (−30, −25, 0) to (30, 25, 5), and on it a boss on the rectangle from (−15, −10) to
//! (15, 10) with its corners rounded to 5, 12 tall, its sides drafted 5° in as they rise; the rim of
//! its top, four straight edges and four arcs, one tangent chain, chamfered 3/2 on both faces, each
//! edge selected by its middle.
use crate::cases::fillet::drafted_boss_root_rounded::{boss, rim, top_inset};
use crate::Refusal;
use brep_kernel::{fillet_edges, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    Ok(fillet_edges(&boss()?, &rim(17.0, top_inset()), None, 1.5, true, None)?)
}
