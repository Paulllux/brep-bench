use crate::helpers::{common, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const RADIUS: f64 = 0.00075;
const HEIGHT: f64 = 0.0015;
const SLIDE: f64 = 0.000015;

pub fn build() -> Result<Shape, Refusal> {
    let first = cylinder(Ax2::from_pnt_dir(gp::ORIGIN, gp::DZ), RADIUS, HEIGHT)?;
    let second = cylinder(
        Ax2::from_pnt_dir(Pnt::new(SLIDE, 0.0, 0.0), gp::DZ),
        RADIUS,
        HEIGHT,
    )?;
    common(&first, &second)
}
