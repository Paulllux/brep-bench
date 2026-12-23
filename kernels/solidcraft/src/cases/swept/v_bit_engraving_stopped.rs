//! A block, the box from (0, −10, −10) to (30, 10, 0), with a line engraved into its top by a V
//! bit: the solid cone about the vertical line through (5, 0), its point at (5, 0, −2), opening
//! upward at 90° to a flat top of radius 5 at z = 3, slid without turning along x by 15.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the block less everything the bit,
//! its half section revolved, passes through under the slide.
use crate::solids::*;

pub fn build() -> R<Body> {
    let stock = block((0.0, -10.0, -10.0), (30.0, 10.0, 0.0))?;
    let bit = revolve_upright(5.0, polygon(&[(5.0, -2.0), (10.0, 3.0), (5.0, 3.0)]))?;
    cut(&stock, &slid(&bit, v3(15.0, 0.0, 0.0))?)
}
