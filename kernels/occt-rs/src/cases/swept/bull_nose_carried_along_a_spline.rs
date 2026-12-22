//! A leaning bull-nose mill carried along a spline.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid, and the curve along which the leaning mill \
         touches what it sweeps moves over it as the curve's curvature changes, so no \
         fixed split of its faces sweeps without folding; the groove's wall is the \
         envelope of the mill, which occt cannot find"
            .into(),
    ))
}
