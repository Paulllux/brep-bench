use crate::helpers::{box_corners, common, rotate};
use crate::Refusal;
use occt_gp::{gp, Pnt};
use occt_topo::Shape;

const SIDE: f64 = 0.001;
const TURN_DEG: f64 = 1.2;

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(SIDE, SIDE, SIDE))?;
    let turned = rotate(&cube, gp::OZ, TURN_DEG.to_radians())?;
    common(&cube, &turned)
}
