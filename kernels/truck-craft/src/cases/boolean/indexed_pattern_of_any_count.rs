//! A parameterized disk with any number of holes indexed around it.
use std::f64::consts::TAU;

use crate::params::param;
use crate::shared::{Refusal, Solid, cut, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let radius = param("radius", 20.0);
    let thickness = param("thickness", 5.0);
    let count = param("count", 6.0).round();
    let circle = param("circle", 12.0);
    let hole = param("hole", 2.0);
    if !count.is_finite() || count < 1.0 {
        return Err(Refusal::new("count must be at least one"));
    }
    let mut disk = zcyl(0.0, 0.0, -thickness, radius, thickness)?;
    let count = count as usize;
    if hole > 0.0 {
        for k in 0..count {
            let angle = TAU * k as f64 / count as f64;
            let cx = circle * angle.cos();
            let cy = circle * angle.sin();
            let drill = zcyl(cx, cy, -thickness - 1.0, hole, thickness + 2.0)?;
            disk = cut(&disk, &drill)?;
        }
    }
    Ok(disk)
}
