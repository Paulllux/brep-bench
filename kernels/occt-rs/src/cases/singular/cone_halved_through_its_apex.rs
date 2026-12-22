use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let cone_shape = MakeOneAxis::cone(RADIUS, 0.0, HEIGHT)?.solid()?.into_shape();
    let behind = box_corners(
        Pnt::new(-2.0 * HEIGHT, -2.0 * HEIGHT, -HEIGHT),
        Pnt::new(0.0, 2.0 * HEIGHT, 2.0 * HEIGHT),
    )?;
    cut(&cone_shape, &behind)
}
