use crate::helpers::{cone, fuse, sphere};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const BALL_RADIUS: f64 = 15.0;
const APEX_Z: f64 = -25.0;
const BASE_Z: f64 = -9.0;
const BASE_RADIUS: f64 = 12.0;

pub fn build() -> Result<Shape, Refusal> {
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), BALL_RADIUS)?;
    let c = cone(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, APEX_Z), gp::DZ),
        0.0,
        BASE_RADIUS,
        BASE_Z - APEX_Z,
    )?;
    fuse(&ball, &c)
}
