use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let lower = cut(
        &cyl_z((0.0, 0.0, 7.0), 7.0, 3.0)?,
        &frustum_z((0.0, 0.0, 7.0), 6.0, 3.0, 3.0)?,
    )?;
    let upper = cut(
        &cyl_z((0.0, 0.0, 10.0), 7.0, 3.0)?,
        &frustum_z((0.0, 0.0, 10.0), 3.0, 6.0, 3.0)?,
    )?;
    let half = cut(&cyl_z((0.0, 0.0, 0.0), 5.0, 20.0)?, &lower)?;
    let grooved = cut(&half, &upper)?;
    let f1 = nearest_face(&grooved, Pnt::new(0.0, -4.0, 9.0))?;
    let f2 = nearest_face(&grooved, Pnt::new(0.0, -4.0, 11.0))?;
    defeature(&grooved, &[f1, f2])
}
