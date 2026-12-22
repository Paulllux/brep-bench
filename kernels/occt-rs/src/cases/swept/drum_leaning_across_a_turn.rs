//! A flat-end mill leaning across a turn, its rims digging past its ends.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid: it turns faces, and the drum's side, whose \
         axis runs past the turn's without meeting it, touches what it sweeps along \
         curves that are no plane sections of it, which occt has no operation to find"
            .into(),
    ))
}
