use crate::helpers::{box_corners, common};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const SIDE: f64 = 0.0015;
const RISE: f64 = 0.000015;

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(SIDE, SIDE, SIDE))?;
    let raised = box_corners(Pnt::new(0.0, 0.0, RISE), Pnt::new(SIDE, SIDE, SIDE + RISE))?;
    common(&cube, &raised)
}
