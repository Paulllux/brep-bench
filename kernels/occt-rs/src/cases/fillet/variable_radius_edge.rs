//! A cube with one edge rounded from radius 1 at the bottom to radius 2 at the top (linear radius).
//!
//! `occt_fillet::MakeFillet::add_variable` implements OCCT's `Add(R1, R2, E)` cubic `Law_S`
//! S-curve radius law (matching OCCT 8.0.2), whereas a linear radius profile requires the
//! `Add(ParAndRad, E)` linear-interpolation overload not yet exposed in `occt-fillet`.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "MakeFillet::add_variable uses OCCT's cubic Law_S radius law; linear ParAndRad radius interpolation is not yet exposed".into(),
    ))
}
