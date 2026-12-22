//! A ball on an arm, turned half a turn as its axis slides.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "OCCT has no sweep of a solid, and no curve for the trochoid the ball's center \
         runs along to sweep its circle on"
            .into(),
    ))
}
