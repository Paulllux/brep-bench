//! A plate, the box from (0, −5, 0) to (20, 5, 4), with a pocket cut into its underside by a drum,
//! the solid cylinder of radius 2 about the line y = 0, z = −5 from x = 6 to x = 14, slid without
//! turning by 8 along (0.3, 0, √0.91), stopping inside the plate.
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the plate less everything the drum
//! passes through under the slide.
use crate::solids::*;

pub fn build() -> R<Body> {
    let plate = block((0.0, -5.0, 0.0), (20.0, 5.0, 4.0))?;
    let drum = solidcraft_kernel::cylinder(v3(6.0, 0.0, -5.0), Vec3::X, 2.0, 8.0)?;
    cut(&plate, &slid(&drum, v3(0.3, 0.0, 0.91f64.sqrt()) * 8.0)?)
}
