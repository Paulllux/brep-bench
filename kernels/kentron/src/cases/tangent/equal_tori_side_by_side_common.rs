//! Two solid tori of middle circle radius 10 and tube radius 2 in the plane z = 0, their axes
//! upright, one about the z axis and the other about the line x = 6, y = 0: the solid common to
//! both. Both touch the planes z = ±2 along circles that cross at (3, ±√91, ±2), where the two
//! surfaces are tangent. Each torus's seam is on its side toward +x.
use crate::bench::p;
use kentron::boolean;
use kentron::math::{Direction, Frame};
use kentron::primitives::Torus;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let first = Torus::new(10.0, 2.0).with_frame(Frame::new(p(0.0, 0.0, 0.0), Direction::Z, Direction::X)).build(m)?;
    let second = Torus::new(10.0, 2.0).with_frame(Frame::new(p(6.0, 0.0, 0.0), Direction::Z, Direction::X)).build(m)?;
    boolean::intersection(m, first, second)
}
