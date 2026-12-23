//! A 10-cube with all twelve edges rounded to radius 1.
use crate::shared::{Refusal, Solid, block_size, fillet_selected};

pub fn build() -> Result<Solid, Refusal> {
    let cube = block_size([0.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    fillet_selected(&cube, 1.0, |_, _| true)
}
