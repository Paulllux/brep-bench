//! A block, the box from (0, −5, 0) to (20, 5, 10), with a slot cut across its top by an end mill,
//! the solid cylinder of radius 2 about the vertical line through (−5, 0) from z = 7 to z = 15,
//! slid without turning along x by 30.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the block less everything the mill
//! passes through under the slide.
use crate::solids::*;

pub fn build() -> R<Body> {
    let stock = block((0.0, -5.0, 0.0), (20.0, 5.0, 10.0))?;
    let mill = zcyl(-5.0, 0.0, 2.0, 7.0, 15.0)?;
    cut(&stock, &slid(&mill, v3(30.0, 0.0, 0.0))?)
}
