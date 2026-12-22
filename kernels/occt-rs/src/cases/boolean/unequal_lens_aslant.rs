use crate::helpers::{common, sphere};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let first = sphere(Pnt::new(0.0, 0.0, 0.0), 5.511)?;
    let second = sphere(Pnt::new(4.231, 3.467, 2.653), 3.317)?;
    common(&first, &second)
}
