use crate::helpers::*;
use crate::Refusal;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;
const GROWTH: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let solid = cylinder_z(RADIUS, HEIGHT)?;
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
        return Err("MakeOffsetShape declined to grow the cylinder".into());
    }
    Ok(maker.shape().clone())
}
