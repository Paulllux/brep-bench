use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let cutter = fuse(
        &cyl_z((0.0, 0.0, 5.0), 4.0, 6.0)?,
        &frustum_z((0.0, 0.0, 4.0), 3.0, 4.0, 1.0)?,
    )?;
    let block = box_corners(Pnt::new(-10.0, -10.0, 0.0), Pnt::new(10.0, 10.0, 10.0))?;
    let beveled = cut(&block, &cutter)?;
    let face = nearest_face(&beveled, Pnt::new(0.0, -3.5, 4.5))?;
    defeature(&beveled, &[face])
}
