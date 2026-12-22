use crate::helpers::{extrude, polygon_face};
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

const THICKNESS: f64 = 8.0;

pub fn build() -> Result<Shape, Refusal> {
    let outline = [
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(20.0, 0.0, 0.0),
        Pnt::new(20.0, 5.0, 0.0),
        Pnt::new(5.0, 5.0, 0.0),
        Pnt::new(5.0, 15.0, 0.0),
        Pnt::new(0.0, 15.0, 0.0),
    ];
    let face = polygon_face(&outline)?;
    extrude(face.as_shape(), Vec3::new(0.0, 0.0, THICKNESS))
}
