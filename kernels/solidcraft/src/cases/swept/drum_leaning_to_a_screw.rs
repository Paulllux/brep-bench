//! A ring sector, everything between 8 and 12 from the z axis with |z| ≤ 1 and polar angle from 0°
//! to 60°, with a helical groove milled by a drum, the solid cylinder of radius 0.8 and length 3
//! whose middle is (10, 0, 0) and whose axis runs along (0, sin 25°, cos 25°), carried along the
//! screw about the z axis that rises 1 a turn, from a turn of −140° to one of +140°.
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: it takes a
//! cylinder, cone or torus along a screw only about its own axis (a cylinder also about one
//! parallel to it), where the contact is lines or circles; the leaning drum's side meets the screw
//! square-on along a space curve, in no plane. What it lacks computed here would be geometry made
//! outside the kernel.
use super::drum_swung_partway_into_ring_sector::ring_sector;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (s25, c25) = 25f64.to_radians().sin_cos();
    let along = v3(0.0, s25, c25);
    let drum = solidcraft_kernel::cylinder(v3(10.0, 0.0, 0.0) - along * 1.5, along, 0.8, 3.0)?;
    cut(&ring_sector()?, &screwed_z(&drum, 1.0, -140.0, 140.0)?)
}
