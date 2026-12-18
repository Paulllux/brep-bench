//! The Meissner body of width 10 with the three edges of the face ABC rounded, built as
//! `boolean/meissner-body-round-a-corner` builds it: each rounded edge's wedge, less its lemon,
//! cut from the Reuleaux tetrahedron.
use crate::cases::boolean::meissner_body_round_a_corner::meissner;
use crate::solids::*;

pub fn build() -> R<Body> {
    meissner(&[(0, 1), (1, 2), (2, 0)])
}
