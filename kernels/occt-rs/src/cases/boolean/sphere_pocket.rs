use crate::helpers::{box_corners, cut, sphere};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const BALL_RADIUS: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(-10.0, -10.0, -10.0), Pnt::new(10.0, 10.0, 0.0))?;
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), BALL_RADIUS)?;
    cut(&block, &ball)
}
