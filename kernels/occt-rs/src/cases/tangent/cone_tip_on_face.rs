use crate::helpers::{box_corners, cone, fuse};
use crate::Refusal;
use occt_gp::{gp, Pnt};
use occt_topo::Shape;

const HALF_WIDTH: f64 = 10.0;
const BLOCK_HEIGHT: f64 = 10.0;
const CONE_RADIUS: f64 = 5.0;
const CONE_HEIGHT: f64 = 15.0;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(
        Pnt::new(-HALF_WIDTH, -HALF_WIDTH, 0.0),
        Pnt::new(HALF_WIDTH, HALF_WIDTH, BLOCK_HEIGHT),
    )?;
    let c = cone(gp::XOY, 0.0, CONE_RADIUS, CONE_HEIGHT)?;
    fuse(&block, &c)
}
