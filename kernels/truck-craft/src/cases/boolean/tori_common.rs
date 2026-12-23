//! The common part of two coaxial tori with their center circles one above the other.
use crate::shared::{Refusal, Solid, common, torus};

pub fn build() -> Result<Solid, Refusal> {
    let lower = torus([0.0, 0.0, -1.0], 5.0, 2.0)?;
    let upper = torus([0.0, 0.0, 1.0], 5.0, 2.0)?;
    common(&lower, &upper)
}
