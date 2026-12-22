use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let bx = box_from_origin(30.0, 20.0, 20.0)?;
    let drill = cylinder(
        Ax2::from_pnt_dir(Pnt::new(-1.0, 10.0, 10.0), Dir::DX),
        4.0,
        32.0,
    )?;
    let part = cut(&bx, &drill)?;
    let ends = [
        face_through(&part, Pnt::new(0.0, 10.0, 16.0))?,
        face_through(&part, Pnt::new(30.0, 10.0, 16.0))?,
    ];
    draft_faces(&part, &ends, 8.0, Pnt::new(0.0, 0.0, 0.0), Dir::DZ)
}
