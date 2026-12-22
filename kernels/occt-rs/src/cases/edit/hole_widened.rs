use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(40.0, 30.0, 8.0))?;
    let plate = drilled(&plate, 20.0, 15.0, 5.0, -1.0, 9.0)?;
    let wall = nearest_face(&plate, Pnt::new(25.0, 15.0, 4.0))?;
    move_faces(&plate, &[(wall, -2.0)])
}
