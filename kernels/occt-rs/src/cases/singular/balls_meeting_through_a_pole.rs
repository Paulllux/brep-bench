use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let first = sphere(Pnt::new(0.0, 0.0, 0.0), RADIUS)?;
    let second = sphere(Pnt::new(4.8, 0.0, 3.6), RADIUS)?;
    fuse(&first, &second)
}
