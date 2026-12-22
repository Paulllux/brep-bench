use crate::helpers::*;
use crate::Refusal;
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_topo::{Face, Shape};

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let solid = cylinder_z(RADIUS, HEIGHT)?;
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
        return Err("MakeThickSolid declined to shell the cylinder".into());
    }
    Ok(maker.shape().clone())
}
