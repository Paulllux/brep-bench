//! A solid torus about the z axis, middle circle of radius 30 and tube of radius 10, and a solid
//! cone on the line x = 0, z = 10, its base the disk of radius 10 in the plane y = 10 centred on
//! (0, 10, 10) and its apex at (0, 30, 10), on the torus's top circle: the solid common to both.
//! The torus's seam is on its side toward +x; the cone's is on its upper side, toward +z, clear of
//! the torus.
use crate::bench::p;
use kentron::boolean;
use kentron::math::{Direction, Frame};
use kentron::primitives::{Cone, Torus};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let torus = Torus::new(30.0, 10.0).with_frame(Frame::new(p(0.0, 0.0, 0.0), Direction::Z, Direction::X)).build(m)?;
    let cone = Cone::new(10.0, 0.0, 20.0).with_frame(Frame::new(p(0.0, 10.0, 10.0), Direction::Y, Direction::Z)).build(m)?;
    boolean::intersection(m, torus, cone)
}
