//! A block, the box from (−8, −8, −8) to (8, 8, 0), with a hole bored into its top by a ring slid
//! without turning straight down by 8: the torus about (0, 0, 4), its axis leaning 35° from upright
//! toward +x, the circle through its tube's centres of radius 3, its tube of radius 1.
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: it takes a
//! torus slid along its axis or square to it, whose silhouettes are circles and lines; slid aslant,
//! its outlines are the curves where its normal is level, none of its circles. What it lacks
//! computed here would be geometry made outside the kernel.
use crate::solids::*;

pub fn build() -> R<Body> {
    pushed_in(35.0)
}

/// The block bored by the ring leaning `lean` degrees.
pub fn pushed_in(lean: f64) -> R<Body> {
    let stock = block((-8.0, -8.0, -8.0), (8.0, 8.0, 0.0))?;
    let centre = v3(0.0, 0.0, 4.0);
    // the kernel's torus stands about the vertical; a turn about +y leans its axis toward +x
    let upright = solidcraft_kernel::torus(centre, 3.0, 1.0)?;
    let ring = solidcraft_kernel::transform(&upright, Vec3::ZERO, centre, Vec3::Y, lean.to_radians())?;
    cut(&stock, &slid(&ring, v3(0.0, 0.0, -8.0))?)
}
