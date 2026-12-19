//! The Meissner body of `boolean/meissner-body-round-a-corner` grown by 1, every point within 1
//! of it: SolidCraft's offset of the whole solid (`offset_solid`), its convex edges rounded.
//! (The kernel refuses it, the offset of the lemon's face neither proved regular nor proved to
//! fold; it refuses the lemon alone the same way.)
use crate::cases::boolean::meissner_body_round_a_corner::meissner;
use crate::solids::*;

pub fn build() -> R<Body> {
    solidcraft_kernel::offset_solid(&meissner(&[(0, 1), (0, 2), (0, 3)])?, 1.0, true)
}
