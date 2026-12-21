//! The block of `offset/corner-cut-block-shrunk`, the box from the origin to (30, 20, 16) with its
//! corner at the origin cut off by the plane x/12 + y/8 + z/4 = 1, shrunk by 6, until the cut
//! closes to a point: SolidCraft's offset of the whole solid inward (`offset_solid`, rounded).
use super::corner_cut_block_shrunk::corner_cut_block;
use crate::solids::*;

pub fn build() -> R<Body> {
    solidcraft_kernel::offset_solid(&corner_cut_block((30.0, 20.0, 16.0))?, -6.0, true)
}
