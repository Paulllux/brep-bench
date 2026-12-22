use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let tube = cut(
        &cyl_z((0.0, 0.0, 0.0), 10.0, 20.0)?,
        &cyl_z((0.0, 0.0, -1.0), 4.0, 22.0)?,
    )?;
    let grooved = cut(&tube, &cyl_z((0.0, 0.0, 8.0), 6.0, 4.0)?)?;
    let pts = [
        Pnt::new(0.0, -6.0, 10.0),
        Pnt::new(0.0, -5.0, 8.0),
        Pnt::new(0.0, -5.0, 12.0),
    ];
    let mut groove = Vec::new();
    for p in pts {
        groove.push(nearest_face(&grooved, p)?);
    }
    defeature(&grooved, &groove)
}
