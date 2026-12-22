//! A rod threaded by a wheel whose section is an ellipse.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid: it carries faces along a screw, and the spheroid, \
         screwed about an axis its own does not share, touches what it sweeps along a curve \
         that is no plane section of it, which occt has no operation to find"
            .into(),
    ))
}
