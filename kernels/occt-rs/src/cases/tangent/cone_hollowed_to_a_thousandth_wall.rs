use crate::helpers::{cone, cut};
use crate::Refusal;
use occt_gp::{gp, Ax2};
use occt_topo::Shape;

const OUTER: f64 = 5.0;
const INNER: f64 = 4.999;
const HEIGHT: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let outer = cone(Ax2::from_pnt_dir(gp::ORIGIN, gp::DZ), OUTER, 0.0, HEIGHT)?;
    let inner = cone(Ax2::from_pnt_dir(gp::ORIGIN, gp::DZ), INNER, 0.0, HEIGHT)?;
    cut(&outer, &inner)
}
