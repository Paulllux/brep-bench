use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let body = cut(
        &cyl_z((0.0, 0.0, 0.0), 5.0, 20.0)?,
        &box_corners(Pnt::new(-1.0, -6.0, 8.0), Pnt::new(1.0, -3.0, 21.0))?,
    )?;
    let pts = [
        Pnt::new(0.0, -3.0, 15.0),
        Pnt::new(1.0, -4.0, 15.0),
        Pnt::new(-1.0, -4.0, 15.0),
        Pnt::new(0.0, -4.0, 8.0),
    ];
    let mut faces = Vec::new();
    for p in pts {
        faces.push(nearest_face(&body, p)?);
    }
    defeature(&body, &faces)
}
