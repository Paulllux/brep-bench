//! A block, the box from (−10, −10, −5) to (10, 10, 0), with a pocket cut by an end mill turned
//! 120° about the z axis, right-handed: the solid cylinder of radius 3 about the vertical line
//! through (1.5, 0) from z = −2 to 4, whose flat end the z axis passes through.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the block less everything the mill
//! passes through under the turn.
use crate::solids::*;

pub fn build() -> R<Body> {
    let block = block((-10.0, -10.0, -5.0), (10.0, 10.0, 0.0))?;
    let mill = zcyl(1.5, 0.0, 3.0, -2.0, 4.0)?;
    cut(&block, &swung(&mill, 0.0, 120.0)?)
}
