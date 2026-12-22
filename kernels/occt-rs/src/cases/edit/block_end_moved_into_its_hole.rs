//! A drilled block's end moved in by 12, into its hole, which it opens.
//!
//! The kernel moves no face of a solid. Every face beside the end is square to it, so what the end
//! sweeps along its normal is what the move takes away.
use crate::helpers::{box_corners, cut, drilled, extrude, face_through};
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(40.0, 30.0, 10.0))?;
    let block = drilled(&block, 30.0, 15.0, 5.0, -1.0, 11.0)?;
    let end = face_through(&block, Pnt::new(40.0, 15.0, 5.0))?;
    let removed = extrude(end.as_shape(), Vec3::new(-12.0, 0.0, 0.0))?;
    cut(&block, &removed)
}
