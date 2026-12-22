use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let first = sphere(Pnt::new(0.0, 0.0, 0.0), 50_000.0)?;
    let second = sphere(Pnt::new(20_000.0, 30_000.0, 60_000.0), 40_000.0)?;
    fuse(&first, &second)
}
