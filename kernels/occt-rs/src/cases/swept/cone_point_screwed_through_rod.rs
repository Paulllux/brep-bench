//! A rod threaded by a cone's point.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid: it carries faces along a screw, and the cone \
         touches what it sweeps along a curve crossing its rulings, which the screw's \
         rise makes no plane section of it, and which occt has no operation to find"
            .into(),
    ))
}
