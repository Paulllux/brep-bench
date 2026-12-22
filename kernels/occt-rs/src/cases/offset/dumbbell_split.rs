use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::Shape;

const OUTLINE: [[f64; 2]; 12] = [
    [0.0, 0.0],
    [10.0, 0.0],
    [10.0, 4.0],
    [14.0, 4.0],
    [14.0, 0.0],
    [24.0, 0.0],
    [24.0, 10.0],
    [14.0, 10.0],
    [14.0, 6.0],
    [10.0, 6.0],
    [10.0, 10.0],
    [0.0, 10.0],
];

pub fn build() -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = OUTLINE.iter().map(|&[x, y]| Pnt::new(x, y, 0.0)).collect();
    let face = polygon_face(&pts)?;
    let solid = extrude(face.as_shape(), Vec3::new(0.0, 0.0, 6.0))?;

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &solid,
        -1.5,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to shrink and split the dumbbell".into());
    }
    Ok(maker.shape().clone())
}
