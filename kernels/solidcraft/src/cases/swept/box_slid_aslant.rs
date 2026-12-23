//! The solid the box from the origin to (10, 6, 4) fills as it slides along (8, 5, 3) without
//! turning.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the box under the slide.
use crate::solids::*;

pub fn build() -> R<Body> {
    slid(&block((0.0, 0.0, 0.0), (10.0, 6.0, 4.0))?, v3(8.0, 5.0, 3.0))
}
