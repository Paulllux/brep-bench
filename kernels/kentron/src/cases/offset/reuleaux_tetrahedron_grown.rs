//! The Reuleaux tetrahedron (four balls of radius 10 about the corners of the regular tetrahedron
//! of side 10, in common) grown outward by 1 with round joins: its offset by 1, arc joins.
use crate::bench::{frame, p};
use kentron::boolean;
use kentron::math::Direction;
use kentron::offset::{self, Join};
use kentron::primitives::Sphere;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let s3 = 3.0_f64.sqrt();
    let apex = p(5.0, 5.0 * s3 / 3.0, 10.0 * (2.0_f64 / 3.0).sqrt());
    let corners = [p(0.0, 0.0, 0.0), p(10.0, 0.0, 0.0), p(5.0, 5.0 * s3, 0.0), apex];
    let mut solid = Sphere::new(10.0).with_frame(frame(corners[0], Direction::Z)).build(m)?;
    for &c in &corners[1..] {
        let ball = Sphere::new(10.0).with_frame(frame(c, Direction::Z)).build(m)?;
        solid = boolean::intersection(m, solid, ball)?;
    }
    offset::shape(m, solid, 1.0, Join::Arc)
}
