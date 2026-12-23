//! A ring, everything between 3 and 8 from the z axis with |z| ≤ 2.5, with a channel cut inside it
//! by a drum turned 100° about the z axis: the solid cylinder of radius 1 and length 3 whose middle
//! is (5, 1.2, 0) and whose axis runs along (sin 25°, 0, cos 25°).
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: the drum's
//! axis is skew to the turn's, and a cylinder so turned touches its sweep along curves that are
//! none of its lines or circles. What it lacks computed here would be geometry made outside the
//! kernel.
use crate::solids::*;

pub fn build() -> R<Body> {
    let ring = revolve_z(rect(3.0, -2.5, 8.0, 2.5), 360.0)?;
    let (s25, c25) = 25f64.to_radians().sin_cos();
    let along = v3(s25, 0.0, c25);
    let drum = solidcraft_kernel::cylinder(v3(5.0, 1.2, 0.0) - along * 1.5, along, 1.0, 3.0)?;
    cut(&ring, &swung(&drum, 0.0, 100.0)?)
}
