use crate::Refusal;
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;
use std::f64::consts::FRAC_PI_2;

const RADIUS: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    Ok(MakeOneAxis::sphere_lat(RADIUS, 0.0, FRAC_PI_2)?
        .solid()?
        .into_shape())
}
