use crate::helpers::*;
use crate::Refusal;
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_prim::api::MakeOneAxis;
use occt_topo::{Face, Shape};

const BASE_RADIUS: f64 = 6.0;
const HEIGHT: f64 = 8.0;
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let solid = MakeOneAxis::cone(BASE_RADIUS, 0.0, HEIGHT)?
        .solid()?
        .into_shape();
    let openings: Vec<Face> = all_faces(&solid)
        .into_iter()
        .filter(|f| face_point(f).is_some_and(|p| p.z().abs() < 1e-6))
        .collect();
    if openings.len() != 1 {
        return Err("expected 1 base face".into());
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
        JoinType::Intersection,
        false,
    );
    if !maker.is_done() {
        return Err("MakeThickSolid declined to shell the cone".into());
    }
    Ok(maker.shape().clone())
}
