//! A disk with six radial-indexed through holes cut one after another.
use crate::shared::{Refusal, Solid, cut, zcyl};
use std::f64::consts::PI;

pub fn build() -> Result<Solid, Refusal> {
    let mut disk = zcyl(0.0, 0.0, -5.0, 20.0, 5.0)?;
    for k in 0..6 {
        let angle = PI * k as f64 / 3.0;
        let hole = zcyl(12.0 * angle.cos(), 12.0 * angle.sin(), -6.0, 2.0, 7.0)?;
        disk = cut(&disk, &hole)?;
    }
    Ok(disk)
}
