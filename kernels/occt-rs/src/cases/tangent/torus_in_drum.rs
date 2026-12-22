use crate::helpers::{cylinder, fuse, torus};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const MAJOR: f64 = 10.0;
const MINOR: f64 = 3.0;
const DRUM_RADIUS: f64 = 13.0;
const DRUM_HALF_HEIGHT: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let t = torus(gp::XOY, MAJOR, MINOR)?;
    let drum = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -DRUM_HALF_HEIGHT), gp::DZ),
        DRUM_RADIUS,
        2.0 * DRUM_HALF_HEIGHT,
    )?;
    fuse(&t, &drum)
}
