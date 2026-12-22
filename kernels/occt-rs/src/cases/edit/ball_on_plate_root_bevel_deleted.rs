use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let plate = cyl_z((0.0, 0.0, -2.0), 8.0, 2.0)?;
    let ball = sphere(Pnt::new(0.0, 0.0, 1.0), 3.0)?;
    let bevel = frustum_z((0.0, 0.0, 0.0), 4.0, 3.0, 1.0)?;
    let beveled = fuse(&fuse(&plate, &ball)?, &bevel)?;
    let face = nearest_face(&beveled, Pnt::new(0.0, -3.5, 0.5))?;
    defeature(&beveled, &[face])
}
