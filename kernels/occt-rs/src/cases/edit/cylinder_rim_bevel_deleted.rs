use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let beveled = fuse(
        &cyl_z((0.0, 0.0, 0.0), 6.0, 8.0)?,
        &frustum_z((0.0, 0.0, 8.0), 6.0, 4.0, 2.0)?,
    )?;
    let bevel = nearest_face(&beveled, Pnt::new(0.0, -5.0, 9.0))?;
    defeature(&beveled, &[bevel])
}
