use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::Shape;

const OUTLINE: [[f64; 2]; 6] = [
    [0.0, 0.0],
    [20.0, 0.0],
    [20.0, 5.0],
    [5.0, 5.0],
    [5.0, 15.0],
    [0.0, 15.0],
];
const THICKNESS: f64 = 8.0;
const DISTANCE: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = OUTLINE.iter().map(|&[x, y]| Pnt::new(x, y, 0.0)).collect();
    let base = polygon_face(&pts)?;
    let plate = extrude(base.as_shape(), Vec3::new(0.0, 0.0, THICKNESS))?;

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &plate,
        DISTANCE,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Intersection,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the L-block with sharp edges".into());
    }
    Ok(maker.shape().clone())
}
