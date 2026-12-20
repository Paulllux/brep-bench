//! The block on the rectangle from (−20, −15, 0) to (20, 15, 0), its upright edges rounded to 5,
//! 15 tall, its sides drafted 5° outward as they rise (its corner rounds cones), shelled 2 thick
//! inward, open at its top.
use crate::solids::draft::{rounded_rectangle, walls};
use crate::solids::p;
use crate::solids::shell::shell;
use crate::Refusal;
use brep_kernel::{draft_faces, extrude_profile_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let floor = rounded_rectangle(-20.0, -15.0, 20.0, 15.0, 5.0, 0.0)?;
    let block = extrude_profile_brep(&floor, p(0.0, 0.0, 1.0), 15.0)?;
    let sides = walls(&block, |_| true)?;
    let tub = draft_faces(&block, &sides, p(0.0, 0.0, 1.0), p(0.0, 0.0, 0.0), -5f64.to_radians())?;
    shell(&tub, &[p(0.0, 0.0, 15.0)], 2.0)
}
