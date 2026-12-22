use crate::helpers::{cut, cylinder, sphere};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const BALL_RADIUS: f64 = 20.0;
const HOLE_RADIUS: f64 = 6.0;
const HOLE_X: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), BALL_RADIUS)?;
    let axis = Ax2::from_pnt_dir(Pnt::new(HOLE_X, -2.0 * BALL_RADIUS, 0.0), gp::DY);
    let drill = cylinder(axis, HOLE_RADIUS, 4.0 * BALL_RADIUS)?;
    cut(&ball, &drill)
}
