//! A groove that crosses itself: a bull-nose mill run round a looping spline.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid, and where the curve turns tighter than the \
         mill (radius 1.79 against 2) the sheet the mill's inner side sweeps along it \
         folds through itself; occt's Booleans take no self-intersecting solid and it \
         has no operation to trim a sweep where it folds"
            .into(),
    ))
}
