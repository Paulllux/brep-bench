//! The box from the origin to (30, 20, 12), its corner at the origin cut off by the plane through
//! (12, 0, 0), (0, 8, 0) and (0, 0, 4), shrunk by 3: the cut the same triangle at half its size.
//!
//! The block is the kernel's box split by the cut's plane, the piece away from the origin kept.
use crate::solids::offset::parallel;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_box_brep, split_solid_by_plane, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let block = make_box_brep(p(0.0, 0.0, 0.0), 30.0, 20.0, 12.0)?;
    let (_corner, kept) = split_solid_by_plane(&block, p(12.0, 0.0, 0.0), p(1.0 / 12.0, 1.0 / 8.0, 1.0 / 4.0))?;
    Ok(parallel(&kept, -3.0)?)
}
