//! An oblate spheroid: the ellipsoid x^2/36 + y^2/36 + z^2/9 <= 1.
use crate::shared::{Refusal, Solid, scale, sphere};

pub fn build() -> Result<Solid, Refusal> {
    let unit = sphere([0.0, 0.0, 0.0], 1.0)?;
    Ok(scale(&unit, [0.0, 0.0, 0.0], [6.0, 6.0, 3.0]))
}
