use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), 5.0)?;
    let cutter = box_corners(Pnt::new(-6.0, -6.0, 3.0), Pnt::new(6.0, 6.0, 6.0))?;
    let body = cut(&ball, &cutter)?;
    let flat = nearest_face(&body, Pnt::new(1.0, 0.0, 3.0))?;
    defeature(&body, &[flat])
}
