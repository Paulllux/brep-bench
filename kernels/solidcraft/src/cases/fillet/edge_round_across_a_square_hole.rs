use crate::solids::*;

pub fn build() -> R<Body> {
    let blk = block((0.0, 0.0, 0.0), (40.0, 30.0, 20.0))?;
    let holed = cut(&blk, &block((16.0, 2.0, -1.0), (24.0, 10.0, 21.0))?)?;
    // the front top edge, picked at its middle in front of the hole
    solidcraft_kernel::fillet(&holed, &[v3(20.0, 0.0, 20.0)], 6.0)
}
