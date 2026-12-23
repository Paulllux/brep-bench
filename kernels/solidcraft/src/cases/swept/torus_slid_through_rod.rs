//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, grooved by a torus slid
//! along z past it: its axis parallel to y, the circle through its tube's centres of radius 6, its
//! tube of radius 2, its centre slid from (11.5, 0, −9) to (11.5, 0, 29).
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the rod less everything the torus
//! passes through under the slide.
use crate::solids::*;

/// The torus whose axis runs along y through (11.5, `y`, −9): the circle through its tube's
/// centres of radius 6, its tube of radius `tube`.
pub fn bead(y: f64, tube: f64) -> R<Body> {
    // the kernel's torus stands about the z axis; a quarter turn about x lays that axis along y
    let upright = solidcraft_kernel::torus(Vec3::ZERO, 6.0, tube)?;
    let quarter = std::f64::consts::FRAC_PI_2;
    solidcraft_kernel::transform(&upright, v3(11.5, y, -9.0), Vec3::ZERO, Vec3::X, quarter)
}

pub fn build() -> R<Body> {
    let rod = zcyl(0.0, 0.0, 5.0, 0.0, 20.0)?;
    cut(&rod, &slid(&bead(0.0, 2.0)?, v3(0.0, 0.0, 38.0))?)
}
