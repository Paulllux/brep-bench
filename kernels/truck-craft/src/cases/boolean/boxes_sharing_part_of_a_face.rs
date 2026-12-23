//! A cube standing on half of another cube's top face, joined.
use crate::shared::{Refusal, Solid, block_size, union};

pub fn build() -> Result<Solid, Refusal> {
    let a = block_size([0.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    let b = block_size([5.0, 0.0, 10.0], [10.0, 10.0, 10.0])?;
    union(&a, &b)
}
