//! A bull-nose mill pushed straight down into a block at a lean.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid: it slides faces, and the leaning mill's round, \
         a torus whose axis leans to the push, touches what it sweeps along a curve \
         that is none of its circles and no plane section of it, which occt has no \
         operation to find"
            .into(),
    ))
}
