//! A nearly flat ridge rounded by a radius of 180.
use crate::shared::{Refusal, Solid, extrude_polygon, fillet_selected};

pub fn build() -> Result<Solid, Refusal> {
    let alpha = 0.5_f64.to_radians();
    let ridge_y = 5.0 + 4.0 * alpha.tan();
    let prism = extrude_polygon(
        &[
            [0.0, 0.0],
            [8.0, 0.0],
            [8.0, 5.0],
            [4.0, ridge_y],
            [0.0, 5.0],
        ],
        6.0,
    )?;
    fillet_selected(&prism, 180.0, |a, b| {
        (a.x - 4.0).abs() < 1.0e-6
            && (b.x - 4.0).abs() < 1.0e-6
            && (a.y - ridge_y).abs() < 1.0e-6
            && (b.y - ridge_y).abs() < 1.0e-6
    })
}
