//! A square bar carried round on a planet gear.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid along a planet's motion: it slides, turns about one axis, \
         or follows a path with its tangent, and the bar turns against the circle its centre \
         runs on; the walls are envelopes of its sides, which occt has no operation to find"
            .into(),
    ))
}
