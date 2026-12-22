use crate::helpers::*;
use crate::Refusal;
use occt_classify::brep_class::FaceClassifier;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_prim::api::MakeOneAxis;
use occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface;
use occt_topo::brep::tool as bt;
use occt_topo::{Face, Shape, State};
use std::f64::consts::FRAC_PI_2;

const RADIUS: f64 = 5.0;
const THICKNESS: f64 = 0.5;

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
    let half = MakeOneAxis::sphere_lat(RADIUS, 0.0, FRAC_PI_2)?
        .solid()?
        .into_shape();
    let dome = face_through(&half, Pnt::new(0.0, 3.0, 4.0))?;
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_join(
        &half,
        &[dome],
        THICKNESS,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Intersection,
        false,
    );
    if !maker.is_done() {
        return Err(
            "MakeThickSolid declined to shell the hemisphere outward by 0.5 at its dome".into(),
        );
    }
    Ok(maker.shape().clone())
}
