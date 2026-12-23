//! A 40 x 30 x 6 plate with all twelve edges rounded to radius 3.
use crate::shared::{Refusal, Solid, block_size, fillet_selected};

pub fn build() -> Result<Solid, Refusal> {
    let plate = block_size([0.0, 0.0, 0.0], [40.0, 30.0, 6.0])?;
    fillet_selected(&plate, 3.0, |_, _| true)
}
