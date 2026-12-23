//! A cylinder along x united with a square pad standing on its side.
use crate::shared::{Refusal, Solid, block, cylinder, union};

pub fn build() -> Result<Solid, Refusal> {
    let barrel = cylinder([-20.0, 0.0, 0.0], [1.0, 0.0, 0.0], 10.0, 40.0)?;
    let pad = block([-3.0, -3.0, 0.0], [3.0, 3.0, 15.0])?;
    union(&barrel, &pad)
}
