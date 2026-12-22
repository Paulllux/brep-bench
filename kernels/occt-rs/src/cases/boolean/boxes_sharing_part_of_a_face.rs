use crate::helpers::{box_corners, fuse, unify};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let lower = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(10.0, 10.0, 10.0))?;
    let upper = box_corners(Pnt::new(5.0, 0.0, 10.0), Pnt::new(15.0, 10.0, 20.0))?;
    let fused = fuse(&lower, &upper)?;
    unify(&fused)
}
