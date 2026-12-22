//! A short tapered worm thread turned once in mesh.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid under two turns about skew axes at once, and a tapered \
         thread's flanks under them are an envelope occt has no operation to find"
            .into(),
    ))
}
