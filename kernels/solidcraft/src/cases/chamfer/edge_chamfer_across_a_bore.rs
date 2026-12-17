//! The block from the origin to (40, 30, 20) bored right through along z by a hole of radius 4
//! about the vertical line through (20, 6); the edge where its front, y = 0, meets its top
//! chamfered by 5 on both faces, the chamfer running on across the bore's mouth.
use crate::solids::*;

pub fn build() -> R<Body> {
    let b = block((0.0, 0.0, 0.0), (40.0, 30.0, 20.0))?;
    // the bore runs 1 past both ends
    let bored = cut(&b, &zcyl(20.0, 6.0, 4.0, -1.0, 21.0)?)?;
    solidcraft_kernel::chamfer(&bored, &[v3(10.0, 0.0, 20.0)], 5.0)
}
