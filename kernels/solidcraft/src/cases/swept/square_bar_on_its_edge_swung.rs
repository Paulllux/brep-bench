//! The solid a square bar fills as it is swung a quarter turn about the z axis, right-handed: the
//! prism from z = 0 to 3 on the square with corners (4, 0), (6, 2), (8, 0) and (6, −2).
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the bar, its square extruded, under
//! the turn.
use crate::solids::*;

pub fn build() -> R<Body> {
    let level = Plane { origin: Vec3::ZERO, x: Vec3::X, y: Vec3::Y };
    let bar = extrude(&level, polygon(&[(4.0, 0.0), (6.0, -2.0), (8.0, 0.0), (6.0, 2.0)]), 0.0, 3.0)?;
    swung(&bar, 0.0, 90.0)
}
