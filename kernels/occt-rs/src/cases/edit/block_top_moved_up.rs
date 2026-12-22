use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(40.0, 30.0, 10.0))?;
    let block = drilled(&block, 20.0, 15.0, 5.0, -1.0, 11.0)?;
    let top = nearest_face(&block, Pnt::new(5.0, 5.0, 10.0))?;
    move_faces(&block, &[(top, 6.0)])
}
