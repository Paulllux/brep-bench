//! The solid a rounded block fills as it slides along (8, 5, 3) without turning: everything within
//! 1 of the box from (1, 1, 1) to (9, 5, 3).
//!
//! The rounded block is the kernel's offset of the box by 1, its convex edges rounded
//! (`offset_solid`), and what it passes through the kernel's sweep of a solid (`swept_volume`)
//! under the slide.
use crate::solids::*;

pub fn build() -> R<Body> {
    let block = block((1.0, 1.0, 1.0), (9.0, 5.0, 3.0))?;
    let rounded = solidcraft_kernel::offset_solid(&block, 1.0, true)?;
    slid(&rounded, v3(8.0, 5.0, 3.0))
}
