use crate::helpers::{box_corners, fuse, torus};
use crate::Refusal;
use occt_gp::{gp, Ax2, Dir, Pnt};
use occt_topo::Shape;

const MAJOR: f64 = 10.0;
const MINOR: f64 = 3.0;
const HALF_SIDE: f64 = 13.0;
const HALF_HEIGHT: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let t = torus(Ax2::new(gp::ORIGIN, gp::DZ, Dir::new(1.0, 1.0, 0.0)?)?, MAJOR, MINOR)?;
    let slab = box_corners(
        Pnt::new(-HALF_SIDE, -HALF_SIDE, -HALF_HEIGHT),
        Pnt::new(HALF_SIDE, HALF_SIDE, HALF_HEIGHT),
    )?;
    fuse(&t, &slab)
}
