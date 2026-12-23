//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by the flat end
//! of a mill, the solid cylinder of radius 1.2 about the x axis from x = 4 to x = 12, carried along
//! the screw about the z axis that rises 6 a turn, from a turn of −90° to one of 1350°.
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: it takes a
//! cylinder, cone or torus along a screw only about its own axis (a cylinder also about one
//! parallel to it), where the contact is lines or circles; across the screw's axis, the mill's side
//! meets the screw square-on along the space curve x·y = −(6/2π)·z, in no plane. What it lacks
//! computed here would be geometry made outside the kernel.
use crate::solids::*;

pub fn build() -> R<Body> {
    let rod = zcyl(0.0, 0.0, 5.0, 0.0, 20.0)?;
    let mill = solidcraft_kernel::cylinder(v3(4.0, 0.0, 0.0), Vec3::X, 1.2, 8.0)?;
    cut(&rod, &screwed_z(&mill, 6.0, -90.0, 1350.0)?)
}
