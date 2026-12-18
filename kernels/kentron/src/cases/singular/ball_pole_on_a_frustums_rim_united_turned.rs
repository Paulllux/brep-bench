//! A solid frustum about the z axis from radius 30 at z = 0 to radius 10 at z = 10, and a ball of
//! radius 10 centred on (0, −10, 0), on the frustum's foot, its top pole (0, −10, 10) on the
//! frustum's top rim: the two united. The ball's poles are on the vertical through its centre and
//! its seam on its side toward +x; the frustum's seam is on its side toward +x too. This is the
//! solid of `singular/ball-pole-on-a-frustums-rim-united` turned a quarter turn, the seams left
//! toward +x: the ball stands a quarter turn round from the frustum's seam.
use crate::bench::p;
use kentron::boolean;
use kentron::math::{Direction, Frame};
use kentron::primitives::{Cone, Sphere};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    // a revolved surface's seam is on its frame's x axis
    let frustum = Cone::new(30.0, 10.0, 10.0).with_frame(Frame::new(p(0.0, 0.0, 0.0), Direction::Z, Direction::X)).build(m)?;
    let ball = Sphere::new(10.0).with_frame(Frame::new(p(0.0, -10.0, 0.0), Direction::Z, Direction::X)).build(m)?;
    boolean::union(m, frustum, ball)
}
