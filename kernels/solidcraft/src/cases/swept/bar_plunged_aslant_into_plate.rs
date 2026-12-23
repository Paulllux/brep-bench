//! A plate, the box from (0, −5, 0) to (20, 5, 4), with a pocket cut into its underside by a bar of
//! square section stood on a corner (6 ≤ x ≤ 14 and |y| + |z + 6| ≤ 1) slid without turning by 8
//! along (0.3, 0, √0.91), stopping inside the plate.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the plate less everything the bar,
//! its section extruded along x, passes through under the slide.
use crate::solids::*;

pub fn build() -> R<Body> {
    let plate = block((0.0, -5.0, 0.0), (20.0, 5.0, 4.0))?;
    // the section, in (y, z), on the plane x = 6
    let end = Plane { origin: v3(6.0, 0.0, 0.0), x: Vec3::Y, y: Vec3::Z };
    let section = polygon(&[(0.0, -7.0), (1.0, -6.0), (0.0, -5.0), (-1.0, -6.0)]);
    let bar = extrude(&end, section, 0.0, 8.0)?;
    cut(&plate, &slid(&bar, v3(0.3, 0.0, 0.91f64.sqrt()) * 8.0)?)
}
