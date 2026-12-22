//! A drilled block's top face moved up by 6, the sides and the hole's wall running on to meet it.
//!
//! The kernel moves no face of a solid. Every face beside the top is square to it, so what the top
//! sweeps along its normal is what the move adds.
use crate::helpers::{box_corners, drilled, extrude, face_through, fuse};
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(40.0, 30.0, 10.0))?;
    let block = drilled(&block, 20.0, 15.0, 5.0, -1.0, 11.0)?;
    let top = face_through(&block, Pnt::new(5.0, 5.0, 10.0))?;
    let added = extrude(top.as_shape(), Vec3::new(0.0, 0.0, 6.0))?;
    fuse(&block, &added)
}
