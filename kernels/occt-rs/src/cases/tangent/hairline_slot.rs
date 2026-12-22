use crate::helpers::{box_corners, box_from_origin, cut};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const SIDE: f64 = 10.0;
const SLOT_X: f64 = 5.0;
const SLOT_WIDTH: f64 = 1e-6;
const SLOT_FLOOR: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_from_origin(SIDE, SIDE, SIDE)?;
    let saw = box_corners(
        Pnt::new(SLOT_X, -1.0, SLOT_FLOOR),
        Pnt::new(SLOT_X + SLOT_WIDTH, SIDE + 1.0, SIDE + 1.0),
    )?;
    cut(&cube, &saw)
}
