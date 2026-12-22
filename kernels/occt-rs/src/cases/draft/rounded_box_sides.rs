use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Dir, Pnt};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let bx = rounded_box_z(Pnt::new(0.0, 0.0, 0.0), Pnt::new(30.0, 20.0, 10.0), 4.0)?;
    let sides = box_sides(&bx, (0.0, 0.0, 0.0), (30.0, 20.0, 10.0), 4.0)?;
    draft_faces(&bx, &sides, 5.0, Pnt::new(0.0, 0.0, 0.0), Dir::DZ)
}
