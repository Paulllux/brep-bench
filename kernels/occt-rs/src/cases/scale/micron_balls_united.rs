use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let first = sphere(Pnt::new(0.0, 0.0, 0.0), 0.005)?;
    let second = sphere(Pnt::new(0.002, 0.003, 0.006), 0.004)?;
    fuse(&first, &second)
}
