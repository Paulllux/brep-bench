use crate::helpers::{polygon_face, revolve};
use crate::Refusal;
use occt_gp::{gp, Pnt};
use occt_topo::Shape;

const INNER: f64 = 6.0;
const OUTER: f64 = 10.0;
const BOTTOM: f64 = 0.0;
const TOP: f64 = 4.0;
const ANGLE_DEG: f64 = 90.0;

pub fn build() -> Result<Shape, Refusal> {
    let rect = [
        Pnt::new(INNER, 0.0, BOTTOM),
        Pnt::new(OUTER, 0.0, BOTTOM),
        Pnt::new(OUTER, 0.0, TOP),
        Pnt::new(INNER, 0.0, TOP),
    ];
    let section = polygon_face(&rect)?;
    revolve(section.as_shape(), gp::OZ, ANGLE_DEG.to_radians())
}
