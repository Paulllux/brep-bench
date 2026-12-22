use crate::helpers::{cone, cut};
use crate::Refusal;
use occt_gp::{gp, Ax2};
use occt_topo::Shape;

const RADIUS: f64 = 0.00075;
const WIDER: f64 = 0.0007575;
const HEIGHT: f64 = 0.0015;

pub fn build() -> Result<Shape, Refusal> {
    let first = cone(Ax2::from_pnt_dir(gp::ORIGIN, gp::DZ), WIDER, 0.0, HEIGHT)?;
    let second = cone(Ax2::from_pnt_dir(gp::ORIGIN, gp::DZ), RADIUS, 0.0, HEIGHT)?;
    cut(&first, &second)
}
