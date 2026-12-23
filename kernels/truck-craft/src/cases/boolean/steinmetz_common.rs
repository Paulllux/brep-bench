//! The common part of two equal cylinders crossing at right angles.
use crate::shared::{Refusal, Solid, common, cylinder};

pub fn build() -> Result<Solid, Refusal> {
    let x = cylinder([-15.0, 0.0, 0.0], [1.0, 0.0, 0.0], 5.0, 30.0)?;
    let y = cylinder([0.0, -15.0, 0.0], [0.0, 1.0, 0.0], 5.0, 30.0)?;
    common(&x, &y)
}
