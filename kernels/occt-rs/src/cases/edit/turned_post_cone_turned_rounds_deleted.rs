//! Turned post cone turned rounds deleted. A direct edit that deletes faces, which the kernel cannot do.
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal::from(
        "occt-rs has no face deletion (no BRepAlgoAPI_Defeaturing): it cannot take faces out of a \
         solid and close the gap with the faces round them, each run on along its own surface",
    ))
}
