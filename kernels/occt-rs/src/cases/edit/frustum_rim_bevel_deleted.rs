use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let beveled = fuse(
        &frustum_z((0.0, 0.0, 0.0), 6.0, 3.5, 5.0)?,
        &frustum_z((0.0, 0.0, 5.0), 3.5, 2.0, 1.0)?,
    )?;
    let bevel = nearest_face(&beveled, Pnt::new(0.0, -2.75, 5.5))?;
    defeature(&beveled, &[bevel])
}
