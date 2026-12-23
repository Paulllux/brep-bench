//! A ring sector, everything between 8 and 12 from the z axis with |z| ≤ 1 and polar angle from 0°
//! to 60°, cut by a leaning bar turned about the z axis from −140° to +140°. The bar's end is the
//! rectangle {0 ≤ a cos 5° + b sin 5° ≤ 3, |b cos 5° − a sin 5°| ≤ 2} in the plane of the points
//! (10, 0, 0) + a u + b v, u = (cos 20°, 0, −sin 20°), v = (0, 1, 0); the bar is that rectangle
//! carried 3 along n = (sin 20°, 0, cos 20°).
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the ring sector less everything the
//! bar, its end extruded along n, passes through under the turn.
use super::drum_swung_partway_into_ring_sector::ring_sector;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (s20, c20) = 20f64.to_radians().sin_cos();
    let (s5, c5) = 5f64.to_radians().sin_cos();
    // the end's plane, its sketch (a, b) along u and v, its normal u × v = n
    let end = Plane { origin: v3(10.0, 0.0, 0.0), x: v3(c20, 0.0, -s20), y: Vec3::Y };
    // the corner p along (cos 5°, sin 5°) and q square to it
    let corner = |p: f64, q: f64| (p * c5 - q * s5, p * s5 + q * c5);
    let rectangle = polygon(&[corner(0.0, -2.0), corner(3.0, -2.0), corner(3.0, 2.0), corner(0.0, 2.0)]);
    let bar = extrude(&end, rectangle, 0.0, 3.0)?;
    cut(&ring_sector()?, &swung(&bar, -140.0, 140.0)?)
}
