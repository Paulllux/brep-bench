//! A 5-degree wedge prism whose knife edge along z is rounded to radius 0.1.
use crate::shared::{Refusal, Solid, extrude_polygon, fillet_selected};

pub fn build() -> Result<Solid, Refusal> {
    let beta = 5.0_f64.to_radians();
    let wedge = extrude_polygon(
        &[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0 * beta.tan()]],
        6.0,
    )?;
    fillet_selected(&wedge, 0.1, |a, b| {
        a.x.abs() < 1.0e-6 && a.y.abs() < 1.0e-6 && b.x.abs() < 1.0e-6 && b.y.abs() < 1.0e-6
    })
}
