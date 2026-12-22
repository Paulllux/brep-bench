use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let ring = cut(
        &cyl_z((0.0, 0.0, 8.0), 7.0, 4.0)?,
        &cyl_z((0.0, 0.0, 7.0), 4.0, 6.0)?,
    )?;
    let grooved = cut(&frustum_z((0.0, 0.0, 0.0), 6.0, 3.0, 20.0)?, &ring)?;
    let pts = [
        Pnt::new(0.0, -4.0, 10.0),
        Pnt::new(0.0, -4.5, 8.0),
        Pnt::new(0.0, -4.1, 12.0),
    ];
    let mut groove = Vec::new();
    for p in pts {
        groove.push(nearest_face(&grooved, p)?);
    }
    defeature(&grooved, &groove)
}
