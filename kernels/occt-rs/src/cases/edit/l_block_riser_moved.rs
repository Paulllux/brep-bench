//! An L-shaped block's riser moved out by 10, the faces beside it running on to meet it.
//!
//! The kernel moves no face of a solid. Every face beside the riser is square to it, so what the
//! riser sweeps along its normal is what the move adds.
use crate::helpers::{extrude, face_through, fuse, polygon_face, unify};
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let profile = polygon_face(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(40.0, 0.0, 0.0),
        Pnt::new(40.0, 0.0, 10.0),
        Pnt::new(15.0, 0.0, 10.0),
        Pnt::new(15.0, 0.0, 30.0),
        Pnt::new(0.0, 0.0, 30.0),
    ])?;
    let block = extrude(profile.as_shape(), Vec3::new(0.0, 20.0, 0.0))?;
    let riser = face_through(&block, Pnt::new(15.0, 10.0, 20.0))?;
    let added = extrude(riser.as_shape(), Vec3::new(10.0, 0.0, 0.0))?;
    unify(&fuse(&block, &added)?)
}
