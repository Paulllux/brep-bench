use crate::helpers::{box_corners, cylinder, fuse};
use crate::Refusal;
use occt_gp::{gp, Ax2, Dir, Pnt};
use occt_topo::Shape;

const HALF: f64 = 5.0;
const RADIUS: f64 = 5.0;
const REACH: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_corners(
        Pnt::new(-HALF, -HALF, -HALF),
        Pnt::new(HALF, HALF, HALF),
    )?;
    let frame = Ax2::new(Pnt::new(-REACH, 0.0, 0.0), gp::DX, Dir::new(0.0, 1.0, 1.0)?)?;
    let cyl = cylinder(frame, RADIUS, 2.0 * REACH)?;
    fuse(&cube, &cyl)
}
