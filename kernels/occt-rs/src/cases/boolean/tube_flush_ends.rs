use crate::helpers::{cut, cylinder_z};
use crate::Refusal;
use occt_topo::Shape;

const OUTER_RADIUS: f64 = 5.0;
const INNER_RADIUS: f64 = 3.0;
const LENGTH: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let body = cylinder_z(OUTER_RADIUS, LENGTH)?;
    let bore = cylinder_z(INNER_RADIUS, LENGTH)?;
    cut(&body, &bore)
}
