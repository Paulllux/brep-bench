//! Half torus flat moved down. Its flat face moved out by 2, the torus running on to meet it.
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal::from(
        "occt-rs moves no single face of a solid (MakeOffset stops on a null offset, whatever offsets its \
         faces are given), and the torus beside the flat is not square to it, so what the flat sweeps \
         along its normal is not what the move adds",
    ))
}
