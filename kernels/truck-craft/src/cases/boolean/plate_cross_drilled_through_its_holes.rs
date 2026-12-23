//! A plate with two z-holes and an off-center x-bore crossing both.
use crate::shared::{Refusal, Solid, block, cut, cylinder, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let mut plate = block([0.0, 0.0, 0.0], [14.0, 8.0, 4.0])?;
    plate = cut(&plate, &zcyl(3.5, 4.0, -1.0, 1.25, 6.0)?)?;
    plate = cut(&plate, &zcyl(10.5, 4.0, -1.0, 1.25, 6.0)?)?;
    let bore = cylinder([-1.0, 4.5, 2.0], [1.0, 0.0, 0.0], 1.4, 16.0)?;
    cut(&plate, &bore)
}
