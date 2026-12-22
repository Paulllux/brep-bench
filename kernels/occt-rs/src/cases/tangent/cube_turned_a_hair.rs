use crate::helpers::{box_corners, fuse, rotate};
use crate::Refusal;
use occt_gp::{gp, Pnt};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let turn = 0.001_f64.to_radians();
    let cube = box_corners(Pnt::new(-5.0, -5.0, 0.0), Pnt::new(5.0, 5.0, 10.0))?;
    let turned = rotate(&cube, gp::OZ, turn)?;
    fuse(&cube, &turned)
}
