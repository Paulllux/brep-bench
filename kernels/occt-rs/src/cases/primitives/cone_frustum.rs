use crate::Refusal;
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;

const BASE_RADIUS: f64 = 5.0;
const TOP_RADIUS: f64 = 2.0;
const HEIGHT: f64 = 6.0;

pub fn build() -> Result<Shape, Refusal> {
    Ok(MakeOneAxis::cone(BASE_RADIUS, TOP_RADIUS, HEIGHT)?
        .solid()?
        .into_shape())
}
