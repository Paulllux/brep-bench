use crate::helpers::cylinder_z;
use crate::Refusal;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    cylinder_z(RADIUS, HEIGHT)
}
