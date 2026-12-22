//! A wheel carried along a spline, cutting with its rim.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid, and the curve along which the ring touches what it sweeps \
         moves over it as the curve's curvature changes, so no fixed split of its torus sweeps \
         without folding; the groove's wall is the envelope of the ring, which occt cannot find"
            .into(),
    ))
}
