use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let hub = cut(
        &cyl_z((0.0, 0.0, 0.0), 10.0, 20.0)?,
        &cyl_z((0.0, 0.0, -1.0), 4.0, 22.0)?,
    )?;
    let body = cut(
        &hub,
        &box_corners(Pnt::new(-1.0, -5.0, -1.0), Pnt::new(1.0, 0.0, 21.0))?,
    )?;
    let pts = [
        Pnt::new(0.0, -5.0, 10.0),
        Pnt::new(1.0, -4.5, 10.0),
        Pnt::new(-1.0, -4.5, 10.0),
    ];
    let mut faces = Vec::new();
    for p in pts {
        faces.push(nearest_face(&body, p)?);
    }
    defeature(&body, &faces)
}
