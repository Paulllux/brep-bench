//! A rod grooved by a leaning V wheel turned once round it.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid: it turns faces, and the wheel's flanks, whose axis runs \
         past the turn's, touch what they sweep along curves that are no plane sections of them, \
         which occt has no operation to find"
            .into(),
    ))
}
