//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, grooved by a wheel of two
//! overlapping beads on one axis along y slid 40 along z past it: the first bead's centre at (11.5,
//! 0, −9), ring 6 and tube 2; the second's at (11.5, 1.5, −9), ring 6 and tube 1.5.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the rod less everything each bead
//! passes through under the slide, which is what their union does. (Asked to slide the two united,
//! the kernel fails.)
use super::torus_slid_through_rod::bead;
use crate::solids::*;

pub fn build() -> R<Body> {
    let mut rod = zcyl(0.0, 0.0, 5.0, 0.0, 20.0)?;
    for (y, tube) in [(0.0, 2.0), (1.5, 1.5)] {
        rod = cut(&rod, &slid(&bead(y, tube)?, v3(0.0, 0.0, 40.0))?)?;
    }
    Ok(rod)
}
