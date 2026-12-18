//! A solid cylinder of radius 10 about the z axis from z = 0 to 10, and a solid cone on the line
//! x = −10, y = 0, a line of its wall: its base of radius 5 centred on the bottom rim at
//! (−10, 0, 0), its apex on the top rim at (−10, 0, 10). The solid common to both.
//! The cylinder is a circle on the Top plane extruded, its seam on the line x = 10, y = 0, away
//! from the cone; the cone a triangle on the Front plane revolved about its axis (how cadrs's
//! cone primitive is made, whose seam would be toward +y), so that its seam is on its side
//! toward +x, through (−5, 0, 0), as the case asks.
use crate::bench::common;
use crate::shared::singular::{cone_along_the_wall, wall_cylinder};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let drum = wall_cylinder(k)?;
    let spike = cone_along_the_wall(k)?;
    common(k, drum, spike)
}
