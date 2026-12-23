//! The solid a ring fills as it slides without turning along x by 15: the torus about the z axis
//! centred on the origin, the circle through its tube's centres of radius 6, its tube of radius 2.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the torus under the slide.
use crate::solids::*;

pub fn build() -> R<Body> {
    slid(&solidcraft_kernel::torus(Vec3::ZERO, 6.0, 2.0)?, v3(15.0, 0.0, 0.0))
}
