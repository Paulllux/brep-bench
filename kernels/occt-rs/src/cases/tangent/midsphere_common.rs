use crate::helpers::{box_corners, common, sphere};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const HALF: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let radius = 5.0 * 2.0_f64.sqrt();
    let cube = box_corners(Pnt::new(-HALF, -HALF, -HALF), Pnt::new(HALF, HALF, HALF))?;
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), radius)?;
    common(&cube, &ball)
}
