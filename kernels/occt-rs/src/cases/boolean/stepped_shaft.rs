use crate::helpers::{cylinder, fuse};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const LOWER_RADIUS: f64 = 5.0;
const UPPER_RADIUS: f64 = 3.0;
const STEP_HEIGHT: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let lower = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), gp::DZ),
        LOWER_RADIUS,
        STEP_HEIGHT,
    )?;
    let upper = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, STEP_HEIGHT), gp::DZ),
        UPPER_RADIUS,
        STEP_HEIGHT,
    )?;
    fuse(&lower, &upper)
}
