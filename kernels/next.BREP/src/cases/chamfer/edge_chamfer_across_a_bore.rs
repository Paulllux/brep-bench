//! A block from the origin to (40, 30, 20) bored right through along z by a hole of radius 4 about the
//! vertical line through (20, 6); then the edge where its front, y = 0, meets its top chamfered by 5 on
//! both faces, the chamfer running on across the bore's mouth.
use crate::solids::boolean::cut;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{fillet_edges, make_box_brep, make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let block = make_box_brep(p(0.0, 0.0, 0.0), 40.0, 30.0, 20.0)?;
    let bore = make_cylinder_brep(p(20.0, 6.0, -1.0), p(0.0, 0.0, 1.0), 4.0, 22.0)?;
    let bored = cut(&block, &bore)?;
    // a right-angled edge: the chamfer's distance is its setback on both faces
    Ok(fillet_edges(&bored, &[p(20.0, 0.0, 20.0)], None, 5.0, true, None)?)
}
