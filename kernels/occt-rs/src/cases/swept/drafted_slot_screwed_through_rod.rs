//! A rod threaded by a drafted bar of slotted section.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid: it carries faces along a screw, and the slot's \
         half cones, whose axes run past the screw's, touch what they sweep along \
         curves that are no plane sections of them, which occt has no operation to find"
            .into(),
    ))
}
