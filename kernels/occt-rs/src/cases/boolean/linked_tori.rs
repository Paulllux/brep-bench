use crate::helpers::{fuse, torus};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let first = torus(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), gp::DZ), 3.0, 0.5)?;
    let second = torus(Ax2::from_pnt_dir(Pnt::new(3.0, 0.0, 0.0), gp::DY), 3.0, 0.5)?;
    fuse(&first, &second)
}
