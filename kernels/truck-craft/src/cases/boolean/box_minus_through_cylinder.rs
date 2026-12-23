//! A 10-cube drilled through along z by a radius-3 cylinder.
use crate::shared::{Refusal, Solid, block_size, cut, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let cube = block_size([0.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    let drill = zcyl(5.0, 5.0, -1.0, 3.0, 12.0)?;
    cut(&cube, &drill)
}
