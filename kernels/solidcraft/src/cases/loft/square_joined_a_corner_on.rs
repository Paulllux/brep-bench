//! The square of side 20 about the z axis at z = 0 lofted to the same square at z = 20, each corner
//! joined by a straight line to the next one round, from +x toward +y.
//!
//! On solidcore-ops, whose loft joins its sections' curves in the order they are given: the upper
//! square is drawn from the corner a quarter turn on. (solidcraft-kernel's `loft` pairs the corners
//! that line up, wherever each section starts, and makes the cube.)
use crate::bench::polygon;
use crate::Refusal;
use solidcore_ops::sweep::loft;
use solidcore_ops::Body;

pub fn build() -> Result<Body, Refusal> {
    let lower = [[10.0, -10.0, 0.0], [10.0, 10.0, 0.0], [-10.0, 10.0, 0.0], [-10.0, -10.0, 0.0]];
    let upper = [[10.0, 10.0, 20.0], [-10.0, 10.0, 20.0], [-10.0, -10.0, 20.0], [10.0, -10.0, 20.0]];
    Ok(loft(&[polygon(&lower), polygon(&upper)], 1, true)?)
}
