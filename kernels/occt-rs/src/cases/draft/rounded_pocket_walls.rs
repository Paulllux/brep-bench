use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Dir, Pnt};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_from_origin(40.0, 30.0, 15.0)?;
    let pocket = rounded_box_z(Pnt::new(8.0, 8.0, 5.0), Pnt::new(32.0, 22.0, 16.0), 4.0)?;
    let part = cut(&block, &pocket)?;
    let walls = box_sides(&part, (8.0, 8.0, 5.0), (32.0, 22.0, 15.0), 4.0)?;
    draft_faces(&part, &walls, 5.0, Pnt::new(0.0, 0.0, 5.0), Dir::DZ)
}
