//! A shaft of radius 10 on the z axis from z = 0 to z = 30, flattened where y > 7 (a D-flat 3
//! deep), its end at z = 30 chamfered by 2 on both faces round its whole rim, the arc and the flat's
//! straight edge each selected by a point on it.
use crate::solids::boolean::common;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{fillet_edges, make_box_brep, make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let shaft = make_cylinder_brep(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 10.0, 30.0)?;
    let keep = make_box_brep(p(-20.0, -20.0, -1.0), 40.0, 27.0, 32.0)?;
    let d = common(&shaft, &keep)?;
    Ok(fillet_edges(&d, &[p(0.0, -10.0, 30.0), p(0.0, 7.0, 30.0)], None, 2.0, true, None)?)
}
