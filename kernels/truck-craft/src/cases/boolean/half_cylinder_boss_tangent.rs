//! A cube united with a tangent half-cylinder boss.
use crate::shared::{Refusal, Solid, block_size, union, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let cube = block_size([0.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    let boss = zcyl(10.0, 5.0, 0.0, 5.0, 10.0)?;
    union(&cube, &boss)
}
