use crate::helpers::{cut, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2};
use occt_topo::Shape;

const RADIUS: f64 = 0.00075;
const WIDER: f64 = 0.0007575;
const HEIGHT: f64 = 0.0015;

pub fn build() -> Result<Shape, Refusal> {
    let first = cylinder(Ax2::from_pnt_dir(gp::ORIGIN, gp::DZ), WIDER, HEIGHT)?;
    let second = cylinder(Ax2::from_pnt_dir(gp::ORIGIN, gp::DZ), RADIUS, HEIGHT)?;
    cut(&first, &second)
}
