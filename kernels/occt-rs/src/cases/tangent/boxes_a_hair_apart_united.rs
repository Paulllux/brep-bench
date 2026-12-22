use crate::helpers::{box_corners, fuse};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let first = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(10.0, 6.0, 4.0))?;
    let second = box_corners(
        Pnt::new(-1e-7, 2e-7, -1e-5),
        Pnt::new(10.0 + 1e-6, 6.0 - 1e-8, 4.0 + 5e-8),
    )?;
    fuse(&first, &second)
}
