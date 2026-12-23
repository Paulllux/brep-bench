//! A ring sector, everything between 8 and 12 from the z axis with |z| ≤ 1 and polar angle from 0°
//! to 60°, cut by a bar leaning out 20° in the plane y = 0, its inner side facing the z axis
//! squarely, turned about the z axis from −140° to +140°. The bar is everything from the plane
//! through (10, 0, 0) square to (cos 20°, 0, −sin 20°) to 3 beyond it along that direction, within
//! 2 of the plane y = 0 and within 3 of the plane through (10, 0, 0) square to (sin 20°, 0, cos
//! 20°).
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the ring sector less everything the
//! bar, its section extruded along its length, passes through under the turn.
use super::drum_swung_partway_into_ring_sector::ring_sector;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (s20, c20) = 20f64.to_radians().sin_cos();
    // the plane square to the bar's length, its sketch x out from the inner side; its normal is
    // (sin 20°, 0, cos 20°)
    let middle = Plane { origin: v3(10.0, 0.0, 0.0), x: v3(c20, 0.0, -s20), y: Vec3::Y };
    let bar = extrude(&middle, rect(0.0, -2.0, 3.0, 2.0), -3.0, 3.0)?;
    cut(&ring_sector()?, &swung(&bar, -140.0, 140.0)?)
}
