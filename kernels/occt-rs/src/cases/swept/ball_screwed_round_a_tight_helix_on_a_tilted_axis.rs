//! A ball screwed round a helix tighter than itself, about a tilted axis.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid, and the tube it would pipe about the helix \
         folds through itself where the helix turns tighter than the ball (radius \
         1.65 against 2); occt's Booleans take no self-intersecting solid and it has \
         no operation to trim a sweep where it folds"
            .into(),
    ))
}
