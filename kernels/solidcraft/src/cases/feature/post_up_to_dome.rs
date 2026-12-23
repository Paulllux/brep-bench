//! A closed hollow dome, a plate (the disc of radius 20 about the z axis from z = −2 to z = 0) and
//! on it the hemispherical shell between 18 and 20 from the origin above z = 0, with a post inside:
//! the disc of radius 3 on the cavity's floor extruded up until it meets the inside of the dome,
//! the sphere of radius 18, and joined to the dome.
//!
//! The disc is extruded past the whole dome and ended by the kernel's extrude To Next
//! (`extrude_to_next`) on the first face it meets, the inside of the dome.
use crate::solids::*;
use solidcraft_kernel::{extrude_to_next, ToNextEnd};

pub fn build() -> R<Body> {
    let ball = |r: f64| solidcraft_kernel::sphere(Vec3::ZERO, r);
    let hollow = cut(&ball(20.0)?, &ball(18.0)?)?;
    // the shell above z = 0: the hollow ball less everything below
    let shell = cut(&hollow, &block((-25.0, -25.0, -25.0), (25.0, 25.0, 0.0))?)?;
    let dome = union(&zcyl(0.0, 0.0, 20.0, -2.0, 0.0)?, &shell)?;
    // from the cavity's floor up past the dome's top
    let long = zcyl(0.0, 0.0, 3.0, 0.0, 30.0)?;
    match extrude_to_next(&long, &[&dome], Vec3::Z)? {
        ToNextEnd::Stopped { body, .. } => union(&dome, &body),
        other => Err(KernelError::Failed(format!("the kernel's extrude To Next does not end the post: {other:?}"))),
    }
}
