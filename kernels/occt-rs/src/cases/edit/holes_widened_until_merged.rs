use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(40.0, 30.0, 8.0))?;
    let plate = drilled(&plate, 15.0, 15.0, 3.0, -1.0, 9.0)?;
    let plate = drilled(&plate, 25.0, 15.0, 3.0, -1.0, 9.0)?;
    let w1 = nearest_face(&plate, Pnt::new(15.0, 18.0, 4.0))?;
    let w2 = nearest_face(&plate, Pnt::new(25.0, 18.0, 4.0))?;
    move_faces(&plate, &[(w1, -3.0), (w2, -3.0)])
}
