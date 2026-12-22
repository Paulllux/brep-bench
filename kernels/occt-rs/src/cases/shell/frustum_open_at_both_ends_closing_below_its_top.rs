use crate::helpers::*;
use crate::Refusal;
use occt_classify::brep_class::FaceClassifier;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_prim::api::MakeOneAxis;
use occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface;
use occt_topo::brep::tool as bt;
use occt_topo::{Face, Shape, State};

const BASE_RADIUS: f64 = 6.0;
const TOP_RADIUS: f64 = 3.0;
const HEIGHT: f64 = 4.0;
const THICKNESS: f64 = 2.7;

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
    let frustum = MakeOneAxis::cone(BASE_RADIUS, TOP_RADIUS, HEIGHT)?
        .solid()?
        .into_shape();
    let openings = [
        face_through(&frustum, Pnt::new(1.0, 1.0, 0.0))?,
        face_through(&frustum, Pnt::new(1.0, 1.0, HEIGHT))?,
    ];
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_join(
        &frustum,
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
        return Err("MakeThickSolid declined to shell the frustum at both ends".into());
    }
    Ok(maker.shape().clone())
}
