//! The block on the rectangle from (−12, −8, 0) to (12, 8, 0), 20 tall, its four sides drafted 15°
//! about its floor (SolidCraft's Draft, `draft`, pull +z), shrunk by 4 until its top closes to a
//! ridge: SolidCraft's offset of the whole solid inward (`offset_solid`, rounded).
use super::drafted_block_shrunk::drafted_block;
use crate::solids::*;

pub fn build() -> R<Body> {
    solidcraft_kernel::offset_solid(&drafted_block(12.0, 8.0, 20.0, 15.0)?, -4.0, true)
}
