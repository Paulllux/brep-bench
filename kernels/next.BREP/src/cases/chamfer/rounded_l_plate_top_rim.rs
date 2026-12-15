//! An L-shaped plate 12 thick, arms 60 and 40 long and 20 wide, all six corners of its outline rounded to
//! radius 5; the rim of its top, twelve edges each tangent to the next, chamfered by 2.
use crate::solids::outline::{deg, Chain};
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{extrude_profile_brep, fillet_edges, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    // anticlockwise round the L, each corner's round after the side that leads to it
    let mut c = Chain::new();
    c.line((5.0, 0.0), (55.0, 0.0))?
        .arc((55.0, 5.0), 5.0, deg(270.0), deg(360.0), true)?
        .line((60.0, 5.0), (60.0, 15.0))?
        .arc((55.0, 15.0), 5.0, deg(0.0), deg(90.0), true)?
        .line((55.0, 20.0), (25.0, 20.0))?
        .arc((25.0, 25.0), 5.0, deg(270.0), deg(180.0), false)?
        .line((20.0, 25.0), (20.0, 35.0))?
        .arc((15.0, 35.0), 5.0, deg(0.0), deg(90.0), true)?
        .line((15.0, 40.0), (5.0, 40.0))?
        .arc((5.0, 35.0), 5.0, deg(90.0), deg(180.0), true)?
        .line((0.0, 35.0), (0.0, 5.0))?
        .arc((5.0, 5.0), 5.0, deg(180.0), deg(270.0), true)?;
    let plate = extrude_profile_brep(&c.curves, p(0.0, 0.0, 1.0), 12.0)?;
    Ok(fillet_edges(&plate, &c.middles_at(12.0), None, 2.0, true, None)?)
}
