use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::Shape;

const OUTLINE: [[f64; 2]; 12] = [
    [3.0, 0.0],
    [6.0, 0.0],
    [6.0, 3.0],
    [9.0, 3.0],
    [9.0, 6.0],
    [6.0, 6.0],
    [6.0, 9.0],
    [3.0, 9.0],
    [3.0, 6.0],
    [0.0, 6.0],
    [0.0, 3.0],
    [3.0, 3.0],
];
const THICKNESS: f64 = 4.0;
const SHRINKAGE: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = OUTLINE.iter().map(|&[x, y]| Pnt::new(x, y, 0.0)).collect();
    let base = polygon_face(&pts)?;
    let plate = extrude(base.as_shape(), Vec3::new(0.0, 0.0, THICKNESS))?;

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &plate,
        -SHRINKAGE,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to shrink the plus-shaped plate".into());
    }
    Ok(maker.shape().clone())
}
