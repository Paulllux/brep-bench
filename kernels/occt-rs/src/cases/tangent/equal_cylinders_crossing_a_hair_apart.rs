use crate::helpers::{common, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const RADIUS: f64 = 3.5;
const HALF: f64 = 7.0;
const LIFT: f64 = 2e-4;

pub fn build() -> Result<Shape, Refusal> {
    let along_x = cylinder(
        Ax2::from_pnt_dir(Pnt::new(-HALF, 0.0, 0.0), gp::DX),
        RADIUS,
        2.0 * HALF,
    )?;
    let along_y = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, -HALF, LIFT), gp::DY),
        RADIUS,
        2.0 * HALF,
    )?;
    common(&along_x, &along_y)
}
