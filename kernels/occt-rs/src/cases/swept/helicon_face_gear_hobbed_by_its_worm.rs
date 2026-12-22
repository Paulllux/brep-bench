//! A helicon face gear hobbed by its worm.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid under two turns about skew axes at once (or, the thread \
         being a screw's, under a slide and a turn at once), and the face gear's flanks are the \
         envelope of the thread's, which occt has no operation to find"
            .into(),
    ))
}
