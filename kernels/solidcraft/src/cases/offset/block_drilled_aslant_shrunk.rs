//! The box from the origin to (40, 30, 20), drilled right through by a hole of diameter 8 whose
//! axis passes through (20, 15, 10) leaning 30° from the z axis toward +x, shrunk by 3/2: every
//! point at least 3/2 inside it, SolidCraft's offset of the whole solid inward (`offset_solid`,
//! rounded).
use crate::solids::*;

pub fn build() -> R<Body> {
    let centre = v3(20.0, 15.0, 10.0);
    let box_ = block((0.0, 0.0, 0.0), (40.0, 30.0, 20.0))?;
    // the drill on the vertical through the centre, running well past the top and the bottom,
    // turned 30° about the y axis through the centre: z toward +x
    let drill = zcyl(20.0, 15.0, 4.0, -20.0, 40.0)?;
    let drill = solidcraft_kernel::transform(&drill, Vec3::ZERO, centre, Vec3::Y, 30f64.to_radians())?;
    solidcraft_kernel::offset_solid(&cut(&box_, &drill)?, -1.5, true)
}
