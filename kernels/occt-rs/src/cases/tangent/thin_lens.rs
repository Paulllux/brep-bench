use crate::helpers::{common, sphere};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const DISTANCE: f64 = 9.999999;

pub fn build() -> Result<Shape, Refusal> {
    let first = sphere(Pnt::new(0.0, 0.0, 0.0), RADIUS)?;
    let second = sphere(Pnt::new(DISTANCE, 0.0, 0.0), RADIUS)?;
    common(&first, &second)
}
