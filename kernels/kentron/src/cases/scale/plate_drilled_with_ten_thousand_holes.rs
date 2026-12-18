//! A plate from (0, 0, 0) to (400, 400, 2) drilled by a 100 × 100 grid of through holes of
//! radius 1.5 at (2 + 4i, 2 + 4j): one difference of the plate with all 10000 drills.
use crate::bench::{frame, p};
use kentron::boolean::{self, Combination};
use kentron::math::Direction;
use kentron::primitives::{Cuboid, Cylinder};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let plate = Cuboid::from_corners(p(0.0, 0.0, 0.0), p(400.0, 400.0, 2.0)).build(m)?;
    let mut drills = Vec::new();
    for i in 0..100 {
        for j in 0..100 {
            let (x, y) = (2.0 + 4.0 * i as f64, 2.0 + 4.0 * j as f64);
            drills.push(Cylinder::new(1.5, 4.0).with_frame(frame(p(x, y, -1.0), Direction::Z)).build(m)?);
        }
    }
    boolean::combine(m, &[plate], &drills, Combination::Difference)
}
