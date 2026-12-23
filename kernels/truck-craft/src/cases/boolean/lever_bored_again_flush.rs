//! A hub united with an arm, then bored along z with a flush cylindrical bore.
use crate::shared::{Refusal, Solid, block, cut, union, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let outer = zcyl(0.0, 0.0, 0.0, 12.0, 20.0)?;
    let arm = block([0.0, -5.0, 5.0], [40.0, 5.0, 15.0])?;
    let joined = union(&outer, &arm)?;
    let bore = zcyl(0.0, 0.0, -1.0, 8.0, 22.0)?;
    cut(&joined, &bore)
}
