//! The second overlapping box cut away from the first.
use crate::shared::{Refusal, Solid, block_size, cut};

pub fn build() -> Result<Solid, Refusal> {
    let a = block_size([0.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    let b = block_size([5.0, 5.0, 0.0], [10.0, 10.0, 10.0])?;
    cut(&a, &b)
}
