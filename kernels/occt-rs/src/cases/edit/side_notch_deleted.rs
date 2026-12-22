use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(20.0, 10.0, 10.0))?;
    let notched = drilled(&block, 10.0, 0.0, 3.0, -1.0, 11.0)?;
    let wall = nearest_face(&notched, Pnt::new(10.0, 3.0, 5.0))?;
    defeature(&notched, &[wall])
}
