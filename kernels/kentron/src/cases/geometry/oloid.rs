//! The oloid: the convex hull of two circles of radius 10, one in the xy plane about the origin,
//! the other in the xz plane about (10, 0, 0).
use crate::Refusal;
use kentron::topology::{Model, Shape};

pub fn build(_m: &mut Model) -> Result<Shape, Refusal> {
    Err(Refusal::from(
        "kentron has no convex hull of curves or shapes and no developable surface between two \
         curves: its loft (ruled or smooth) joins points of matched parameter, not the hull's \
         rulings, so the oloid's surface cannot be made",
    ))
}
