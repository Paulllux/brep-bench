use crate::helpers::{box_from_origin, common, sphere};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const SIDE: f64 = 10.0;
const RADIUS: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_from_origin(SIDE, SIDE, SIDE)?;
    let ball = sphere(Pnt::new(SIDE / 2.0, SIDE / 2.0, SIDE / 2.0), RADIUS)?;
    common(&cube, &ball)
}
