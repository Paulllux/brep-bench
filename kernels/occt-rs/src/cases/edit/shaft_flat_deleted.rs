use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let body = cut(
        &cyl_z((0.0, 0.0, 0.0), 5.0, 20.0)?,
        &box_corners(Pnt::new(-6.0, -6.0, -1.0), Pnt::new(6.0, -4.0, 21.0))?,
    )?;
    let flat = nearest_face(&body, Pnt::new(0.0, -4.0, 10.0))?;
    defeature(&body, &[flat])
}
