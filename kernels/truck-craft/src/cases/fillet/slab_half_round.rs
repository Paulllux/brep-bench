//! A 10 x 4 x 6 block with both top edges along x rounded to radius 2.
use crate::shared::{Refusal, Solid, block_size, fillet_selected};

pub fn build() -> Result<Solid, Refusal> {
    let slab = block_size([0.0, 0.0, 0.0], [10.0, 4.0, 6.0])?;
    fillet_selected(&slab, 2.0, |a, b| {
        (a.z - 6.0).abs() < 1.0e-6
            && (b.z - 6.0).abs() < 1.0e-6
            && (a.y - b.y).abs() < 1.0e-6
            && ((a.y).abs() < 1.0e-6 || (a.y - 4.0).abs() < 1.0e-6)
    })
}
