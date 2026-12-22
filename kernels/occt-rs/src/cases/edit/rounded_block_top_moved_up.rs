//! Rounded block top moved up. Its top face moved up by 6, carrying its round.
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal::from(
        "occt-rs has no face deletion and moves no single face of a solid (MakeOffset stops on a null \
         offset, whatever offsets its faces are given), so the round can be neither carried up with \
         the top nor taken off and made again",
    ))
}
