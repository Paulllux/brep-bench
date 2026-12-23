//! A block with a hemispherical pocket cut by a centered radius-5 ball.
use crate::shared::{Refusal, Solid, block, cut, sphere};

pub fn build() -> Result<Solid, Refusal> {
    let stock = block([-10.0, -10.0, -10.0], [10.0, 10.0, 0.0])?;
    let ball = sphere([0.0, 0.0, 0.0], 5.0)?;
    cut(&stock, &ball)
}
