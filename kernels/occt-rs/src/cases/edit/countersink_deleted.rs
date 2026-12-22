use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(20.0, 10.0, 10.0))?;
    let block = drilled(&block, 10.0, 5.0, 2.0, -1.0, 11.0)?;
    let countersunk = cut(&block, &frustum_z((10.0, 5.0, 8.0), 2.0, 5.0, 3.0)?)?;
    let cone_face = nearest_face(&countersunk, Pnt::new(13.0, 5.0, 9.0))?;
    defeature(&countersunk, &[cone_face])
}
