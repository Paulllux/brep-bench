use crate::helpers::{cut, cylinder, cylinder_z};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

const OUTER_RADIUS: f64 = 5.0;
const INNER_RADIUS: f64 = 3.0;
const LENGTH: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let body = cylinder_z(OUTER_RADIUS, LENGTH)?;
    let bore = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -1.0), gp::DZ),
        INNER_RADIUS,
        LENGTH + 2.0,
    )?;
    cut(&body, &bore)
}
