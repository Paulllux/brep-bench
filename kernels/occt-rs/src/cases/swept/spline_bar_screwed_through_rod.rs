//! A rod threaded by a bar whose section is a spline.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid: it carries faces along a screw, and the spline bar's \
         side touches what it sweeps along a curve with no closed form, which occt has no \
         operation to find"
            .into(),
    ))
}
