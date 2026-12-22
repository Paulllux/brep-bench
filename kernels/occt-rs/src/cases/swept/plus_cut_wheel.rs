use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal::from(
        "occt has no sweep of a solid along a pair of turns: it slides, turns about \
         one axis, or follows a path with its tangent, and the plus seen from the \
         wheel turns 5/2 as fast as the circle its centre runs on; the wheel's walls \
         are the envelope of the plus, which occt has no operation to find",
    ))
}
