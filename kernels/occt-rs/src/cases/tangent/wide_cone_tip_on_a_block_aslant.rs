use crate::helpers::{box_corners, cone, fuse};
use crate::Refusal;
use occt_gp::{gp, Ax2, Dir, Pnt};
use occt_topo::Shape;

const RADIUS: f64 = 3.0;
const LENGTH: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(-10.0, -10.0, -4.0), Pnt::new(10.0, 10.0, 0.0))?;
    let c = cone(
        Ax2::from_pnt_dir(gp::ORIGIN, Dir::new(1.0, 0.3, 3.0)?),
        0.0,
        RADIUS,
        LENGTH,
    )?;
    fuse(&block, &c)
}
