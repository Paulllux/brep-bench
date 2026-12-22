use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let first = sphere(Pnt::new(600_000.0, -800_000.0, 0.0), 5.0)?;
    let second = sphere(Pnt::new(600_002.0, -799_997.0, 6.0), 4.0)?;
    fuse(&first, &second)
}
