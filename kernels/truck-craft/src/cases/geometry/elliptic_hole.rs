//! A block pierced along z by an elliptic cylinder with semi-axes 6 and 3.
use crate::shared::{Refusal, Solid, block, cut, scale, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let block = block([-12.0, -8.0, 0.0], [12.0, 8.0, 8.0])?;
    let round = zcyl(0.0, 0.0, -1.0, 1.0, 10.0)?;
    let elliptic = scale(&round, [0.0, 0.0, 0.0], [6.0, 3.0, 1.0]);
    cut(&block, &elliptic)
}
