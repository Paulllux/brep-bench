use crate::helpers::{cut, cylinder_z, sphere};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let cyl = cylinder_z(RADIUS, HEIGHT)?;
    let ball = sphere(Pnt::new(0.0, 0.0, HEIGHT), RADIUS)?;
    cut(&cyl, &ball)
}
