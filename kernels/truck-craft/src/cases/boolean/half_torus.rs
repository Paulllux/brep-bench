//! A torus with everything where x < 0 cut away.
use crate::shared::{Refusal, Solid, block, cut, torus};

pub fn build() -> Result<Solid, Refusal> {
    let ring = torus([0.0, 0.0, 0.0], 10.0, 2.0)?;
    let half = block([-20.0, -20.0, -10.0], [0.0, 20.0, 10.0])?;
    cut(&ring, &half)
}
