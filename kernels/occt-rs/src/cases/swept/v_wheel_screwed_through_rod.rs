use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal::from(
        "occt has no sweep of a solid along a screw motion: BRepOffsetAPI_MakePipe \
         along a helix takes no solid and stops on the wheel's conical faces \
         (BRepFill_Sweep::BuildEdge), and the groove's flanks are the envelopes of the \
         screwed cones, along characteristic curves that are none of the wheel's \
         edges, which occt has no operation to find",
    ))
}
