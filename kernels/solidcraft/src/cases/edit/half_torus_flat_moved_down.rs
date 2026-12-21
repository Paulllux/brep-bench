//! The half above z = 0 of the torus about the z axis whose tube has radius 4 about the circle of
//! radius 10; then its flat face, the ring between radii 6 and 14 at z = 0, moved out by 2 along
//! -z to z = -2, the torus running on along its own surface to meet it.
use crate::bench::common;
use crate::shared::edit::move_faces;
use crate::Refusal;
use solidcore_ops::{make_box, make_torus, Body};

pub fn build() -> Result<Body, Refusal> {
    let above = make_box([-15.0, -15.0, 0.0], [30.0, 30.0, 5.0])?;
    let half = common(make_torus([0.0; 3], 10.0, 4.0)?, above)?;
    // the flat, by a point on it; down is its outward normal
    move_faces(&half, &[[7.0, 7.0, 0.0]], 2.0)?;
    Ok(half)
}
