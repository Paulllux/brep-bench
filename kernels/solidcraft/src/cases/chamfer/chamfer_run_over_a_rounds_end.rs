//! The box from the origin to (30, 20, 12), its edge along x at y = 0, z = 12 rounded to 4, then
//! the rim of its end x = 30 where it meets the top, the round and the front, one chain tangent
//! throughout, chamfered by 3/2 on both faces.
use crate::solids::*;

pub fn build() -> R<Body> {
    let b = block((0.0, 0.0, 0.0), (30.0, 20.0, 12.0))?;
    let rounded = solidcraft_kernel::fillet(&b, &[v3(15.0, 0.0, 12.0)], 4.0)?;
    // the end's edge with the top, followed tangentially over the round's end and down the front
    let chain = solidcraft_kernel::tangent_chain(&rounded, &[v3(30.0, 12.0, 12.0)])?;
    solidcraft_kernel::chamfer(&rounded, &chain, 1.5)
}
