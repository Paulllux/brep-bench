use crate::helpers::*;
use crate::Refusal;
use occt_classify::brep_class::FaceClassifier;
use occt_gp::{Pnt, Vec3};
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface;
use occt_topo::brep::tool as bt;
use occt_topo::{Face, Shape, State};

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
const HEIGHT: f64 = 6.0;
const THICKNESS: f64 = 1.5;

fn face_through(solid: &Shape, pt: Pnt) -> Result<Face, Refusal> {
    let mut found = Vec::new();
    for f in all_faces(solid) {
        let (Some(surf), loc) = bt::surface(&f) else {
            continue;
        };
        let pt_local = match loc.transformation().inverted() {
            Ok(inv) => pt.transformed(&inv),
            Err(_) => pt,
        };
        let mut sas = ShapeAnalysisSurface::new(surf);
        let uv = sas.value_of_uv(pt_local, 1e-6);
        if sas.value(uv.x(), uv.y()).distance(&pt_local) < 1e-5 {
            let mut fc = FaceClassifier::new();
            if fc.perform(&f, &uv, 1e-5, false, 0.1).is_ok()
                && matches!(fc.state(), State::In | State::On)
            {
                found.push(f);
            }
        }
    }
    if found.len() == 1 {
        Ok(found.into_iter().next().unwrap())
    } else {
        Err(Refusal(format!(
            "expected 1 face through point, found {}",
            found.len()
        )))
    }
}

pub fn build() -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = OUTLINE.iter().map(|&[x, y]| Pnt::new(x, y, 0.0)).collect();
    let base = polygon_face(&pts)?;
    let solid = extrude(base.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let top = face_through(&solid, Pnt::new(5.0, 5.0, HEIGHT))?;
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_join(
        &solid,
        &[top],
        -THICKNESS,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() {
        return Err("MakeThickSolid declined to shell the dumbbell plate".into());
    }
    Ok(maker.shape().clone())
}
