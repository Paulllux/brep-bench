use crate::helpers::sphere;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    sphere(Pnt::new(0.0, 0.0, 0.0), RADIUS)
}
