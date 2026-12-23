//! Two cubes side by side, joined into one solid.
use crate::shared::{Refusal, Solid, block_size, union};

pub fn build() -> Result<Solid, Refusal> {
    let a = block_size([0.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    let b = block_size([10.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    union(&a, &b)
}
