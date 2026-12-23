//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a helical groove
//! ground by a wheel carried along the screw about the z axis that rises 30 a turn, from a turn of
//! −108° to one of 348°. The wheel is the torus about (11.5, 0, 0), the circle through its tube's
//! centres of radius 6, its tube of radius 2, its axis along (0, cos h, −sin h), h =
//! atan(2π·5.5/30).
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: it takes a
//! cylinder, cone or torus along a screw only about its own axis (a cylinder also about one
//! parallel to it), where the contact is lines or circles; the leaning torus touches the groove's
//! wall along a curve that is none of its circles. What it lacks computed here would be geometry
//! made outside the kernel.
use crate::solids::*;

/// The wheel as it is placed, at the screw's turn of 0°.
pub fn wheel() -> R<Body> {
    let lean = (std::f64::consts::TAU * 5.5 / 30.0).atan();
    // the kernel's torus stands about the z axis; a turn about +x by 90° − h lays that axis along
    // (0, −cos h, sin h), the wheel's axis run the other way
    let upright = solidcraft_kernel::torus(Vec3::ZERO, 6.0, 2.0)?;
    let turn = std::f64::consts::FRAC_PI_2 - lean;
    solidcraft_kernel::transform(&upright, v3(11.5, 0.0, 0.0), Vec3::ZERO, Vec3::X, turn)
}

pub fn build() -> R<Body> {
    let rod = zcyl(0.0, 0.0, 5.0, 0.0, 20.0)?;
    cut(&rod, &screwed_z(&wheel()?, 30.0, -108.0, 348.0)?)
}
