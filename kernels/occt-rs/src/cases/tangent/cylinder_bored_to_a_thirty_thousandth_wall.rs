use crate::helpers::{cut, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2};
use occt_topo::Shape;

const OUTER: f64 = 5.0;
const INNER: f64 = 4.99997;
const HEIGHT: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let outer = cylinder(Ax2::from_pnt_dir(gp::ORIGIN, gp::DZ), OUTER, HEIGHT)?;
    let inner = cylinder(Ax2::from_pnt_dir(gp::ORIGIN, gp::DZ), INNER, HEIGHT)?;
    cut(&outer, &inner)
}
