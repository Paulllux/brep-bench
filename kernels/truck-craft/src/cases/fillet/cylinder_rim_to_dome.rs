//! A radius-5, height-10 cylinder whose top rim is rounded to its own radius.
use crate::shared::{Refusal, Solid, fillet_endpoints, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let cylinder = zcyl(0.0, 0.0, 0.0, 5.0, 10.0)?;
    fillet_endpoints(&cylinder, 5.0, |p| {
        (p.z - 10.0).abs() < 1.0e-6 && (p.x * p.x + p.y * p.y - 25.0).abs() < 1.0e-3
    })
}
