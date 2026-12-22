use crate::helpers::{cylinder, fuse, sphere};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const HALF_HEIGHT: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), RADIUS)?;
    let band = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -HALF_HEIGHT), gp::DZ),
        RADIUS,
        2.0 * HALF_HEIGHT,
    )?;
    fuse(&ball, &band)
}
