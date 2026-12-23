//! A plate drilled by nine separate through-holes.
use crate::shared::{Refusal, Solid, block_size, cut, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let mut plate = block_size([0.0, 0.0, 0.0], [100.0, 20.0, 10.0])?;
    for k in 1..=9 {
        let drill = zcyl(10.0 * k as f64, 10.0, -1.0, 2.0, 12.0)?;
        plate = cut(&plate, &drill)?;
    }
    Ok(plate)
}
