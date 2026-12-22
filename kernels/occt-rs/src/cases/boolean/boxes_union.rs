use crate::helpers::{box_corners, fuse, unify};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const HEIGHT: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let first = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(10.0, 10.0, HEIGHT))?;
    let second = box_corners(Pnt::new(5.0, 5.0, 0.0), Pnt::new(15.0, 15.0, HEIGHT))?;
    let fused = fuse(&first, &second)?;
    unify(&fused)
}
