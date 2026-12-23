//! The L (0, 0), (24, 0), (24, 8), (6, 8), (6, 20), (0, 20) with the window from (12, 2) to (20, 6),
//! in the plane z = 0, carried without turning along (5, 9, 12): the kernel's sweep along a straight
//! path, its section kept parallel to itself.
use crate::solids::*;
use solidcraft_kernel::{sweep_with, PathSeg, SweepOptions, SweepOrientation};

pub fn build() -> R<Body> {
    let mut l = polygon(&[(0.0, 0.0), (24.0, 0.0), (24.0, 8.0), (6.0, 8.0), (6.0, 20.0), (0.0, 20.0)]);
    l.holes.push(rect(12.0, 2.0, 20.0, 6.0).outer.reversed());
    let path = [PathSeg::Line { a: Vec3::ZERO, b: v3(5.0, 9.0, 12.0) }];
    let parallel = SweepOptions { orientation: SweepOrientation::Parallel, ..SweepOptions::default() };
    sweep_with(&Plane::XY, &l, &path, &parallel)
}
