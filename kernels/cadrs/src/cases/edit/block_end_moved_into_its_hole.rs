//! A block from the origin to (40, 30, 10) drilled right through along z by a hole of radius 5 about the
//! vertical line through (30, 15); then its end face, x = 40, moved 12 back into the block to x = 28,
//! across the hole, which becomes a notch.
use crate::bench::{block, cut, cylinder, p3, V3};
use crate::shared::edit::offset_face;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Pick};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let b = block(k, p3(0.0, 0.0, 0.0), p3(40.0, 30.0, 10.0))?;
    let drill = cylinder(k, p3(30.0, 15.0, -1.0), V3::z(), 5.0, 12.0)?;
    let drilled = cut(k, b, drill)?;
    let end = k.face_at(drilled, p3(40.0, 15.0, 5.0))?;
    offset_face(k, drilled, end, -12.0)
}
