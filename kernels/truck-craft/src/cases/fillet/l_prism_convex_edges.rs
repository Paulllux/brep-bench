//! An L prism with every edge except the one concave upright rounded to radius 1.
use crate::shared::{Refusal, Solid, extrude_polygon, fillet_selected};

pub fn build() -> Result<Solid, Refusal> {
    let prism = extrude_polygon(
        &[[0.0, 0.0], [9.0, 0.0], [9.0, 3.0], [3.0, 3.0], [3.0, 7.0], [0.0, 7.0]],
        5.0,
    )?;
    fillet_selected(&prism, 1.0, |a, b| {
        let concave = (a.x - 3.0).abs() < 1.0e-6
            && (a.y - 3.0).abs() < 1.0e-6
            && (b.x - 3.0).abs() < 1.0e-6
            && (b.y - 3.0).abs() < 1.0e-6;
        !concave
    })
}
