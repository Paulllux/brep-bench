//! A ball of radius 10 about the origin and a solid cylinder of radius 5 about the line x = 0,
//! y = 5, from z = −12 to 12, whose wall touches the sphere from inside at (0, 10, 0):
//! the ball less the cylinder,
//! pinched to (0, 10, 0). Viviani's curve runs through the ball's poles at (0, 0, ±10).
//! The ball is cadrs's sphere primitive, its poles on the z axis and its seam through
//! (10, 0, 0), as the case asks; the cylinder a circle extruded, its seam on the line x = 0,
//! y = 0, on the side of its wall away from (0, 10, 0).
use crate::bench::cut;
use crate::shared::singular::{viviani_ball_poled, viviani_cylinder_poled};
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let ball = viviani_ball_poled(k)?;
    let bore = viviani_cylinder_poled(k)?;
    cut(k, ball, bore)
}
