//! The 10 x 8 x 6 box hollowed to wall 1 with a closed cavity.
use crate::shared::{Refusal, Solid, block, cut};

pub fn build() -> Result<Solid, Refusal> {
    let outer = block([0.0, 0.0, 0.0], [10.0, 8.0, 6.0])?;
    let inner = block([1.0, 1.0, 1.0], [9.0, 7.0, 5.0])?;
    cut(&outer, &inner)
}
