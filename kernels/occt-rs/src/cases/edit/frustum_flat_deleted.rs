use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let body = cut(
        &frustum_z((0.0, 0.0, 0.0), 6.0, 3.0, 20.0)?,
        &box_corners(Pnt::new(-7.0, -7.0, -1.0), Pnt::new(7.0, -4.0, 21.0))?,
    )?;
    let flat = nearest_face(&body, Pnt::new(0.0, -4.0, 5.0))?;
    defeature(&body, &[flat])
}
