//! A parameterized cylinder with its top rim rounded.
use crate::params::param;
use crate::shared::{Refusal, Solid, fillet_endpoints, zcyl};

pub fn build() -> Result<Solid, Refusal> {
    let radius = param("radius", 5.0);
    let height = param("height", 10.0);
    let round = param("round", 1.0);
    let cylinder = zcyl(0.0, 0.0, 0.0, radius, height)?;
    fillet_endpoints(&cylinder, round, |p| {
        (p.z - height).abs() < 1.0e-6
            && (p.x * p.x + p.y * p.y - radius * radius).abs() < 1.0e-3
    })
}
