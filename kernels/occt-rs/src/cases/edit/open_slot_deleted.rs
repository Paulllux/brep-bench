use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(20.0, 10.0, 10.0))?;
    let opened = cut(
        &block,
        &box_corners(Pnt::new(8.0, -1.0, -1.0), Pnt::new(12.0, 5.0, 11.0))?,
    )?;
    let slotted = drilled(&opened, 10.0, 5.0, 2.0, -1.0, 11.0)?;
    let pts = [
        Pnt::new(8.0, 2.0, 5.0),
        Pnt::new(12.0, 2.0, 5.0),
        Pnt::new(10.0, 7.0, 5.0),
    ];
    let mut faces = Vec::new();
    for p in pts {
        faces.push(nearest_face(&slotted, p)?);
    }
    defeature(&slotted, &faces)
}
