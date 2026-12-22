//! A straight bevel gear's tooth space cut by its pinion.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid under two turns at once: it slides, turns about one axis, \
         or follows a path it is given, and the tooth seen from the gear turns about the pinion's \
         axis while that axis turns about the gear's; the space's flanks are the envelope of the \
         tooth's flank planes, which occt has no operation to find"
            .into(),
    ))
}
