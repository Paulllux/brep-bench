use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal::from(
        "occt has no sweep of a solid along a rolling motion: it slides, turns, or \
         follows a path it is given, and the rack's path seen from the blank is an \
         involute the implementation would have to build from its formula; the \
         space's involute flanks and trochoid root are the envelope of the tooth, \
         which occt has no operation to find",
    ))
}
