use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt, D};
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const HOLE_RADIUS: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    // Sphere poles lie on the line along (3, 0, 4), at (3, 0, 4) and (-3, 0, -4).
    let ball = MakeOneAxis::sphere_axes(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), Dir::new(3.0, 0.0, 4.0)?),
        RADIUS,
    )
    .solid()?
    .into_shape();
    let drill = cylinder(
        Ax2::from_pnt_d(Pnt::new(0.0, 0.0, -2.0 * RADIUS), D::Z),
        HOLE_RADIUS,
        4.0 * RADIUS,
    )?;
    cut(&ball, &drill)
}
