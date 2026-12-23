//! A ring sector, everything between 8 and 12 from the z axis with |z| ≤ 1 and polar angle from 0°
//! to 60°, notched by a ball on a stem swung about the z axis from −140° to +30°: the ball of
//! radius 0.8 about (10, 0, 0) united with the cylinder of radius 0.4 running 3 from there along
//! (0, sin 20°, cos 20°).
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: the stem's
//! axis is skew to the turn's, and a cylinder so turned touches its sweep along curves that are
//! none of its lines or circles. What it lacks computed here would be geometry made outside the
//! kernel.
use super::drum_swung_partway_into_ring_sector::{START, STOP, ring_sector};
use crate::solids::*;

pub fn build() -> R<Body> {
    let (s20, c20) = 20f64.to_radians().sin_cos();
    let centre = v3(10.0, 0.0, 0.0);
    let ball = solidcraft_kernel::sphere(centre, 0.8)?;
    let stem = solidcraft_kernel::cylinder(centre, v3(0.0, s20, c20), 0.4, 3.0)?;
    cut(&ring_sector()?, &swung(&union(&ball, &stem)?, START, STOP)?)
}
