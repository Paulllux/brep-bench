//! A helical groove milled by a drum leaning to the screw's axis.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid: it carries faces along a screw, and the \
         leaning drum's side touches what it sweeps along curves that are no plane \
         sections of it, which occt has no operation to find"
            .into(),
    ))
}
