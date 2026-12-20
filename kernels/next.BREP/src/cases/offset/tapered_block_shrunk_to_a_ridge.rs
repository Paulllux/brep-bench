//! The block on the rectangle from (−12, −8, 0) to (12, 8, 0), 20 tall, its four sides leaning 15° in
//! toward its middle as they rise, shrunk by 4: its top closes to a ridge 8 long.
//!
//! The block is the kernel's box with its four sides drafted for the pull +z about the floor.
use crate::solids::draft::walls;
use crate::solids::offset::parallel;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{draft_faces, make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let block = make_box_brep(p(-12.0, -8.0, 0.0), 2.0 * 12.0, 2.0 * 8.0, 20.0)?;
    let sides = walls(&block, |_| true)?;
    let drafted = draft_faces(&block, &sides, p(0.0, 0.0, 1.0), p(0.0, 0.0, 0.0), 15.0f64.to_radians())?;
    Ok(parallel(&drafted, -4.0)?)
}
