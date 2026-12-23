//! A flat plate with a round pin hole through its thickness along y.
use crate::shared::{Refusal, Solid, block, cut, cylinder};

pub fn build() -> Result<Solid, Refusal> {
    let plate = block([0.0, -5.0, 0.0], [80.0, 5.0, 40.0])?;
    let drill = cylinder([60.0, -6.0, 20.0], [0.0, 1.0, 0.0], 8.0, 12.0)?;
    cut(&plate, &drill)
}
