//! Three level rectangles about the z axis, 40 × 40 at z = 0, 30 × 22 at z = 12 and 44 × 42 at z = 36,
//! with round holes of radius 10, 5 and 12, joined by a ruled loft.
//!
//! On solidcore-ops, whose loft at degree 1 is ruled from each section to the next: the loft of the
//! rectangles less the loft of the circles. (solidcraft-kernel's `loft_regions` takes sections with
//! holes, but runs smoothly through more than two.)
use crate::bench::{circle, cut, polygon};
use crate::Refusal;
use solidcore_ops::sweep::loft;
use solidcore_ops::Body;

pub fn build() -> Result<Body, Refusal> {
    // each section's height, half sides and hole's radius
    let sections = [(0.0, 20.0, 20.0, 10.0), (12.0, 15.0, 11.0, 5.0), (36.0, 22.0, 21.0, 12.0)];
    let rectangles = sections.map(|(z, a, b, _)| polygon(&[[-a, -b, z], [a, -b, z], [a, b, z], [-a, b, z]]));
    let circles = sections.map(|(z, _, _, r)| vec![circle([0.0, 0.0, z], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], r)]);
    cut(loft(&rectangles, 1, true)?, loft(&circles, 1, true)?)
}
