//! The 10 x 8 x 6 box grown outward by 1 with sharp edges, open at z = 6.
use crate::shared::{Refusal, Solid, block, cut};

pub fn build() -> Result<Solid, Refusal> {
    let outer = block([-1.0, -1.0, -1.0], [11.0, 9.0, 6.0])?;
    let inner = block([0.0, 0.0, 0.0], [10.0, 8.0, 6.0])?;
    cut(&outer, &inner)
}
