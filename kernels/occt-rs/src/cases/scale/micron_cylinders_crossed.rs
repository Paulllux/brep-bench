use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Pnt, D};
use occt_topo::Shape;

const RADIUS: f64 = 0.003;
const HALF_LENGTH: f64 = 0.01;

pub fn build() -> Result<Shape, Refusal> {
    let along_x = cylinder(
        Ax2::from_pnt_d(Pnt::new(-HALF_LENGTH, 0.0, 0.0), D::X),
        RADIUS,
        2.0 * HALF_LENGTH,
    )?;
    let along_y = cylinder(
        Ax2::from_pnt_d(Pnt::new(0.0, -HALF_LENGTH, 0.0), D::Y),
        RADIUS,
        2.0 * HALF_LENGTH,
    )?;
    common(&along_x, &along_y)
}
