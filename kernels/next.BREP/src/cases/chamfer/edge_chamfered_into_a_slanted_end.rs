//! The box from the origin to (40, 20, 12), its end at x = 40 cut aslant by the plane
//! x = 40 − y tan 20° − z tan 15°; the edge along x where its front y = 0 meets its top z = 12
//! chamfered 3 on both faces, selected by its middle.
use crate::cases::fillet::edge_rounded_into_a_slanted_end::slanted;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{fillet_edges, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    Ok(fillet_edges(&slanted()?, &[p(15.0, 0.0, 12.0)], None, 3.0, true, None)?)
}
