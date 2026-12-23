//! A sphere of radius 5 with z >= 0 kept.
use crate::shared::{Refusal, Solid, block, cut, sphere};

pub fn build() -> Result<Solid, Refusal> {
    let ball = sphere([0.0, 0.0, 0.0], 5.0)?;
    let below = block([-10.0, -10.0, -10.0], [10.0, 10.0, 0.0])?;
    cut(&ball, &below)
}
