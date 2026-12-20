//! The block on the rectangle from (−20, −15, 0) to (20, 15, 0), 20 tall, its four sides drafted 3°
//! in toward its middle as they rise, shrunk by 1/2: every point at least 1/2 inside it.
//!
//! The block is the kernel's box with its four sides drafted for the pull +z about the floor.
use crate::solids::draft::walls;
use crate::solids::offset::parallel;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{draft_faces, make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let block = make_box_brep(p(-20.0, -15.0, 0.0), 2.0 * 20.0, 2.0 * 15.0, 20.0)?;
    let sides = walls(&block, |_| true)?;
    let drafted = draft_faces(&block, &sides, p(0.0, 0.0, 1.0), p(0.0, 0.0, 0.0), 3.0f64.to_radians())?;
    Ok(parallel(&drafted, -0.5)?)
}
