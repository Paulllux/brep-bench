//! `swept/ball-screwed-round-a-tight-helix` turned rigidly about the origin so that the helix's
//! axis is w = (1, 2, 2)/3: the ball of radius 2 about 1.5u, u = (2, −2, 1)/3, screwed two turns
//! about the line through the origin along w, right-handed and rising 3 a turn.
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: as in that
//! case, it does not certify a ball's leading face clear of itself along a screw, and here, the
//! helix turning tighter than the ball, it is not. What it lacks computed here would be geometry
//! made outside the kernel.
use crate::solids::*;

pub fn build() -> R<Body> {
    let u = v3(2.0, -2.0, 1.0) * (1.0 / 3.0);
    let w = v3(1.0, 2.0, 2.0) * (1.0 / 3.0);
    let ball = solidcraft_kernel::sphere(u * 1.5, 2.0)?;
    let screw = SolidMotion::Screw { point: Vec3::ZERO, axis: w, angle: 2.0 * std::f64::consts::TAU, rise: 6.0 };
    solidcraft_kernel::swept_volume(&ball, &screw)
}
