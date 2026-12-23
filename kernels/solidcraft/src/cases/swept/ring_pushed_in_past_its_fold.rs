//! `swept/ring-pushed-in-at-a-lean` with the ring's axis leaning 65° from upright.
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: as in that
//! case, it takes no torus slid aslant, whose outlines are none of its circles; the inner one, past
//! this lean, cusps and folds. What it lacks computed here would be geometry made outside the
//! kernel.
use super::ring_pushed_in_at_a_lean::pushed_in;
use crate::solids::*;

pub fn build() -> R<Body> {
    pushed_in(65.0)
}
