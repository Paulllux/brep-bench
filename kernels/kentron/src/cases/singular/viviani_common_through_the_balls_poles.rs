//! Viviani's solid turned a quarter turn about the z axis: a ball of radius 10 about the origin and
//! a solid cylinder of radius 5 about the line x = 0, y = 5, from z = −12 to z = 12, whose wall
//! touches the sphere from inside at (0, 10, 0). Their common part. Viviani's curve runs through
//! the ball's poles, (0, 0, ±10): the ball's poles are on the z axis and its seam on the half plane
//! y = 0, x > 0, through (10, 0, 0); the cylinder's seam is on the line x = 0, y = 0, on the side
//! of its wall away from (0, 10, 0).
use crate::bench::p;
use kentron::boolean;
use kentron::math::{Direction, Frame};
use kentron::primitives::{Cylinder, Sphere};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    // a revolved surface's seam is on its frame's x axis
    let ball = Sphere::new(10.0).with_frame(Frame::new(p(0.0, 0.0, 0.0), Direction::Z, Direction::X)).build(m)?;
    let toward_center = Direction::new(0.0, -1.0, 0.0);
    let cylinder = Cylinder::new(5.0, 24.0)
        .with_frame(Frame::new(p(0.0, 5.0, -12.0), Direction::Z, toward_center))
        .build(m)?;
    boolean::intersection(m, ball, cylinder)
}
