//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a helical V groove
//! ground by a wheel carried along the screw about the z axis that rises 30 a turn, from a turn of
//! −144° to one of 384°. The wheel turns about the line through (14, 0, 0) along a = (0, cos h,
//! −sin h), h = atan(2π·4.5/30): the solid of revolution of the triangle with corners (4, 0, 0) and
//! (6.5, 0, 0) ± 2.5 tan 30°·a.
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: it takes a
//! cylinder, cone or torus along a screw only about its own axis (a cylinder also about one
//! parallel to it), where the contact is lines or circles; the groove's flanks are the envelope of
//! the leaning wheel's cones, which touch it along none of their lines or circles. What it lacks
//! computed here would be geometry made outside the kernel.
use crate::solids::*;

/// The wheel about the line through `centre`, 10 out along x from its rim's nearest point, along
/// the unit `along`, square to x: its triangle revolved.
pub fn wheel(centre: Vec3, along: Vec3) -> R<Body> {
    let plane = Plane { origin: centre, x: Vec3::X, y: along };
    let w = 2.5 * 30f64.to_radians().tan();
    let triangle = polygon(&[(-10.0, 0.0), (-7.5, -w), (-7.5, w)]);
    one(solidcraft_kernel::revolve(&plane, &[triangle], Vec2::ZERO, Vec2::Y, std::f64::consts::TAU)?)
}

pub fn build() -> R<Body> {
    let rod = zcyl(0.0, 0.0, 5.0, 0.0, 20.0)?;
    let (sin_h, cos_h) = (std::f64::consts::TAU * 4.5 / 30.0).atan().sin_cos();
    let wheel = wheel(v3(14.0, 0.0, 0.0), v3(0.0, cos_h, -sin_h))?;
    cut(&rod, &screwed_z(&wheel, 30.0, -144.0, 384.0)?)
}
