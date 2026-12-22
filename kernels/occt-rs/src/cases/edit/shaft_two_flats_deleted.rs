use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let one = cut(
        &cyl_z((0.0, 0.0, 0.0), 5.0, 20.0)?,
        &box_corners(Pnt::new(4.0, -6.0, -1.0), Pnt::new(6.0, 6.0, 21.0))?,
    )?;
    let body = cut(
        &one,
        &box_corners(Pnt::new(-6.0, -6.0, -1.0), Pnt::new(-4.0, 6.0, 21.0))?,
    )?;
    let f1 = nearest_face(&body, Pnt::new(4.0, 0.0, 10.0))?;
    let f2 = nearest_face(&body, Pnt::new(-4.0, 0.0, 10.0))?;
    defeature(&body, &[f1, f2])
}
