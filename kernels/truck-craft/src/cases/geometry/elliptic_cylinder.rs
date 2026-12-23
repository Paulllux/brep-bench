//! A solid elliptic cylinder with semi-axes 5 and 3, height 10.
use crate::shared::{Refusal, Solid, scale, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let circular = zcyl(0.0, 0.0, 0.0, 3.0, 10.0)?;
    Ok(scale(&circular, [0.0, 0.0, 0.0], [5.0 / 3.0, 1.0, 1.0]))
}
