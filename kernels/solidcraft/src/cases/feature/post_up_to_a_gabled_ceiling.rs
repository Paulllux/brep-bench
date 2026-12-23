//! A frame, the box from the origin to (36, 20, 30) with an opening right through along y, its section
//! (4, 4), (32, 4), (32, 20), (20, 25), (4, 13) in x and z, and a post: the disk of radius 4 about
//! (18, 10) on the opening's floor extruded up to the ceiling by the kernel's extrude To Next, which
//! ends each part of it on the first face it meets, and joined to the frame.
use crate::solids::*;
use solidcraft_kernel::{extrude_to_next, ToNextEnd};

pub fn build() -> R<Body> {
    // the plane of `xz` has its normal along −y: from y = 21 to y = −1
    let opening = polygon(&[(4.0, 4.0), (32.0, 4.0), (32.0, 20.0), (20.0, 25.0), (4.0, 13.0)]);
    let frame = cut(&block((0.0, 0.0, 0.0), (36.0, 20.0, 30.0))?, &extrude(&xz(), opening, -21.0, 1.0)?)?;
    // the disk run past the whole frame, for the kernel to stop at the ceiling
    let long = zcyl(18.0, 10.0, 4.0, 4.0, 40.0)?;
    match extrude_to_next(&long, &[&frame], Vec3::Z)? {
        ToNextEnd::Stopped { body, .. } => union(&frame, &body),
        _ => Err(KernelError::Failed("the post does not end on the faces above it".into())),
    }
}
