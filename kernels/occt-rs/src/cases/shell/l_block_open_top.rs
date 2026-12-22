use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_topo::{Face, Shape};

const OUTLINE: [[f64; 2]; 6] = [
    [0.0, 0.0],
    [20.0, 0.0],
    [20.0, 5.0],
    [5.0, 5.0],
    [5.0, 15.0],
    [0.0, 15.0],
];
const HEIGHT: f64 = 8.0;
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = OUTLINE.iter().map(|&[x, y]| Pnt::new(x, y, 0.0)).collect();
    let base = polygon_face(&pts)?;
    let solid = extrude(base.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let openings: Vec<Face> = all_faces(&solid)
        .into_iter()
        .filter(|f| face_point(f).is_some_and(|p| (p.z() - HEIGHT).abs() < 1e-6))
        .collect();
    if openings.len() != 1 {
        return Err("expected 1 top face".into());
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
        return Err("MakeThickSolid declined to shell the L-block".into());
    }
    Ok(maker.shape().clone())
}
