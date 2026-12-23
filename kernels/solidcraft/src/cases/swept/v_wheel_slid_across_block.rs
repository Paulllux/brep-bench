//! A block, the box from (0, −5, 0) to (20, 5, 10), with a V groove cut across its top by a wheel
//! with a sharp rim: the solid of revolution about the line through (−8, 0, 14) along y of the
//! triangle with corners (y, z) = (0, 8), (−3 tan 30°, 11) and (3 tan 30°, 11) on x = −8, slid
//! without turning along x by 36.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the block less everything the wheel,
//! the triangle revolved about its axis, passes through under the slide.
use crate::solids::*;

pub fn build() -> R<Body> {
    let stock = block((0.0, -5.0, 0.0), (20.0, 5.0, 10.0))?;
    // the triangle in (y, z) on the plane x = −8, turned about the line z = 14 along y
    let w = 3.0 * 30f64.to_radians().tan();
    let triangle = polygon(&[(0.0, 8.0), (w, 11.0), (-w, 11.0)]);
    let plane = Plane { origin: v3(-8.0, 0.0, 0.0), x: Vec3::Y, y: Vec3::Z };
    let wheel =
        one(solidcraft_kernel::revolve(&plane, &[triangle], v2(0.0, 14.0), Vec2::X, std::f64::consts::TAU)?)?;
    cut(&stock, &slid(&wheel, v3(36.0, 0.0, 0.0))?)
}
