use crate::helpers::{fuse, sphere};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let first = sphere(Pnt::new(0.0, 0.0, 0.0), RADIUS)?;
    let second = sphere(Pnt::new(6.0, 0.0, 0.0), RADIUS)?;
    fuse(&first, &second)
}
