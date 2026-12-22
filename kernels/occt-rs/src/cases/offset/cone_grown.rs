use crate::Refusal;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;

const BASE_RADIUS: f64 = 3.0;
const HEIGHT: f64 = 4.0;
const GROWTH: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let solid = MakeOneAxis::cone(BASE_RADIUS, 0.0, HEIGHT)?
        .solid()?
        .into_shape();
    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &solid,
        GROWTH,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the cone".into());
    }
    Ok(maker.shape().clone())
}
