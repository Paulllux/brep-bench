use crate::helpers::{box_corners, common, sphere};
use crate::Refusal;
use occt_gp::{gp, Pnt};
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 1e-4;

pub fn build() -> Result<Shape, Refusal> {
    let ball = sphere(gp::ORIGIN, RADIUS)?;
    let ext = 2.0 * RADIUS;
    let above = box_corners(
        Pnt::new(-ext, -ext, RADIUS - HEIGHT),
        Pnt::new(ext, ext, ext),
    )?;
    common(&ball, &above)
}
