//! A plate, the box from (0, −5, 0) to (20, 5, 4), with a hole bored through it by a drill: the
//! solid of revolution about the vertical line through (10, 0) of a cylinder of radius 2 from z = 6
//! + 2/tan 59° up to z = 14 ended below in a cone of 118° whose point is (10, 0, 6), slid without
//! turning straight down along its axis by 20.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the plate less everything the drill,
//! its half section revolved, passes through under the slide.
use crate::solids::*;

pub fn build() -> R<Body> {
    let plate = block((0.0, -5.0, 0.0), (20.0, 5.0, 4.0))?;
    // the rim where the cone, each side 59° from the axis, reaches the cylinder's radius 2
    let rim = 6.0 + 2.0 / 59f64.to_radians().tan();
    let drill = revolve_upright(10.0, polygon(&[(10.0, 6.0), (12.0, rim), (12.0, 14.0), (10.0, 14.0)]))?;
    cut(&plate, &slid(&drill, v3(0.0, 0.0, -20.0))?)
}
