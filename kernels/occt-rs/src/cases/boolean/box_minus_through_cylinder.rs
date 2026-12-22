use crate::helpers::{box_from_origin, cut, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const SIDE: f64 = 10.0;
const HOLE_RADIUS: f64 = 3.0;
const HOLE_FROM: f64 = -1.0;
const HOLE_TO: f64 = 11.0;

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_from_origin(SIDE, SIDE, SIDE)?;
    let axis = Ax2::from_pnt_dir(Pnt::new(5.0, 5.0, HOLE_FROM), gp::DZ);
    let drill = cylinder(axis, HOLE_RADIUS, HOLE_TO - HOLE_FROM)?;
    cut(&cube, &drill)
}
