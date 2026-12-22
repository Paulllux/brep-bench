use crate::helpers::{common, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2, Dir, Pnt};
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;

const RADIUS: f64 = 10.0;
const CYLINDER_RADIUS: f64 = RADIUS / 2.0;
const HALF_HEIGHT: f64 = 12.0;

pub fn build() -> Result<Shape, Refusal> {
    let away = Dir::new(-1.0, 0.0, 0.0)?;
    let ball = MakeOneAxis::sphere_axes(Ax2::new(gp::ORIGIN, gp::DY, away)?, RADIUS)
        .solid()?
        .into_shape();
    let foot = Pnt::new(CYLINDER_RADIUS, 0.0, -HALF_HEIGHT);
    let cyl = cylinder(
        Ax2::new(foot, gp::DZ, away)?,
        CYLINDER_RADIUS,
        2.0 * HALF_HEIGHT,
    )?;
    common(&ball, &cyl)
}
