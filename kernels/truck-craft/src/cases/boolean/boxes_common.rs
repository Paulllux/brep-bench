//! The common part of two overlapping 10-high boxes.
use crate::shared::{Refusal, Solid, block_size, common};

pub fn build() -> Result<Solid, Refusal> {
    let a = block_size([0.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    let b = block_size([5.0, 5.0, 0.0], [10.0, 10.0, 10.0])?;
    common(&a, &b)
}
