use crate::helpers::{box_corners, cylinder, fuse};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const RADIUS: f64 = 10.0;
const HALF_LENGTH: f64 = 20.0;
const HALF_SIDE: f64 = 3.0;
const SKETCH_Z: f64 = 15.0;

pub fn build() -> Result<Shape, Refusal> {
    let cyl = cylinder(
        Ax2::from_pnt_dir(Pnt::new(-HALF_LENGTH, 0.0, 0.0), gp::DX),
        RADIUS,
        2.0 * HALF_LENGTH,
    )?;
    // Pad extruded down to the cylinder's axis z = 0; union trims it at the cylinder surface.
    let pad = box_corners(
        Pnt::new(-HALF_SIDE, -HALF_SIDE, 0.0),
        Pnt::new(HALF_SIDE, HALF_SIDE, SKETCH_Z),
    )?;
    fuse(&cyl, &pad)
}
