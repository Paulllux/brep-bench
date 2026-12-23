//! A ring sector, everything between 8 and 12 from the z axis with |z| ≤ 1 and polar angle from 0°
//! to 60°, notched by a drum, the solid cylinder of radius 1 about the vertical line through (10,
//! 0) from z = −0.5 to 0.5, swung about the z axis from −140° to +30°.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the ring sector less everything the
//! drum passes through under the turn.
use crate::solids::*;

/// The block the swung tools notch: the rectangle 8 ≤ x ≤ 12, |z| ≤ 1 revolved from 0° to 60°.
pub fn ring_sector() -> R<Body> {
    revolve_z(rect(8.0, -1.0, 12.0, 1.0), 60.0)
}

/// Where the swung tools start and stop, in degrees about the z axis.
pub const START: f64 = -140.0;
pub const STOP: f64 = 30.0;

/// `body` turned by `degrees` about the z axis, right-handed.
pub fn turned(body: &Body, degrees: f64) -> R<Body> {
    solidcraft_kernel::transform(body, Vec3::ZERO, Vec3::ZERO, Vec3::Z, degrees.to_radians())
}

pub fn build() -> R<Body> {
    let drum = zcyl(10.0, 0.0, 1.0, -0.5, 0.5)?;
    cut(&ring_sector()?, &swung(&drum, START, STOP)?)
}
