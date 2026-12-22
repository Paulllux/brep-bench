use crate::helpers::torus;
use crate::Refusal;
use occt_gp::gp;
use occt_topo::Shape;

const MAJOR_RADIUS: f64 = 10.0;
const MINOR_RADIUS: f64 = 2.0;

pub fn build() -> Result<Shape, Refusal> {
    torus(gp::XOY, MAJOR_RADIUS, MINOR_RADIUS)
}
