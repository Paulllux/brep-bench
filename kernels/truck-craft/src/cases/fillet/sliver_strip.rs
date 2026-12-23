//! A plate with a sliver of side left between two radius-0.9999 rounds.
use crate::shared::{Refusal, Solid, block_size, fillet_selected};

pub fn build() -> Result<Solid, Refusal> {
    let plate = block_size([0.0, 0.0, 0.0], [20.0, 10.0, 2.0])?;
    fillet_selected(&plate, 0.9999, |a, b| {
        (a.y - 10.0).abs() < 1.0e-6
            && (b.y - 10.0).abs() < 1.0e-6
            && ((a.z.abs() < 1.0e-6 && b.z.abs() < 1.0e-6)
                || ((a.z - 2.0).abs() < 1.0e-6 && (b.z - 2.0).abs() < 1.0e-6))
    })
}
