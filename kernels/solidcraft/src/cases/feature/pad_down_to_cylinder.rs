//! A cylinder of radius 10 lying along the x axis from x = −20 to x = 20, and a square pad on top:
//! the square |x| ≤ 3, |y| ≤ 3 in the plane z = 15 extruded down until it meets the cylinder's
//! side, joined to the cylinder.
//!
//! The square is extruded past the whole cylinder and ended by the kernel's extrude To Next
//! (`extrude_to_next`) on the first face it meets, the cylinder's side.
use crate::solids::*;
use solidcraft_kernel::{extrude_to_next, ToNextEnd};

pub fn build() -> R<Body> {
    let cylinder = solidcraft_kernel::cylinder(v3(-20.0, 0.0, 0.0), Vec3::X, 10.0, 40.0)?;
    // from z = 15 down past the cylinder's underside
    let long = block((-3.0, -3.0, -15.0), (3.0, 3.0, 15.0))?;
    match extrude_to_next(&long, &[&cylinder], -Vec3::Z)? {
        ToNextEnd::Stopped { body, .. } => union(&cylinder, &body),
        other => Err(KernelError::Failed(format!("the kernel's extrude To Next does not end the pad: {other:?}"))),
    }
}
