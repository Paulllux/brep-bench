use crate::helpers::{cut, cylinder, sphere};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const BALL_RADIUS: f64 = 5.0;
const HOLE_RADIUS: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), BALL_RADIUS)?;
    let drill = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -2.0 * BALL_RADIUS), gp::DZ),
        HOLE_RADIUS,
        4.0 * BALL_RADIUS,
    )?;
    cut(&ball, &drill)
}
