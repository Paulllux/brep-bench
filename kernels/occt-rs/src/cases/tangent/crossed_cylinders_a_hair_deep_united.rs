use crate::helpers::{cylinder, fuse};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const HALF: f64 = 13.0;

pub fn build() -> Result<Shape, Refusal> {
    let along_x = cylinder(
        Ax2::from_pnt_dir(Pnt::new(-HALF, 0.0, 0.0), gp::DX),
        2.0,
        2.0 * HALF,
    )?;
    let along_y = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, -HALF, 7.5 - 5e-6), gp::DY),
        5.5,
        2.0 * HALF,
    )?;
    fuse(&along_x, &along_y)
}
