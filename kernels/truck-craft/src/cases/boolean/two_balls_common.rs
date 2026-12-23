//! The common lens of two overlapping balls at arbitrary numbers.
use crate::params::param;
use crate::shared::{Refusal, Solid, common, sphere};

pub fn build() -> Result<Solid, Refusal> {
    let radius = param("radius", 5.511);
    let other = param("other", 3.317);
    let x = param("x", 4.231);
    let y = param("y", 3.467);
    let z = param("z", 2.653);
    let first = sphere([0.0, 0.0, 0.0], radius)?;
    let second = sphere([x, y, z], other)?;
    common(&first, &second)
}
