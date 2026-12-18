//! A solid cylinder of radius 10 on the z axis from z = 0 to z = 10, and a solid cone on the line x
//! = −10, y = 0, a line of the cylinder's wall: its base of radius 5 centred on the bottom rim at
//! (−10, 0, 0), its apex on the top rim at (−10, 0, 10). The cone cut from the cylinder. The
//! cylinder's seam is on the line x = 10, y = 0, and the cone's on its side toward +x, through (−5,
//! 0, 0) on its foot.
use crate::bench::p;
use kentron::boolean;
use kentron::math::{Direction, Frame};
use kentron::primitives::{Cone, Cylinder};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    // a revolved surface's seam is on its frame's x axis
    let cylinder = Cylinder::new(10.0, 10.0).with_frame(Frame::new(p(0.0, 0.0, 0.0), Direction::Z, Direction::X)).build(m)?;
    let cone = Cone::new(5.0, 0.0, 10.0).with_frame(Frame::new(p(-10.0, 0.0, 0.0), Direction::Z, Direction::X)).build(m)?;
    boolean::difference(m, cylinder, cone)
}
