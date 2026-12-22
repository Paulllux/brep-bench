use crate::helpers::{common, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const LENGTH: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let along_x = cylinder(
        Ax2::from_pnt_dir(Pnt::new(-15.0, 0.0, 0.0), gp::DX),
        RADIUS,
        LENGTH,
    )?;
    let along_y = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, -15.0, 0.0), gp::DY),
        RADIUS,
        LENGTH,
    )?;
    common(&along_x, &along_y)
}
