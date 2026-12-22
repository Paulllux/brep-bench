//! A coil spring pushed aslant through a plate.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid: it slides faces, and the spring's pipe surface \
         touches what it sweeps along its silhouette seen along the push, a curve on \
         the B-spline sheet with no closed form, which occt has no operation to find"
            .into(),
    ))
}
