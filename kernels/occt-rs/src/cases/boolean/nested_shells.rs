use crate::helpers::{cut, fuse, sphere};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let outer = cut(
        &sphere(Pnt::new(0.0, 0.0, 0.0), 10.0)?,
        &sphere(Pnt::new(1.0, 0.0, 0.0), 8.0)?,
    )?;
    let middle = cut(
        &sphere(Pnt::new(1.0, 1.0, 0.0), 6.0)?,
        &sphere(Pnt::new(1.0, 1.0, 1.0), 4.0)?,
    )?;
    let both = fuse(&outer, &middle)?;
    fuse(&both, &sphere(Pnt::new(1.0, 1.5, 1.5), 2.0)?)
}
