//! A block from the origin to (40, 30, 10) drilled right through along z by a hole of radius 5 about the
//! vertical line through (30, 15); then its end face, x = 40, moved 12 back into the block to x = 28,
//! across the hole, which becomes a notch.
use crate::solids::boolean::cut;
use crate::solids::p;
use crate::solids::shell::face_at;
use crate::Refusal;
use brep_kernel::{make_box_brep, make_cylinder_brep, move_faces, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let block = make_box_brep(p(0.0, 0.0, 0.0), 40.0, 30.0, 10.0)?;
    let drill = make_cylinder_brep(p(30.0, 15.0, -1.0), p(0.0, 0.0, 1.0), 5.0, 12.0)?;
    let drilled = cut(&block, &drill)?;
    let end = face_at(&drilled, p(40.0, 15.0, 5.0))?;
    Ok(move_faces(&drilled, &[end], p(-12.0, 0.0, 0.0))?)
}
