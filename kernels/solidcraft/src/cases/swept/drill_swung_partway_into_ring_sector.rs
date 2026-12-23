//! A ring sector, everything between 8 and 12 from the z axis with |z| ≤ 1 and polar angle from 0°
//! to 60°, notched by a drill swung about the z axis from −140° to +30°: about the vertical line
//! through (10, 0), a cylinder of radius 1 up to z = 3, ended below in a cone of 118° whose point
//! is (10, 0, −0.8).
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the ring sector less everything the
//! drill, its half section revolved, passes through under the turn.
use super::drum_swung_partway_into_ring_sector::{START, STOP, ring_sector};
use crate::solids::*;

pub fn build() -> R<Body> {
    // the rim where the cone, each side 59° from the axis, reaches the cylinder's radius 1
    let rim = -0.8 + 1.0 / 59f64.to_radians().tan();
    let drill = revolve_upright(10.0, polygon(&[(10.0, -0.8), (11.0, rim), (11.0, 3.0), (10.0, 3.0)]))?;
    cut(&ring_sector()?, &swung(&drill, START, STOP)?)
}
