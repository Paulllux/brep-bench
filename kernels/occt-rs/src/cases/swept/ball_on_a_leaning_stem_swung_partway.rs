//! A ball on a leaning stem swung partway into a ring sector.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid: it turns faces, and the stem's side, whose \
         axis runs past the turn's without meeting it, touches what it sweeps along a \
         curve that is no section of it by a plane, which occt has no operation to find"
            .into(),
    ))
}
