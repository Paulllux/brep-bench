use crate::helpers::*;
use crate::Refusal;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::Shape;

const SIZE: (f64, f64, f64) = (10.0, 8.0, 6.0);
const SHRINKAGE: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let solid = box_from_origin(SIZE.0, SIZE.1, SIZE.2)?;
    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &solid,
        -SHRINKAGE,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to shrink the box".into());
    }
    Ok(maker.shape().clone())
}
