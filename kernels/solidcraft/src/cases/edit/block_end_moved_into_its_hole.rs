//! A block, the box from the origin to (40, 30, 10), drilled right through along z by a hole of
//! radius 5 on the vertical line through (30, 15); then its end face, x = 40, moved 12 back into
//! the block to x = 28, across the hole 2 short of its axis: the hole opens into a notch through
//! the end, and the hole's wall beyond x = 28 goes with the end.
use crate::shared::edit::{drilled_box, move_faces};
use crate::Refusal;
use solidcore_ops::Body;

pub fn build() -> Result<Body, Refusal> {
    let block = drilled_box([40.0, 30.0, 10.0], 30.0, 15.0, 5.0)?;
    // the end, by a point on it; back into the block is against its outward normal
    move_faces(&block, &[[40.0, 5.0, 5.0]], -12.0)?;
    Ok(block)
}
