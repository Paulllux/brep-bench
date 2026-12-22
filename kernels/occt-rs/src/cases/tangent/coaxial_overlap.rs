use crate::helpers::{cylinder, cylinder_z, fuse};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;
const SECOND_BOTTOM: f64 = 6.0;

pub fn build() -> Result<Shape, Refusal> {
    let first = cylinder_z(RADIUS, HEIGHT)?;
    let turned = Ax2::new(Pnt::new(0.0, 0.0, SECOND_BOTTOM), gp::DZ, gp::DY)?;
    let second = cylinder(turned, RADIUS, HEIGHT)?;
    fuse(&first, &second)
}
