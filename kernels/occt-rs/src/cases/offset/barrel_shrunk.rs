use crate::Refusal;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const HALF_HEIGHT: f64 = 3.0;
const SHRINKAGE: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let latitude = (HALF_HEIGHT / RADIUS).asin();
    let barrel = MakeOneAxis::sphere_lat(RADIUS, -latitude, latitude)?
        .solid()?
        .into_shape();
    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &barrel,
        -SHRINKAGE,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to shrink the barrel".into());
    }
    Ok(maker.shape().clone())
}
