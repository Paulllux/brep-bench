//! A box slid along the plane of its faces.

use crate::helpers::box_corners;
use crate::sweep::{slid, united};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let box_shape = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(10.0, 6.0, 4.0))?;
    united(&slid(&box_shape, (8.0, 5.0, 0.0), &[])?)
}
