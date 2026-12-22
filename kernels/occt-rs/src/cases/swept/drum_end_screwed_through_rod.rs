//! A rod threaded by an end mill's flat end.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid: it carries faces along a screw, and the mill's \
         side touches what it sweeps where tan t = -x/k, a curve winding round the \
         cylinder that is no plane section of it, which occt has no operation to find"
            .into(),
    ))
}
