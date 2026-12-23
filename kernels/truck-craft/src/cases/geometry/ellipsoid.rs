//! A solid ellipsoid with semi-axes 6, 4 and 3 along x, y and z.
use crate::shared::{Refusal, Solid, scale, sphere};

pub fn build() -> Result<Solid, Refusal> {
    let unit = sphere([0.0, 0.0, 0.0], 1.0)?;
    Ok(scale(&unit, [0.0, 0.0, 0.0], [6.0, 4.0, 3.0]))
}
