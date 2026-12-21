use crate::solids::*;

pub fn build() -> R<Body> {
    let b = block((0.0, 0.0, 0.0), (30.0, 20.0, 12.0))?;
    // first the edge along x at the front of the top
    let rounded = solidcraft_kernel::fillet(&b, &[v3(15.0, 0.0, 12.0)], 4.0)?;
    // then the end's rim it leaves: picked along the top, and followed tangentially round the
    // first round's end and down the front
    let rim = solidcraft_kernel::tangent_chain(&rounded, &[v3(30.0, 12.0, 12.0)])?;
    solidcraft_kernel::fillet(&rounded, &rim, 1.5)
}
