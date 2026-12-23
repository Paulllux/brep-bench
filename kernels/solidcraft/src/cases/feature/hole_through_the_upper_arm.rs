//! A C-shaped bracket, the polygon through (x, z) = (0, 0), (40, 0), (40, 6), (6, 6), (6, 24), (40,
//! 24), (40, 30), (0, 30) in the plane y = −10 extruded along +y to y = 10, with a hole of radius 4
//! on the vertical axis through (28, 0) drilled down from the upper arm's top through the first
//! wall it meets, the upper arm, ending in the gap; the lower arm is not drilled.
//!
//! The drill runs from the arm's top down past the whole bracket and is ended by the kernel's
//! extrude To Next (`extrude_to_next`). Its disc lies on the arm's top, so it starts in the
//! bracket's material, and the kernel then ends it on the face it leaves the material by: the arm's
//! underside.
use crate::solids::*;
use solidcraft_kernel::{extrude_to_next, ToNextEnd};

pub fn build() -> R<Body> {
    let section = polygon(&[
        (0.0, 0.0),
        (40.0, 0.0),
        (40.0, 6.0),
        (6.0, 6.0),
        (6.0, 24.0),
        (40.0, 24.0),
        (40.0, 30.0),
        (0.0, 30.0),
    ]);
    // the plane of `xz` has its normal along −y: from y = 10 to y = −10
    let bracket = extrude(&xz(), section, -10.0, 10.0)?;
    let long = zcyl(28.0, 0.0, 4.0, -5.0, 30.0)?;
    match extrude_to_next(&long, &[&bracket], -Vec3::Z)? {
        ToNextEnd::Stopped { body, inside: true, .. } => cut(&bracket, &body),
        ToNextEnd::Stopped { .. } => Err(KernelError::Failed("the kernel finds the drill starting outside the arm".into())),
        other => Err(KernelError::Failed(format!("the kernel's extrude To Next does not end the drill: {other:?}"))),
    }
}
