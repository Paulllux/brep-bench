use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let face = polygon_face(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(20.0, 0.0, 0.0),
        Pnt::new(20.0, 0.0, 7.0),
        Pnt::new(17.0, 0.0, 10.0),
        Pnt::new(0.0, 0.0, 10.0),
    ])?;
    let beveled = extrude(face.as_shape(), Vec3::new(0.0, 10.0, 0.0))?;
    let bevel = nearest_face(&beveled, Pnt::new(18.5, 5.0, 8.5))?;
    defeature(&beveled, &[bevel])
}
