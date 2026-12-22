use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal::from(
        "occt has no sweep of a solid, and the tube it would pipe about the helix \
         folds through itself where the helix turns tighter than the ball (radius \
         16.5 against 20); occt's Booleans take no self-intersecting solid and it has \
         no operation to trim a sweep where it folds",
    ))
}
