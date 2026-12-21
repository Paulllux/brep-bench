//! The plate from (−20, −20, 0) to (20, 20, 10) with a countersunk hole on the z axis, a bore of
//! diameter 8 up to z = 6 and a 90° countersink widening to diameter 16 at the top, grown by 1:
//! every point within 1 of it, SolidCraft's offset of the whole solid (`offset_solid`), its convex
//! edges rounded.
use crate::solids::*;

/// The plate with its hole: the hole's outline in x and z, the bore and the countersink's cone of
/// slope 1, both run past the plate's faces, turned about the z axis and cut from the plate.
pub fn countersunk_plate() -> R<Body> {
    let plate = block((-20.0, -20.0, 0.0), (20.0, 20.0, 10.0))?;
    let drill = revolve_z(polygon(&[(0.0, -1.0), (4.0, -1.0), (4.0, 6.0), (9.0, 11.0), (0.0, 11.0)]), 360.0)?;
    cut(&plate, &drill)
}

pub fn build() -> R<Body> {
    solidcraft_kernel::offset_solid(&countersunk_plate()?, 1.0, true)
}
