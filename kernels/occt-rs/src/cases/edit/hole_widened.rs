//! A plate's hole widened from radius 5 to 7.
//!
//! The kernel offsets no single face of a solid, so the hole is drilled again, wider, on its axis.
use crate::helpers::{box_corners, drilled};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(40.0, 30.0, 8.0))?;
    let plate = drilled(&plate, 20.0, 15.0, 5.0, -1.0, 9.0)?;
    drilled(&plate, 20.0, 15.0, 5.0 + 2.0, -1.0, 9.0)
}
