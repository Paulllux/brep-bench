//! The cube from (−20, −20, −20) to (20, 20, 20) with the ball of radius 13 about the origin taken out
//! of it, and a vent of radius 5 drilled into that void from the top, its axis through the origin
//! leaning 30° from z toward +x.
//!
//! The kernel's extrude To Next ends a hole where it leaves the material, but only one that starts
//! square to the face it enters, and this one enters aslant. So the drill is a cylinder from the
//! void's center out past the top: what of it lies in the void cuts nothing.
use crate::solids::*;

pub fn build() -> R<Body> {
    let hollow = cut(&block((-20.0, -20.0, -20.0), (20.0, 20.0, 20.0))?, &solidcraft_kernel::sphere(Vec3::ZERO, 13.0)?)?;
    let (s, c) = 30f64.to_radians().sin_cos();
    cut(&hollow, &solidcraft_kernel::cylinder(Vec3::ZERO, v3(s, 0.0, c), 5.0, 40.0)?)
}
