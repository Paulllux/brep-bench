//! A ring sector, everything between 8 and 12 from the z axis with |z| ≤ 1 and polar angle from 0°
//! to 60°, notched by a bar, the box 10 ≤ x ≤ 11, |y| ≤ 0.5, |z| ≤ 0.6, swung about the z axis from
//! −140° to +30°.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the ring sector less everything the
//! bar passes through under the turn.
use super::drum_swung_partway_into_ring_sector::{START, STOP, ring_sector};
use crate::solids::*;

pub fn build() -> R<Body> {
    let bar = block((10.0, -0.5, -0.6), (11.0, 0.5, 0.6))?;
    cut(&ring_sector()?, &swung(&bar, START, STOP)?)
}
