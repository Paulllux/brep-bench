use crate::helpers::{common, torus};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let lower = torus(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -1.0), gp::DZ), 5.0, 2.0)?;
    let upper = torus(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 1.0), gp::DZ), 5.0, 2.0)?;
    common(&lower, &upper)
}
