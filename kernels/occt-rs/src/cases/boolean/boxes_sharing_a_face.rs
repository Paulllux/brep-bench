use crate::helpers::{box_corners, fuse, unify};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let first = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(10.0, 10.0, 10.0))?;
    let second = box_corners(Pnt::new(10.0, 0.0, 0.0), Pnt::new(20.0, 10.0, 10.0))?;
    let fused = fuse(&first, &second)?;
    unify(&fused)
}
