use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Pnt, D};
use occt_topo::Shape;

const RADIUS: f64 = 3.0;
const BOTTOM: f64 = 3.0;
const HEIGHT: f64 = 4.0;

pub fn build() -> Result<Shape, Refusal> {
    cylinder(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, BOTTOM), D::Z, D::X),
        RADIUS,
        HEIGHT,
    )
}
