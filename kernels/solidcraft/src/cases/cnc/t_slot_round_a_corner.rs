//! The plate from (0, 0, −20) to (100, 80, 0) less all that an upright T-slot mill passes through, a
//! head of radius 8 and 5 high under a neck of radius 4 up to 30, its tip run from (−15, 50, −12)
//! along +x to (60, 50, −12) and on along −y to (60, −15, −12).
//!
//! On solidcore-ops, whose `swept_volume_along` is the kernel's sweep of a solid along a tool path.
use crate::bench::{cut, fuse, translated};
use crate::Refusal;
use solidcore_ops::swept_volume::{swept_volume_along, PathPiece};
use solidcore_ops::{make_box, make_cylinder, Body};

pub fn build() -> Result<Body, Refusal> {
    let plate = make_box([0.0, 0.0, -20.0], [100.0, 80.0, 20.0])?;
    let mill = fuse(make_cylinder([0.0; 3], 8.0, 5.0)?, make_cylinder([0.0, 0.0, 5.0], 4.0, 25.0)?)?;
    let mill = translated(mill, [-15.0, 50.0, -12.0])?;
    let path = [PathPiece::Line { by: [75.0, 0.0, 0.0] }, PathPiece::Line { by: [0.0, -65.0, 0.0] }];
    cut(plate, swept_volume_along(&mill, &path)?)
}
