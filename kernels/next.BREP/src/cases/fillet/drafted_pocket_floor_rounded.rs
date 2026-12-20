//! The block from (−30, −25, 0) to (30, 25, 20) less a pocket whose floor, at z = 8, is the
//! rectangle from (−15, −10) to (15, 10) with its corners rounded to 5, its walls leaning 5° out as
//! they rise to the top; the rim of its floor, four straight edges and four arcs, one tangent chain,
//! rounded to 2, each edge selected by its middle.
use super::drafted_boss_root_rounded::{pocket, rim};
use crate::Refusal;
use brep_kernel::{fillet_edges, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    Ok(fillet_edges(&pocket()?, &rim(8.0, 0.0), None, 2.0, false, None)?)
}
