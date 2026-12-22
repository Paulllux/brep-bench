use crate::helpers::{box_corners, cut, cylinder, cylinder_z, fuse};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let outer = cylinder_z(12.0, 20.0)?;
    let bore = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -1.0), gp::DZ),
        8.0,
        22.0,
    )?;
    let tube = cut(&outer, &bore)?;
    let arm = box_corners(Pnt::new(0.0, -5.0, 5.0), Pnt::new(40.0, 5.0, 15.0))?;
    let body = fuse(&tube, &arm)?;
    cut(&body, &bore)
}
