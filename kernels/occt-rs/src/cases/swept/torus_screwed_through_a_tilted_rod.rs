//! A tilted rod grooved by a wheel screwed along it.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no sweep of a solid along a screw motion: BRepOffsetAPI_MakePipe along a helix \
         takes no solid and stops on the torus's face (BRepFill_Sweep::BuildEdge), and the \
         groove's wall is the envelope of the screwed torus, along a characteristic curve that \
         is none of its circles, which occt has no operation to find"
            .into(),
    ))
}
