//! SolidCraft's Shell (`shell`) hollows a body inward to a wall of the thickness, opening the faces
//! picked by points on them.
//! The box from the origin to (`length`, `width`, `height`), open at the first `open` of its
//! top, front, right, back and left; its numbers from `BREP_BENCH_PARAMS`, the public instance's
//! (`shell/box-open-top`) where not given.
use crate::params::param;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (l, w, h) = (param("length", 10.0), param("width", 8.0), param("height", 6.0));
    let (open, thickness) = (param("open", 1.0).round() as usize, param("thickness", 1.0));
    let b = block((0.0, 0.0, 0.0), (l, w, h))?;
    // the middle of each face, in the case's order
    let faces = [
        v3(l / 2.0, w / 2.0, h),
        v3(l / 2.0, 0.0, h / 2.0),
        v3(l, w / 2.0, h / 2.0),
        v3(l / 2.0, w, h / 2.0),
        v3(0.0, w / 2.0, h / 2.0),
    ];
    solidcraft_kernel::shell(&b, &faces[..open.clamp(1, 5)], thickness)
}
