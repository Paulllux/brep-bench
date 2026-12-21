//! The plate of `offset/countersunk-plate-grown`, from (−20, −20, 0) to (20, 20, 10) with its
//! countersunk hole on the z axis, shrunk by 1: every point at least 1 inside it, SolidCraft's
//! offset of the whole solid inward (`offset_solid`, rounded).
use super::countersunk_plate_grown::countersunk_plate;
use crate::solids::*;

pub fn build() -> R<Body> {
    solidcraft_kernel::offset_solid(&countersunk_plate()?, -1.0, true)
}
