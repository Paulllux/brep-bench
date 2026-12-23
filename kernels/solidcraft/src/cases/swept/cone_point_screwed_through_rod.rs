//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by a cone about
//! the x axis, its point at (4, 0, 0), opening at 30° from its axis to a flat base at x = 12,
//! carried along the screw about the z axis that rises 6 a turn, from a turn of −90° to one of
//! 1350°.
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: it takes a
//! cylinder, cone or torus along a screw only about its own axis (a cylinder also about one
//! parallel to it), where the contact is lines or circles; across the screw's axis, the cone's side
//! meets the screw square-on along a space curve, no line of it and in no plane. What it lacks
//! computed here would be geometry made outside the kernel.
use crate::solids::*;

pub fn build() -> R<Body> {
    let rod = zcyl(0.0, 0.0, 5.0, 0.0, 20.0)?;
    let half = polygon(&[(4.0, 0.0), (12.0, 0.0), (12.0, 8.0 * 30f64.to_radians().tan())]);
    let cone = one(solidcraft_kernel::revolve(&xz(), &[half], Vec2::ZERO, Vec2::X, std::f64::consts::TAU)?)?;
    cut(&rod, &screwed_z(&cone, 6.0, -90.0, 1350.0)?)
}
