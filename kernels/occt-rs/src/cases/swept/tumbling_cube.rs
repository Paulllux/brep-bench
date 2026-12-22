//! A cube tumbled through space.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid along a pair of turns about skew axes: it slides, turns \
         about one axis, or follows a path with a trihedron law, none of which is this tumble; \
         the boundary is the envelope of the tumbling cube, which occt has no operation to find"
            .into(),
    ))
}
