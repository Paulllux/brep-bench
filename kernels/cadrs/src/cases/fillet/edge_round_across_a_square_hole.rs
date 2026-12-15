//! A block from the origin to (40, 30, 20) with a square hole right through it along z, from (16, 2) to
//! (24, 10); then the edge where its front, y = 0, meets its top rounded to radius 6, the round running
//! on across the hole's mouth.
use crate::bench::{block, cut, p3};
use crate::shared::fillet::fillet;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Pick};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let b = block(k, p3(0.0, 0.0, 0.0), p3(40.0, 30.0, 20.0))?;
    let hole = block(k, p3(16.0, 2.0, -1.0), p3(24.0, 10.0, 21.0))?;
    let holed = cut(k, b, hole)?;
    let edge = k.edge_at(holed, p3(20.0, 0.0, 20.0))?;
    fillet(k, holed, &[edge], 6.0)
}
