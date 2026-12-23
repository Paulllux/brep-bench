//! A broken box edge whose tiny flat is swallowed by a radius-1 round.
use crate::shared::{Refusal, Solid, extrude_polygon, fillet_selected};
use truck_craft::modeling::Point3;

pub fn build() -> Result<Solid, Refusal> {
    let prism = extrude_polygon(
        &[
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, 9.9999],
            [9.9999, 10.0],
            [0.0, 10.0],
        ],
        5.0,
    )?;
    fillet_selected(&prism, 1.0, |a, b| {
        let near = |p: Point3| p.x > 9.9998 && p.y > 9.9998;
        near(a) && near(b)
    })
}
