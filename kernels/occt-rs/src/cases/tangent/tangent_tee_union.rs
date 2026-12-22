use crate::helpers::{cylinder, fuse};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const MAIN_RADIUS: f64 = 5.0;
const BRANCH_RADIUS: f64 = 3.0;
const BRANCH_Z: f64 = 2.0;
const LENGTH: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let main = cylinder(
        Ax2::from_pnt_dir(Pnt::new(-LENGTH / 2.0, 0.0, 0.0), gp::DX),
        MAIN_RADIUS,
        LENGTH,
    )?;
    let branch = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, -LENGTH / 2.0, BRANCH_Z), gp::DY),
        BRANCH_RADIUS,
        LENGTH,
    )?;
    fuse(&main, &branch)
}
