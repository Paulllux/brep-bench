//! A ring pushed into a block at so steep a lean its inner outline folds.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid: it slides faces, and the leaning ring touches what it \
         sweeps along curves that are none of its circles and no plane sections of it, which \
         occt has no operation to find"
            .into(),
    ))
}
