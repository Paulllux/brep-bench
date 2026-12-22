use crate::helpers::{common, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const LENGTH: f64 = 30.0;
const OFFSET: f64 = 9.99;

pub fn build() -> Result<Shape, Refusal> {
    let first = cylinder(
        Ax2::from_pnt_dir(Pnt::new(-LENGTH / 2.0, 0.0, 0.0), gp::DX),
        RADIUS,
        LENGTH,
    )?;
    let second = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, -LENGTH / 2.0, OFFSET), gp::DY),
        RADIUS,
        LENGTH,
    )?;
    common(&first, &second)
}
