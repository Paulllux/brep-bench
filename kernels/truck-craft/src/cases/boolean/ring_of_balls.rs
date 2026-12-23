//! Twelve radius-3 balls joined one after another around a circle of radius 10.
use crate::shared::{Refusal, Solid, sphere, union};
use std::f64::consts::PI;

pub fn build() -> Result<Solid, Refusal> {
    let mut solid = sphere([10.0, 0.0, 0.0], 3.0)?;
    for k in 1..12 {
        let angle = PI * k as f64 / 6.0;
        let ball = sphere([10.0 * angle.cos(), 10.0 * angle.sin(), 0.0], 3.0)?;
        solid = union(&solid, &ball)?;
    }
    Ok(solid)
}
