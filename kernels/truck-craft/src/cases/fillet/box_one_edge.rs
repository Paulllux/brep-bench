//! A 10-cube with the x = 10, y = 10 edge rounded to radius 2.
use crate::shared::{Refusal, Solid, block_size, fillet_selected};

pub fn build() -> Result<Solid, Refusal> {
    let cube = block_size([0.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    fillet_selected(&cube, 2.0, |a, b| {
        (a.x - 10.0).abs() < 1.0e-6
            && (b.x - 10.0).abs() < 1.0e-6
            && (a.y - 10.0).abs() < 1.0e-6
            && (b.y - 10.0).abs() < 1.0e-6
    })
}
