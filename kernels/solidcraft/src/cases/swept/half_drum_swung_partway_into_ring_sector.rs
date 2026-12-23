//! A ring sector, everything between 8 and 12 from the z axis with |z| ≤ 1 and polar angle from 0°
//! to 60°, notched by a half drum swung about the z axis from −140° to +30°: the half with y ≤ 0 of
//! the solid cylinder of radius 1 about the vertical line through (10, 0) from z = −0.5 to 0.5, its
//! flat face leading.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the ring sector less everything the
//! half drum passes through under the turn.
use super::drum_swung_partway_into_ring_sector::{START, STOP, ring_sector};
use crate::solids::*;

pub fn build() -> R<Body> {
    let drum = zcyl(10.0, 0.0, 1.0, -0.5, 0.5)?;
    let half = common(&drum, &block((8.0, -2.0, -1.0), (12.0, 0.0, 1.0))?)?;
    cut(&ring_sector()?, &swung(&half, START, STOP)?)
}
