use crate::helpers::{box_corners, cut, extrude, fuse, polygon_face};
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

const R: f64 = 1.5;

pub fn build() -> Result<Shape, Refusal> {
    let stock = box_corners(Pnt::new(-2.0, -2.0, 0.0), Pnt::new(2.0, 2.0, 1.0))?;
    let bore = box_corners(Pnt::new(-1.0, -1.0, -1.0), Pnt::new(1.0, 1.0, 2.0))?;
    let holed = cut(&stock, &bore)?;

    let diamond = polygon_face(&[
        Pnt::new(R, 0.0, 0.0),
        Pnt::new(0.0, R, 0.0),
        Pnt::new(-R, 0.0, 0.0),
        Pnt::new(0.0, -R, 0.0),
    ])?;
    let plug = extrude(diamond.as_shape(), Vec3::new(0.0, 0.0, 1.0))?;
    fuse(&holed, &plug)
}
