//! The cylinder of radius 20 about the z axis from z = 0 to z = 30, cut flat at x = −12 and kept where
//! x ≥ −12, hollowed from its open top to a round wall 3 thick, a back 4 and a floor 5.
//!
//! The kernel's shell takes one thickness for every wall, so the cavity is the outside itself with
//! its faces moved by the kernel's face offset, the round one in by 3, the back by 4 and the floor by
//! 5, and its top out past the opening, cut from it.
use crate::solids::*;
use solidcraft_kernel::offset_faces;

pub fn build() -> R<Body> {
    let outside = common(&zcyl(0.0, 0.0, 20.0, 0.0, 30.0)?, &block((-12.0, -25.0, -5.0), (25.0, 25.0, 35.0))?)?;
    // the round face by a point clear of a seam at any quarter turn
    let round = v3(20.0 * 0.6, 20.0 * 0.8, 15.0);
    let mut cavity = offset_faces(&outside, &[round], -3.0)?;
    cavity = offset_faces(&cavity, &[v3(-12.0, 0.0, 15.0)], -4.0)?;
    cavity = offset_faces(&cavity, &[v3(1.0, 2.0, 0.0)], -5.0)?;
    cavity = offset_faces(&cavity, &[v3(1.0, 2.0, 30.0)], 5.0)?;
    cut(&outside, &cavity)
}
