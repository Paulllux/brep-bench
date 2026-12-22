use crate::helpers::{cylinder, fuse};
use crate::Refusal;
use occt_gp::{gp, Ax2, Dir, Pnt};
use occt_topo::Shape;

const RADIUS: f64 = 7.5;
const LENGTH: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let upright = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -15.0), gp::DZ),
        RADIUS,
        LENGTH,
    )?;
    let askew = cylinder(
        Ax2::from_pnt_dir(Pnt::new(-10.0, -8.0, 5.0), Dir::new(6.0, 3.0, -1.0)?),
        RADIUS,
        LENGTH,
    )?;
    fuse(&upright, &askew)
}
