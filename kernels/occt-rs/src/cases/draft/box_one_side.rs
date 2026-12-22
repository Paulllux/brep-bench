use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Dir, Pnt};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let bx = box_from_origin(20.0, 12.0, 10.0)?;
    let side = face_through(&bx, Pnt::new(20.0, 6.0, 5.0))?;
    draft_faces(&bx, &[side], 10.0, Pnt::new(0.0, 0.0, 0.0), Dir::DZ)
}
