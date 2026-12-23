//! A rectangular block from the origin to (10, 20, 30).
use crate::shared::{block_size, Refusal, Solid};

pub fn build() -> Result<Solid, Refusal> {
    block_size([0.0, 0.0, 0.0], [10.0, 20.0, 30.0])
}
