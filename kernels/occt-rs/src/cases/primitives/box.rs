use crate::helpers::box_corners;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(10.0, 20.0, 30.0))
}
