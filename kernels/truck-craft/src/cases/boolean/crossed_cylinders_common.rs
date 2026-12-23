//! The common part of two equal crossed cylinders at parameterized angle.
use crate::params::param;
use crate::shared::{Refusal, Solid, common, cylinder};

pub fn build() -> Result<Solid, Refusal> {
    let radius = param("radius", 5.0);
    let angle = param("angle", 90.0).to_radians();
    let length = param("length", 30.0);
    let first = cylinder(
        [-length / 2.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        radius,
        length,
    )?;
    let direction = [angle.cos(), angle.sin(), 0.0];
    let start = [
        -direction[0] * length / 2.0,
        -direction[1] * length / 2.0,
        0.0,
    ];
    let second = cylinder(start, direction, radius, length)?;
    common(&first, &second)
}
