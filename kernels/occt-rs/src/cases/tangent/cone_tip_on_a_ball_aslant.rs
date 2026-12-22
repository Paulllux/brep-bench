use crate::helpers::{cone, fuse, sphere};
use crate::Refusal;
use occt_gp::{gp, Ax2, Dir, Pnt};
use occt_topo::Shape;

const BALL: f64 = 2.0;
const RADIUS: f64 = 5.0;
const LENGTH: f64 = 8.0;

pub fn build() -> Result<Shape, Refusal> {
    let c = cone(
        Ax2::from_pnt_dir(gp::ORIGIN, Dir::new(1.0, -0.3, 6.0)?),
        0.0,
        RADIUS,
        LENGTH,
    )?;
    let ball = sphere(Pnt::new(0.0, 0.0, -BALL), BALL)?;
    fuse(&c, &ball)
}
