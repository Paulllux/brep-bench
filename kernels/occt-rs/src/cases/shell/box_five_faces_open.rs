use crate::helpers::*;
use crate::Refusal;
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_topo::{Face, Shape};

const SIZE: (f64, f64, f64) = (10.0, 8.0, 6.0);
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let solid = box_from_origin(SIZE.0, SIZE.1, SIZE.2)?;
    // Every face except the bottom z = 0
    let openings: Vec<Face> = all_faces(&solid)
        .into_iter()
        .filter(|f| face_point(f).is_some_and(|p| p.z().abs() > 1e-6))
        .collect();
    if openings.len() != 5 {
        return Err("expected 5 opening faces".into());
    }
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_join(
        &solid,
        &openings,
        -THICKNESS,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() {
        return Err("MakeThickSolid declined to shell the solid".into());
    }
    Ok(maker.shape().clone())
}
